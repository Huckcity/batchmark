// The licence Worker against a stand-in for Stripe, with the repository's public test seed.

import assert from "node:assert/strict";
import { createHmac, createPublicKey, verify } from "node:crypto";
import { createServer } from "node:http";
import { after, before, test } from "node:test";

import worker from "../src/index.js";

const SEED = Buffer.alloc(32, 7).toString("base64url");
const PUBLIC = "6kpsY-KcUgq-9VB7Ey7F-ZVHdq6-vnuSQh7qaRRG0iw";
const LINK = "plink_batchmark";

const sessions = {
  cs_test_paid: { payment_status: "paid", payment_link: LINK, customer_details: { email: "jo@hollinfarm.example" } },
  cs_test_other: { payment_status: "paid", payment_link: "plink_something_else", customer_details: { email: "sam@example.com" } },
  cs_test_nolink: { payment_status: "paid", payment_link: null, customer_details: { email: "sam@example.com" } },
  cs_test_unpaid: { payment_status: "unpaid", payment_link: LINK, customer_details: { email: "jo@hollinfarm.example" } },
};

let stripe;
let api;

before(async () => {
  stripe = createServer((request, response) => {
    const session = sessions[request.url.split("/").pop()];
    response.writeHead(session ? 200 : 404, { "content-type": "application/json" });
    response.end(JSON.stringify(session ?? { error: { message: "No such checkout.session" } }));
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
    ...extra,
  };
}

const claim = (env, session) => worker.fetch(new Request(`https://licence.example/claim?session_id=${session}`), env);

function webhook(env, session) {
  const body = JSON.stringify({ type: "checkout.session.completed", data: { object: { id: session } } });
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

test("a paid session gets a signed key and a link that unlocks the designer", async () => {
  const env = environment();
  const response = await claim(env, "cs_test_paid");
  assert.equal(response.status, 200);
  const page = await response.text();
  const key = /id="key">([^<]+)</.exec(page)[1];
  const [prefix, payload, signature] = key.split(".");
  const publicKey = createPublicKey({ key: { kty: "OKP", crv: "Ed25519", x: PUBLIC }, format: "jwk" });
  assert.ok(verify(null, Buffer.from(`${prefix}.${payload}`), publicKey, Buffer.from(signature, "base64url")));
  assert.equal(JSON.parse(Buffer.from(payload, "base64url")).email, "jo@hollinfarm.example");
  assert.ok(page.includes(`href="https://batchmark.dev/designer/#key=${key}"`));
  assert.ok(page.includes("Pro licence key"));
  assert.ok(page.indexOf("Print your first batch") < page.indexOf("command line"));
  assert.ok(!page.includes("emailed"), "says nothing about an email that was not sent");
});

test("the same session always gets the same key", async () => {
  const env = environment();
  const read = async () => /id="key">([^<]+)</.exec(await (await claim(env, "cs_test_paid")).text())[1];
  assert.equal(await read(), await read());
});

test("a payment for another product gets no key and is not retried", async () => {
  for (const session of ["cs_test_other", "cs_test_nolink"]) {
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
  assert.ok(mails[0].text.includes(`https://batchmark.dev/designer/#key=${key}`));
  assert.ok(mails[0].html.includes("Open the designer with Pro unlocked"));
  assert.ok(page.includes("we have emailed it"));
});

test("a webhook without a good signature is refused", async () => {
  const env = environment();
  const response = await worker.fetch(
    new Request("https://licence.example/webhook", { method: "POST", body: "{}", headers: { "stripe-signature": "t=1,v1=00" } }),
    env,
  );
  assert.equal(response.status, 400);
});
