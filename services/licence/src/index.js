// Batchmark licence service (Cloudflare Worker).
//
//   GET  /claim?session_id=cs_...   mint once for a paid Checkout Session, show the key
//   POST /webhook                    Stripe webhook backup (checkout.session.completed)
//   GET  /health                     liveness and Stripe mode
//
// Secrets: STRIPE_KEY, LICENCE_SIGNING_KEY (base64url Ed25519 seed), STRIPE_WEBHOOK_SECRET.
// Vars:    STRIPE_API (sandbox proxy override; production leaves it unset).
//          ALLOW_LIVE=1 is required before a live Stripe key is accepted.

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

const escapeHtml = (value) =>
  String(value).replace(
    /[&<>"']/g,
    (character) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[character],
  );

// The same payload the Rust `batchmark-licence` crate verifies:
//   {"v":1,"tier":"pro","email":"...","session":"cs_...","iat":<unix seconds>}
async function mintKey(env, { email, session }) {
  const claims = { v: 1, tier: TIER, email, session, iat: Math.floor(Date.now() / 1000) };
  const body = b64url(utf8(JSON.stringify(claims)));
  const signingKey = await crypto.subtle.importKey(
    "jwk",
    { kty: "OKP", crv: "Ed25519", d: env.LICENCE_SIGNING_KEY, x: PUBLIC_KEY },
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
  if (existing) return { key: existing.key, email: existing.email, again: true };

  const session = await stripeGet(env, `/v1/checkout/sessions/${sessionId}`);
  if (!["paid", "no_payment_required"].includes(session.payment_status)) {
    return { error: "That payment has not completed yet.", status: 402 };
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
  if (raced) return { key: raced.key, email: raced.email, again: true };

  await env.LICENCES.put(
    `session:${sessionId}`,
    JSON.stringify({ key, email, session: sessionId, created: new Date().toISOString() }),
  );
  await sendLicenceMail(env, { email, key }).catch((error) =>
    console.warn("licence.mail", error?.message || String(error)),
  );
  return { key, email };
}

async function sendLicenceMail(env, { email, key }) {
  if (!env.EMAIL_TOKEN || !env.MAIL_FROM) return;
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
        subject: "Your Batchmark Pro licence",
        text: `Thank you for buying Batchmark Pro.\n\nYour offline licence key:\n\n${key}\n\nKeep it somewhere safe. Run:\n  batchmark batch --doc label.json --csv rows.csv --outdir out --licence key.txt\n\nReply to this message for support.`,
        html: `<p>Thank you for buying Batchmark Pro.</p><p>Your offline licence key:</p><pre style="white-space:pre-wrap">${escapeHtml(key)}</pre><p>Keep it somewhere safe. Run:</p><pre>batchmark batch --doc label.json --csv rows.csv --outdir out --licence key.txt</pre><p>Reply to this message for support.</p>`,
        headers: { "Reply-To": "support@batchmark.dev" },
      }),
    },
  );
  if (!response.ok) {
    const body = await response.json().catch(() => ({}));
    throw new Error(body?.errors?.[0]?.message || `email ${response.status}`);
  }
}

function keyPage({ key, email, again }) {
  const safeEmail = escapeHtml(email);
  const safeKey = escapeHtml(key);
  return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Your Batchmark Pro licence</title>
<style>
  :root { color-scheme: light; }
  * { box-sizing: border-box; }
  [hidden] { display: none !important; }
  body { margin: 0; min-height: 100vh; display: grid; place-items: center; padding: 24px;
         font: 15px/1.55 system-ui, -apple-system, "Segoe UI", sans-serif; color: #1a2333;
         background: #f4f2ec; }
  main { width: 100%; max-width: 620px; background: #fff; border: 1px solid #d9d4c7;
         border-radius: 14px; padding: 28px; box-shadow: 0 10px 30px rgba(26, 35, 51, .08); }
  .eyebrow { margin: 0 0 6px; font-size: 12px; font-weight: 700; letter-spacing: .12em;
             text-transform: uppercase; color: #6b7a90; }
  h1 { margin: 0 0 10px; font-size: 24px; line-height: 1.2; }
  p { margin: 0 0 14px; }
  .key { display: block; padding: 14px; border: 1px dashed #b9b29f; border-radius: 10px;
         background: #fbf8ef; font: 13px/1.5 ui-monospace, SFMono-Regular, Menlo, monospace;
         word-break: break-all; user-select: all; }
  button { margin: 12px 0 18px; padding: 9px 16px; border: 0; border-radius: 999px;
           background: #1f6f4a; color: #fff; font: inherit; font-weight: 600; cursor: pointer; }
  button:hover { background: #185a3c; }
  button:focus-visible { outline: 3px solid #9ccfb4; outline-offset: 2px; }
  ol { margin: 0; padding-left: 20px; }
  li { margin-bottom: 8px; }
  code { font: 13px ui-monospace, SFMono-Regular, Menlo, monospace; }
  .note { margin: 18px 0 0; font-size: 13px; color: #5a687c; }
</style>
<main>
  <p class="eyebrow">Batchmark Pro</p>
  <h1>${again ? "Your licence key" : "Payment received — here is your licence"}</h1>
  <p>Licensed to <strong>${safeEmail}</strong>.</p>
  <code class="key" id="key">${safeKey}</code>
  <button type="button" id="copy">Copy key</button>
  <ol>
    <li>Save the key as <code>batchmark.key</code>.</li>
    <li>Check it: <code>batchmark licence check --file batchmark.key</code></li>
    <li>Render a CSV batch: <code>batchmark batch --doc label.json --csv rows.csv --outdir out --licence batchmark.key</code></li>
  </ol>
  <p class="note">Keep this key private; anyone holding it can run batch rendering. Lost the page? Write to support@batchmark.dev with your receipt.</p>
</main>
<script>
  const button = document.getElementById("copy");
  const key = document.getElementById("key");
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(key.textContent.trim());
      button.textContent = "Copied";
    } catch {
      button.textContent = "Select the key and copy it";
    }
    setTimeout(() => { button.textContent = "Copy key"; }, 2500);
  });
</script>
</html>`;
}

function errorPage(message) {
  return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Batchmark licence</title>
<style>
  body { margin: 0; min-height: 100vh; display: grid; place-items: center; padding: 24px;
         font: 15px/1.55 system-ui, -apple-system, "Segoe UI", sans-serif; color: #1a2333;
         background: #f4f2ec; }
  main { max-width: 560px; background: #fff; border: 1px solid #d9d4c7; border-radius: 14px;
         padding: 28px; }
  h1 { margin: 0 0 10px; font-size: 22px; }
  p { margin: 0; }
</style>
<main>
  <h1>We could not issue that key</h1>
  <p>${escapeHtml(message)}</p>
  <p>If you have paid, write to support@batchmark.dev with your receipt.</p>
</main>
</html>`;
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
        return result.error ? html(errorPage(result.error), result.status) : html(keyPage(result));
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
          if (result.error && result.status !== 402) return json({ error: result.error }, 500);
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
