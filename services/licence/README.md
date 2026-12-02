# Batchmark licence service

A Cloudflare Worker that turns a paid Stripe Checkout Session into one offline Batchmark Pro
licence key. Verification happens in the CLI with an embedded Ed25519 public key; this service is
the only holder of the private half.

Key format (same code path in `crates/licence`):

```text
BMK1.<base64url(payload JSON)>.<base64url(Ed25519 signature over "BMK1.<payload>")>
```

Payload: `{"v":1,"tier":"pro","email":"buyer@example.com","session":"cs_...","iat":<unix seconds>}`
with an optional `exp` (unix seconds); the service does not set one, so keys it issues are
perpetual.

Public key (embedded in the CLI and in `src/index.js`):

```text
h8tzU24qynHmmF39v3MBcdl6KtCtOdK83YDelQQ0Jq4
```

## Endpoints

| Method | Path | Behaviour |
| --- | --- | --- |
| `GET` | `/claim?session_id=cs_…` | Fetches the Checkout Session from Stripe, requires `payment_status` of `paid` or `no_payment_required`, mints at most once per session (KV key `session:<id>`), and returns an HTML page with the key and a copy button. |
| `POST` | `/webhook` | Stripe webhook backup. Verifies `Stripe-Signature`, then mints for `checkout.session.completed` and `checkout.session.async_payment_succeeded`. |
| `GET` | `/health` | `{"ok":true,"mode":"test"|"live"}`. |

Errors are HTML pages: `400` for a malformed session id, `402` while payment is still unpaid, `409`
when Stripe returns no customer email, `500` for a Stripe or signing failure.

`STRIPE_API` (default `https://api.stripe.com`) exists so a local run can point at the Stripe CLI
proxy. A live key is refused unless `ALLOW_LIVE=1`.

## Local run

The seed is stored in the workstation secret store as `BATCHMARK_LICENCE_SIGNING_KEY` (base64url
Ed25519 seed). Materialise the gitignored `.dev.vars` without printing it:

```sh
cd services/licence
secrets run BATCHMARK_LICENCE_SIGNING_KEY -- sh -c \
  'printf "LICENCE_SIGNING_KEY=%s\n" "$BATCHMARK_LICENCE_SIGNING_KEY" > .dev.vars'
chmod 600 .dev.vars
```

Three terminals:

```sh
# 1. Stripe CLI proxy: answers GET /v1/checkout/sessions/<id> with the logged-in sandbox session.
node ~/.agents/skills/stripe-sandbox/cli-proxy.mjs 12111

# 2. Worker, with the proxy as the Stripe API. Test keys only; no secret key lives in a file.
npx wrangler@4.45.0 dev --local --port 8788 \
  --var "STRIPE_KEY:via-proxy" \
  --var "STRIPE_API:http://127.0.0.1:12111"

# 3. Claim a paid sandbox session (create the payment link with this redirect:
#    http://localhost:8788/claim?session_id={CHECKOUT_SESSION_ID}).
curl -s "http://127.0.0.1:8788/claim?session_id=cs_test_..." | grep -o 'BMK1\.[^<]*'
```

`npx wrangler@4.45.0 dev --local --port 8788` uses a local KV namespace, so repeated claims during
development return the same key for the same session. Stop the proxy, wrangler and `workerd` when
done.

To exercise the webhook instead, run `stripe listen --forward-to http://127.0.0.1:8788/webhook`
and pass `--var "STRIPE_WEBHOOK_SECRET:$(stripe listen --print-secret 2>/dev/null)"`.
Never grep or tail the listen log: it prints the signing secret.

## Issuing keys without Stripe

For local testing, the Rust bin signs with the same seed:

```sh
secrets run LICENCE_SIGNING_KEY=BATCHMARK_LICENCE_SIGNING_KEY -- \
  cargo run -p batchmark-licence --bin licence-mint -- \
  --email dev@batchmark.local --session cs_test_demo --days 30 > /tmp/batchmark.key
```

## Deploying later

Not deployed yet. When it is:

1. `npx wrangler@4.45.0 kv namespace create LICENCES` and put the returned id in
   `wrangler.jsonc` (the checked-in id is a placeholder for local development).
2. `npx wrangler@4.45.0 secret put LICENCE_SIGNING_KEY` (paste the seed from
   `secrets run BATCHMARK_LICENCE_SIGNING_KEY -- sh -c 'printf %s "$BATCHMARK_LICENCE_SIGNING_KEY"'`),
   plus `STRIPE_KEY` and `STRIPE_WEBHOOK_SECRET`.
3. Point the Checkout success URL at `https://<host>/claim?session_id={CHECKOUT_SESSION_ID}` and
   register `https://<host>/webhook` as the Stripe webhook endpoint.
