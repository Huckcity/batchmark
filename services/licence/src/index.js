// Batchmark licence service (Cloudflare Worker).
//
//   GET  /claim?session_id=cs_...   mint once for a paid Checkout Session, show the key
//   POST /webhook                    Stripe webhook (checkout.session.completed, invoice.paid)
//   GET  /health                     liveness and Stripe mode
//
// Secrets: STRIPE_KEY, LICENCE_SIGNING_KEY (base64url Ed25519 seed), STRIPE_WEBHOOK_SECRET, EMAIL_TOKEN.
// Vars:    ALLOW_LIVE=1 is required before a live Stripe key is accepted.
//          PAYMENT_LINKS lists the payment links that sell Batchmark Pro.
//          PRICE_IDS lists the Stripe price IDs that sell Batchmark Pro (used to verify
//          subscriptions and yearly renewals on the shared Stripe account).
//          STRIPE_API, LICENCE_PUBLIC_KEY and DESIGNER_URL are for local runs; production leaves
//          them unset.

import { errorPage, keyPage, licenceMail } from "./pages.js";

const PUBLIC_KEY = "h8tzU24qynHmmF39v3MBcdl6KtCtOdK83YDelQQ0Jq4";
const PREFIX = "BMK1";
const TIER = "pro";
export const GRACE_SECONDS = 14 * 86_400;

const LIVE_SUBSCRIPTION_STATUSES = new Set(["active", "trialing"]);

const isLiveKey = (key) => /^(sk|rk|pk|sk_org)_live_/.test(String(key || ""));
const utf8 = (value) => new TextEncoder().encode(value);
const idOf = (value) => (value && typeof value === "object" ? value.id : value) || "";
const csvList = (value) =>
  String(value || "")
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);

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

// Reads both Stripe API shapes: period on the subscription (API <= 2025-02) and on its first item (2025-03-31+).
function periodOf(subscription) {
  const item = subscription?.items?.data?.[0];
  const start = Number(subscription?.current_period_start ?? item?.current_period_start);
  const end = Number(subscription?.current_period_end ?? item?.current_period_end);
  if (!Number.isSafeInteger(start) || !Number.isSafeInteger(end) || end <= start) return null;
  return { start, end };
}

function subscriptionMatchesPrices(subscription, priceIds) {
  if (!priceIds.length) return false;
  const items = subscription?.items?.data || [];
  return items.some((item) => priceIds.includes(idOf(item?.price)));
}

const invoiceSubscription = (invoice) =>
  idOf(invoice?.subscription) || idOf(invoice?.parent?.subscription_details?.subscription);

// The same payload the Rust `batchmark-licence` crate verifies:
//   {"v":1,"tier":"pro","email":"...","session":"cs_...|in_...","iat":<unix seconds>,"exp":<unix seconds>}
async function mintKey(env, { email, session, iat, exp }) {
  const claims = {
    v: 1,
    tier: TIER,
    email,
    session,
    iat: iat ?? Math.floor(Date.now() / 1000),
    ...(exp ? { exp } : {}),
  };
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
    "Stripe-Version": env.STRIPE_VERSION || "2024-06-20",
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
  const links = csvList(env.PAYMENT_LINKS);
  if (links.length && !links.includes(session.payment_link)) {
    return { error: "That payment was for a different product, so it has no Batchmark key.", status: 403 };
  }

  const subId = idOf(session.subscription);
  if (!subId) {
    return { error: "That payment was for a different product, so it has no Batchmark key.", status: 403 };
  }
  const subscription = await stripeGet(env, `/v1/subscriptions/${encodeURIComponent(subId)}`);
  const priceIds = csvList(env.PRICE_IDS);
  if (priceIds.length && !subscriptionMatchesPrices(subscription, priceIds)) {
    return { error: "That payment was for a different product, so it has no Batchmark key.", status: 403 };
  }
  if (!LIVE_SUBSCRIPTION_STATUSES.has(subscription.status)) {
    return { error: "That subscription is not active yet. Refresh in a minute.", status: 402 };
  }
  const period = periodOf(subscription);
  if (!period) {
    return { error: "Stripe did not return the subscription period.", status: 500 };
  }

  const email = session.customer_details?.email || session.customer_email || "";
  if (!email) {
    return {
      error: "Stripe did not return a customer email. Write to support@batchmark.dev with your receipt.",
      status: 409,
    };
  }

  const paidUntil = period.end;
  const exp = period.end + GRACE_SECONDS;
  const key = await mintKey(env, { email, session: sessionId, iat: period.start, exp });
  const raced = await env.LICENCES.get(`session:${sessionId}`, "json");
  if (raced) return { ...raced, mailed: Boolean(await env.LICENCES.get(`mailed:${sessionId}`)) };

  const record = {
    key,
    email,
    session: sessionId,
    subscription: subId,
    paidUntil,
    exp,
    created: new Date().toISOString(),
  };
  await env.LICENCES.put(`session:${sessionId}`, JSON.stringify(record));
  await env.LICENCES.put(`period:${subId}:${period.end}`, JSON.stringify(record));

  // The webhook usually gets here before the buyer's browser, so the claim page needs a note of this.
  const mailed = await sendLicenceMail(env, { email, key, paidUntil, exp, renewal: false }).catch((error) => {
    console.warn("licence.mail", error?.message || String(error));
    return false;
  });
  if (mailed) {
    await env.LICENCES.put(`mailed:${sessionId}`, "1").catch(() => {});
    await env.LICENCES.put(`mailed:${subId}:${period.end}`, "1").catch(() => {});
  }
  return { ...record, mailed };
}

// Yearly renewal: when Stripe pays a renewal invoice for a Batchmark Pro subscription, mint a fresh
// key covering the new paid period (plus grace) and email it once.
async function fulfilRenewal(env, invoice) {
  if (invoice?.billing_reason === "subscription_create") {
    return { ignored: "initial invoice handled by checkout" };
  }
  const subId = invoiceSubscription(invoice);
  if (!subId) return { ignored: "not a subscription invoice" };

  const priceIds = csvList(env.PRICE_IDS);
  if (!priceIds.length) {
    return { error: "PRICE_IDS is not configured.", status: 500 };
  }

  const subscription = await stripeGet(env, `/v1/subscriptions/${encodeURIComponent(subId)}`);
  if (!subscriptionMatchesPrices(subscription, priceIds)) {
    return { ignored: "other product" };
  }
  if (!LIVE_SUBSCRIPTION_STATUSES.has(subscription.status)) {
    return { ignored: "subscription not active" };
  }
  const period = periodOf(subscription);
  if (!period) {
    return { error: "Stripe did not return the subscription period.", status: 500 };
  }

  const periodKey = `period:${subId}:${period.end}`;
  const mailedKey = `mailed:${subId}:${period.end}`;
  if (await env.LICENCES.get(mailedKey)) {
    return { ignored: "already renewed" };
  }

  let record = await env.LICENCES.get(periodKey, "json");
  if (!record) {
    let email = invoice?.customer_email || "";
    if (!email) {
      const customerId = idOf(subscription.customer);
      if (customerId) {
        const customer = await stripeGet(env, `/v1/customers/${encodeURIComponent(customerId)}`);
        email = customer?.email || "";
      }
    }
    if (!email) {
      return { error: "Stripe did not return a customer email.", status: 500 };
    }
    const paidUntil = period.end;
    const exp = period.end + GRACE_SECONDS;
    const ref = idOf(invoice) || subId;
    const key = await mintKey(env, { email, session: ref, iat: period.start, exp });
    record = {
      key,
      email,
      session: ref,
      subscription: subId,
      paidUntil,
      exp,
      created: new Date().toISOString(),
    };
    await env.LICENCES.put(periodKey, JSON.stringify(record));
  }

  // Renewal has no claim page: if email delivery fails, let the webhook return 500 so Stripe retries.
  const mailed = await sendLicenceMail(env, {
    email: record.email,
    key: record.key,
    paidUntil: record.paidUntil,
    exp: record.exp,
    renewal: true,
  });
  if (mailed) await env.LICENCES.put(mailedKey, "1");
  return { ...record, mailed };
}

async function sendLicenceMail(env, { email, key, paidUntil, exp, renewal = false }) {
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
        ...licenceMail({ key, paidUntil, exp, renewal }, env.DESIGNER_URL),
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

function timingSafeEqual(a, b) {
  if (a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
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
  return provided.some((sig) => timingSafeEqual(sig, expected));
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
        if (event.livemode !== undefined && Boolean(event.livemode) !== isLiveKey(env.STRIPE_KEY)) {
          return json({ received: true, ignored: "other mode" });
        }
        if (
          event.type === "checkout.session.completed" ||
          event.type === "checkout.session.async_payment_succeeded"
        ) {
          const result = await fulfil(env, event.data.object.id);
          // Unpaid and other products' sessions are not failures, so Stripe need not send them again.
          if (result.error && ![402, 403].includes(result.status)) return json({ error: result.error }, 500);
        } else if (event.type === "invoice.paid") {
          const result = await fulfilRenewal(env, event.data.object);
          if (result.error) return json({ error: result.error }, 500);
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
