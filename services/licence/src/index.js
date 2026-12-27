// Batchmark licence service (Cloudflare Worker).
//
//   GET  /claim?session_id=cs_...   mint once for a paid Checkout Session, show the key
//   POST /webhook                    Stripe webhook backup (checkout.session.completed)
//   GET  /health                     liveness and Stripe mode
//
// Secrets: STRIPE_KEY, LICENCE_SIGNING_KEY (base64url Ed25519 seed), STRIPE_WEBHOOK_SECRET, EMAIL_TOKEN.
// Vars:    ALLOW_LIVE=1 is required before a live Stripe key is accepted.
//          PAYMENT_LINKS lists the payment links that sell Batchmark Pro. The Stripe account sells
//          other products too, and a payment for one of those must not produce a key.
//          STRIPE_API, LICENCE_PUBLIC_KEY and DESIGNER_URL are for local runs; production leaves
//          them unset.

import { errorPage, keyPage, licenceMail } from "./pages.js";

const PUBLIC_KEY = "h8tzU24qynHmmF39v3MBcdl6KtCtOdK83YDelQQ0Jq4";
const PREFIX = "BMK1";
const TIER = "pro";

const isLiveKey = (key) => /^(sk|rk|pk|sk_org)_live_/.test(String(key || ""));
const utf8 = (value) => new TextEncoder().encode(value);

const b64url = (buffer) =>
  btoa(String.fromCharCode(...new Uint8Array(buffer)))
    .replace(/\+/g, "-")
    .replace(/\//g, "_")
    .replace(/=+$/, "");

const json = (body, status = 200) =>
  new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", "cache-control": "no-store" },
  });

const html = (body, status = 200) =>
  new Response(body, {
    status,
    headers: { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" },
  });

// The same payload the Rust `batchmark-licence` crate verifies:
//   {"v":1,"tier":"pro","email":"...","session":"cs_...","iat":<unix seconds>}
async function mintKey(env, { email, session }) {
  const claims = { v: 1, tier: TIER, email, session, iat: Math.floor(Date.now() / 1000) };
  const body = b64url(utf8(JSON.stringify(claims)));
  const signingKey = await crypto.subtle.importKey(
    "jwk",
    { kty: "OKP", crv: "Ed25519", d: env.LICENCE_SIGNING_KEY, x: env.LICENCE_PUBLIC_KEY || PUBLIC_KEY },
    { name: "Ed25519" },
    false,
    ["sign"],
  );
  const signature = await crypto.subtle.sign({ name: "Ed25519" }, signingKey, utf8(`${PREFIX}.${body}`));
  return `${PREFIX}.${body}.${b64url(signature)}`;
}

async function stripeGet(env, path) {
  if (isLiveKey(env.STRIPE_KEY) && env.ALLOW_LIVE !== "1") {
    throw new Error("live Stripe key refused; set ALLOW_LIVE=1 at go-live");
  }
  const api = env.STRIPE_API || "https://api.stripe.com";
  const headers = {
    authorization: `Bearer ${env.STRIPE_KEY}`,
    "Stripe-Version": env.STRIPE_VERSION || "2025-08-27.basil",
  };
  if (env.STRIPE_CONTEXT) headers["Stripe-Context"] = env.STRIPE_CONTEXT;
  const response = await fetch(`${api}${path}`, { headers });
  const data = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(data?.error?.message || `Stripe ${response.status}`);
  return data;
}

// Mint at most once per Checkout Session. KV has no put-if-absent, so a racing claim re-reads
// after minting and keeps whichever key reached the store first.
async function fulfil(env, sessionId) {
  if (!/^cs_(test|live)_[A-Za-z0-9]+$/.test(sessionId)) {
    return { error: "That is not a checkout reference.", status: 400 };
  }
  const existing = await env.LICENCES.get(`session:${sessionId}`, "json");
  if (existing) return { ...existing, mailed: Boolean(await env.LICENCES.get(`mailed:${sessionId}`)) };

  const session = await stripeGet(env, `/v1/checkout/sessions/${sessionId}`);
  if (!["paid", "no_payment_required"].includes(session.payment_status)) {
    return { error: "That payment has not completed yet.", status: 402 };
  }
  const links = String(env.PAYMENT_LINKS || "").split(",").map((link) => link.trim()).filter(Boolean);
  if (links.length && !links.includes(session.payment_link)) {
    return { error: "That payment was for a different product, so it has no Batchmark key.", status: 403 };
  }
  const email = session.customer_details?.email || session.customer_email || "";
  if (!email) {
    return {
      error: "Stripe did not return a customer email. Write to support@batchmark.dev with your receipt.",
      status: 409,
    };
  }

  const key = await mintKey(env, { email, session: sessionId });
  const raced = await env.LICENCES.get(`session:${sessionId}`, "json");
  if (raced) return raced;

  await env.LICENCES.put(
    `session:${sessionId}`,
    JSON.stringify({ key, email, session: sessionId, created: new Date().toISOString() }),
  );
  // The webhook usually gets here before the buyer's browser, so the claim page needs a note of this.
  const mailed = await sendLicenceMail(env, { email, key }).catch((error) => {
    console.warn("licence.mail", error?.message || String(error));
    return false;
  });
  if (mailed) await env.LICENCES.put(`mailed:${sessionId}`, "1").catch(() => {});
  return { key, email, mailed };
}

async function sendLicenceMail(env, { email, key }) {
  if (!env.EMAIL_TOKEN || !env.MAIL_FROM) return false;
  const response = await fetch(
    `https://api.cloudflare.com/client/v4/accounts/${env.ACCOUNT_ID}/email/sending/send`,
    {
      method: "POST",
      headers: {
        authorization: `Bearer ${env.EMAIL_TOKEN}`,
        "content-type": "application/json",
      },
      body: JSON.stringify({
        to: email,
        from: env.MAIL_FROM,
        ...licenceMail({ key }, env.DESIGNER_URL),
        headers: { "Reply-To": "support@batchmark.dev" },
      }),
    },
  );
  if (!response.ok) {
    const body = await response.json().catch(() => ({}));
    throw new Error(body?.errors?.[0]?.message || `email ${response.status}`);
  }
  return true;
}

async function verifyStripeSignature(env, raw, header) {
  if (!env.STRIPE_WEBHOOK_SECRET || !header) return false;
  const parts = Object.fromEntries(
    String(header)
      .split(",")
      .map((part) => part.split("=")),
  );
  if (!parts.t || !parts.v1) return false;
  if (Math.abs(Date.now() / 1000 - Number(parts.t)) > 600) return false;
  const key = await crypto.subtle.importKey(
    "raw",
    utf8(env.STRIPE_WEBHOOK_SECRET),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  const mac = new Uint8Array(await crypto.subtle.sign("HMAC", key, utf8(`${parts.t}.${raw}`)));
  const expected = [...mac].map((byte) => byte.toString(16).padStart(2, "0")).join("");
  const provided = String(header)
    .split(",")
    .filter((part) => part.startsWith("v1="))
    .map((part) => part.slice(3));
  return provided.includes(expected);
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);

    if ((url.pathname === "/claim" || url.pathname === "/claim/") && request.method === "GET") {
      try {
        const result = await fulfil(env, String(url.searchParams.get("session_id") || ""));
        return result.error ? html(errorPage(result.error), result.status) : html(keyPage(result, env.DESIGNER_URL));
      } catch (error) {
        return html(errorPage(String(error.message || error).slice(0, 300)), 500);
      }
    }

    if (url.pathname === "/webhook" && request.method === "POST") {
      try {
        const raw = await request.text();
        if (!(await verifyStripeSignature(env, raw, request.headers.get("stripe-signature")))) {
          return json({ error: "bad signature" }, 400);
        }
        const event = JSON.parse(raw);
        if (
          event.type === "checkout.session.completed" ||
          event.type === "checkout.session.async_payment_succeeded"
        ) {
          const result = await fulfil(env, event.data.object.id);
          // Unpaid and other products' sessions are not failures, so Stripe need not send them again.
          if (result.error && ![402, 403].includes(result.status)) return json({ error: result.error }, 500);
        }
        return json({ received: true });
      } catch (error) {
        return json({ error: String(error.message || error).slice(0, 300) }, 500);
      }
    }

    if (url.pathname === "/health") {
      return json({ ok: true, mode: isLiveKey(env.STRIPE_KEY) ? "live" : "test" });
    }

    return new Response("Not found", { status: 404, headers: { "content-type": "text/plain" } });
  },
};
