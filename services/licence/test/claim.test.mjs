// The licence Worker against a stand-in for Stripe, with the repository's public test seed.

import assert from "node:assert/strict";
import { createHmac, createPublicKey, verify } from "node:crypto";
import { createServer } from "node:http";
import { after, before, test } from "node:test";

import worker, { GRACE_SECONDS } from "../src/index.js";

const SEED = Buffer.alloc(32, 7).toString("base64url");
const PUBLIC = "6kpsY-KcUgq-9VB7Ey7F-ZVHdq6-vnuSQh7qaRRG0iw";
const LINK = "plink_batchmark";
const PRICE = "price_batchmark_pro";

const YEAR_1_START = 1_798_329_600; // 2026-12-27T00:00:00Z
const YEAR_1_END = 1_829_865_600; // 2027-12-27T00:00:00Z
const YEAR_2_START = YEAR_1_END;
const YEAR_2_END = 1_861_488_000; // 2028-12-27T00:00:00Z

const sessions = {
  cs_test_paid: {
    payment_status: "paid",
    payment_link: LINK,
    subscription: "sub_year1",
    customer_details: { email: "jo@hollinfarm.example" },
  },
  cs_test_newapi: {
    payment_status: "paid",
    payment_link: LINK,
    subscription: "sub_newapi",
    customer_details: { email: "jo@hollinfarm.example" },
  },
  cs_test_other: {
    payment_status: "paid",
    payment_link: "plink_something_else",
    subscription: "sub_other",
    customer_details: { email: "sam@example.com" },
  },
  cs_test_nolink: {
    payment_status: "paid",
    payment_link: null,
    subscription: "sub_other",
    customer_details: { email: "sam@example.com" },
  },
  cs_test_oneoff: {
    payment_status: "paid",
    payment_link: LINK,
    subscription: null,
    customer_details: { email: "sam@example.com" },
  },
  cs_test_wrongprice: {
    payment_status: "paid",
    payment_link: LINK,
    subscription: "sub_other",
    customer_details: { email: "sam@example.com" },
  },
  cs_test_unpaid: {
    payment_status: "unpaid",
    payment_link: LINK,
    subscription: "sub_year1",
    customer_details: { email: "jo@hollinfarm.example" },
  },
};

const subscriptions = {
  sub_year1: {
    id: "sub_year1",
    status: "active",
    customer: "cus_jo",
    current_period_start: YEAR_1_START,
    current_period_end: YEAR_1_END,
    items: { data: [{ price: { id: PRICE } }] },
  },
  // Stripe API 2025-03-31+ places period bounds on the subscription item instead of the subscription.
  sub_newapi: {
    id: "sub_newapi",
    status: "active",
    customer: "cus_jo",
    items: { data: [{ price: { id: PRICE }, current_period_start: YEAR_1_START, current_period_end: YEAR_1_END }] },
  },
  sub_year2: {
    id: "sub_year2",
    status: "active",
    customer: "cus_jo",
    current_period_start: YEAR_2_START,
    current_period_end: YEAR_2_END,
    items: { data: [{ price: { id: PRICE } }] },
  },
  sub_cancelled: {
    id: "sub_cancelled",
    status: "canceled",
    customer: "cus_jo",
    current_period_start: YEAR_1_START,
    current_period_end: YEAR_1_END,
    items: { data: [{ price: { id: PRICE } }] },
  },
  sub_other: {
    id: "sub_other",
    status: "active",
    customer: "cus_sam",
    current_period_start: YEAR_1_START,
    current_period_end: YEAR_1_END,
    items: { data: [{ price: { id: "price_other_product" } }] },
  },
};

const customers = {
  cus_jo: { id: "cus_jo", email: "jo@hollinfarm.example" },
};

let stripe;
let api;

before(async () => {
  stripe = createServer((request, response) => {
    const id = request.url.split("/").pop().split("?")[0];
    let body = null;
    if (request.url.startsWith("/v1/checkout/sessions/")) body = sessions[id];
    else if (request.url.startsWith("/v1/subscriptions/")) body = subscriptions[id];
    else if (request.url.startsWith("/v1/customers/")) body = customers[id];
    response.writeHead(body ? 200 : 404, { "content-type": "application/json" });
    response.end(JSON.stringify(body ?? { error: { message: `No such resource ${id}` } }));
  });
  await new Promise((resolve) => stripe.listen(0, "127.0.0.1", resolve));
  api = `http://127.0.0.1:${stripe.address().port}`;
});
after(() => stripe.close());

function environment(extra = {}) {
  const store = new Map();
  return {
    store,
    LICENCES: {
      get: async (name, type) => (store.has(name) ? (type === "json" ? JSON.parse(store.get(name)) : store.get(name)) : null),
      put: async (name, value) => void store.set(name, value),
    },
    STRIPE_KEY: "sk_test_none",
    STRIPE_API: api,
    STRIPE_WEBHOOK_SECRET: "whsec_test",
    LICENCE_SIGNING_KEY: SEED,
    LICENCE_PUBLIC_KEY: PUBLIC,
    PAYMENT_LINKS: LINK,
    PRICE_IDS: PRICE,
    ...extra,
  };
}

const claim = (env, session) => worker.fetch(new Request(`https://licence.example/claim?session_id=${session}`), env);

function webhookEvent(env, event) {
  const body = JSON.stringify({ livemode: false, ...event });
  const time = Math.floor(Date.now() / 1000);
  const signature = createHmac("sha256", env.STRIPE_WEBHOOK_SECRET).update(`${time}.${body}`).digest("hex");
  return worker.fetch(
    new Request("https://licence.example/webhook", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${time},v1=${signature}` },
    }),
    env,
  );
}

const webhook = (env, session) =>
  webhookEvent(env, { type: "checkout.session.completed", data: { object: { id: session } } });

function decodeAndVerify(key) {
  const [prefix, payload, signature] = key.split(".");
  const publicKey = createPublicKey({ key: { kty: "OKP", crv: "Ed25519", x: PUBLIC }, format: "jwk" });
  assert.ok(verify(null, Buffer.from(`${prefix}.${payload}`), publicKey, Buffer.from(signature, "base64url")));
  return JSON.parse(Buffer.from(payload, "base64url").toString("utf8"));
}

test("a paid session gets an expiring signed key and a link that unlocks the designer", async () => {
  const env = environment();
  const response = await claim(env, "cs_test_paid");
  assert.equal(response.status, 200);
  const page = await response.text();
  const key = /id="key">([^<]+)</.exec(page)[1];
  const claims = decodeAndVerify(key);
  assert.equal(claims.email, "jo@hollinfarm.example");
  assert.equal(claims.iat, YEAR_1_START);
  assert.equal(claims.exp, YEAR_1_END + GRACE_SECONDS);
  assert.ok(page.includes(`href="https://batchmark.dev/designer/#key=${key}"`));
  assert.ok(page.includes("Pro licence key"));
  assert.ok(page.includes("27 December 2027"));
  assert.ok(page.indexOf("Print your first batch") < page.indexOf("command line"));
  assert.ok(!page.includes("emailed"), "says nothing about an email that was not sent");
});

test("reads subscription period bounds from item fields on newer Stripe API shapes", async () => {
  const env = environment();
  const response = await claim(env, "cs_test_newapi");
  assert.equal(response.status, 200);
  const key = /id="key">([^<]+)</.exec(await response.text())[1];
  const claims = decodeAndVerify(key);
  assert.equal(claims.iat, YEAR_1_START);
  assert.equal(claims.exp, YEAR_1_END + GRACE_SECONDS);
});

test("the same session always gets the same key", async () => {
  const env = environment();
  const read = async () => /id="key">([^<]+)</.exec(await (await claim(env, "cs_test_paid")).text())[1];
  assert.equal(await read(), await read());
});

test("a payment for another product or non-subscription gets no key and is not retried", async () => {
  for (const session of ["cs_test_other", "cs_test_nolink", "cs_test_oneoff", "cs_test_wrongprice"]) {
    const env = environment();
    const page = await claim(env, session);
    assert.equal(page.status, 403);
    assert.ok((await page.text()).includes("different product"));
    assert.equal((await webhook(env, session)).status, 200);
    assert.equal(env.store.size, 0);
  }
});

test("an unpaid or unknown session gets no key", async () => {
  const env = environment();
  assert.equal((await claim(env, "cs_test_unpaid")).status, 402);
  assert.equal((await claim(env, "cs_test_unknown")).status, 500);
  assert.equal((await claim(env, "nonsense")).status, 400);
  assert.equal(env.store.size, 0);
});

test("the webhook issues the key, sends the email, and the claim page says so", async (context) => {
  const env = environment({ EMAIL_TOKEN: "token", MAIL_FROM: "licence@example.com", ACCOUNT_ID: "account" });
  const mails = [];
  const real = globalThis.fetch;
  context.mock.method(globalThis, "fetch", (url, options) => {
    if (!String(url).startsWith("https://api.cloudflare.com/")) return real(url, options);
    mails.push(JSON.parse(options.body));
    return Promise.resolve(new Response("{}", { status: 200 }));
  });
  assert.equal((await webhook(env, "cs_test_paid")).status, 200);
  const page = await (await claim(env, "cs_test_paid")).text();
  const key = /id="key">([^<]+)</.exec(page)[1];
  assert.equal(mails.length, 1);
  assert.equal(mails[0].to, "jo@hollinfarm.example");
  assert.equal(mails[0].subject, "Your Batchmark Pro licence key");
  assert.ok(mails[0].text.includes(`https://batchmark.dev/designer/#key=${key}`));
  assert.ok(mails[0].text.includes("27 December 2027"));
  assert.ok(mails[0].html.includes("Open the designer with Pro unlocked"));
  assert.ok(page.includes("we have emailed it"));
});

test("a yearly renewal invoice mints a fresh key with the new expiry and emails it once", async (context) => {
  const env = environment({ EMAIL_TOKEN: "token", MAIL_FROM: "licence@example.com", ACCOUNT_ID: "account" });
  const mails = [];
  const real = globalThis.fetch;
  context.mock.method(globalThis, "fetch", (url, options) => {
    if (!String(url).startsWith("https://api.cloudflare.com/")) return real(url, options);
    mails.push(JSON.parse(options.body));
    return Promise.resolve(new Response("{}", { status: 200 }));
  });

  const renewalInvoice = {
    id: "in_year2",
    billing_reason: "subscription_cycle",
    subscription: "sub_year2",
    customer_email: "jo@hollinfarm.example",
  };
  assert.equal((await webhookEvent(env, { type: "invoice.paid", data: { object: renewalInvoice } })).status, 200);
  assert.equal(mails.length, 1);
  assert.equal(mails[0].to, "jo@hollinfarm.example");
  assert.equal(mails[0].subject, "Your renewed Batchmark Pro licence key");
  assert.ok(mails[0].text.includes("27 December 2028"));

  const key = /#key=(BMK1\.[^\s"]+)/.exec(mails[0].text)[1];
  const claims = decodeAndVerify(key);
  assert.equal(claims.email, "jo@hollinfarm.example");
  assert.equal(claims.session, "in_year2");
  assert.equal(claims.iat, YEAR_2_START);
  assert.equal(claims.exp, YEAR_2_END + GRACE_SECONDS);

  // A Stripe retry of the same renewal invoice must not email a second time.
  assert.equal((await webhookEvent(env, { type: "invoice.paid", data: { object: renewalInvoice } })).status, 200);
  assert.equal(mails.length, 1);
});

test("initial invoice.paid, other products, and cancelled subscriptions are ignored on renewal", async (context) => {
  const env = environment({ EMAIL_TOKEN: "token", MAIL_FROM: "licence@example.com", ACCOUNT_ID: "account" });
  const mails = [];
  const real = globalThis.fetch;
  context.mock.method(globalThis, "fetch", (url, options) => {
    if (!String(url).startsWith("https://api.cloudflare.com/")) return real(url, options);
    mails.push(JSON.parse(options.body));
    return Promise.resolve(new Response("{}", { status: 200 }));
  });

  for (const invoice of [
    { id: "in_first", billing_reason: "subscription_create", subscription: "sub_year1", customer_email: "jo@hollinfarm.example" },
    { id: "in_other", billing_reason: "subscription_cycle", subscription: "sub_other", customer_email: "sam@example.com" },
    { id: "in_cancelled", billing_reason: "subscription_cycle", subscription: "sub_cancelled", customer_email: "jo@hollinfarm.example" },
    { id: "in_oneoff", billing_reason: "manual", subscription: null, customer_email: "sam@example.com" },
  ]) {
    assert.equal((await webhookEvent(env, { type: "invoice.paid", data: { object: invoice } })).status, 200);
  }
  assert.equal(mails.length, 0);
  assert.equal(env.store.size, 0);
});

test("renewal fetches email from customer when invoice has none, and retries on email failure", async (context) => {
  const env = environment({ EMAIL_TOKEN: "token", MAIL_FROM: "licence@example.com", ACCOUNT_ID: "account" });
  let attempts = 0;
  const real = globalThis.fetch;
  context.mock.method(globalThis, "fetch", (url, options) => {
    if (!String(url).startsWith("https://api.cloudflare.com/")) return real(url, options);
    attempts += 1;
    if (attempts === 1) return Promise.resolve(new Response("{}", { status: 502 }));
    return Promise.resolve(new Response("{}", { status: 200 }));
  });

  const event = {
    type: "invoice.paid",
    data: { object: { id: "in_year2_parent", billing_reason: "subscription_cycle", parent: { subscription_details: { subscription: "sub_year2" } } } },
  };
  assert.equal((await webhookEvent(env, event)).status, 500);
  assert.equal((await webhookEvent(env, event)).status, 200);
  assert.equal(attempts, 2);
});

test("webhook ignores events from the wrong Stripe mode", async () => {
  const env = environment();
  const response = await webhookEvent(env, {
    livemode: true,
    type: "checkout.session.completed",
    data: { object: { id: "cs_test_paid" } },
  });
  assert.equal(response.status, 200);
  assert.equal(env.store.size, 0);
});

test("a webhook without a good signature is refused", async () => {
  const env = environment();
  const response = await worker.fetch(
    new Request("https://licence.example/webhook", { method: "POST", body: "{}", headers: { "stripe-signature": "t=1,v1=00" } }),
    env,
  );
  assert.equal(response.status, 400);
});
