# Batchmark licence service

A Cloudflare Worker that turns a paid Stripe Checkout Session into one offline Batchmark Pro
licence key, shows it on a page whose button opens the designer with Pro unlocked, and emails it. Keys
are checked offline by `crates/licence`, in the browser designer (as WebAssembly) and in the command
line program, against an embedded Ed25519 public key. This service is the only holder of the private
half.

Key format (same code path in `crates/licence`):

```text
BMK1.<base64url(payload JSON)>.<base64url(Ed25519 signature over "BMK1.<payload>")>
```

Payload: `{"v":1,"tier":"pro","email":"buyer@example.com","session":"cs_...","iat":<unix seconds>}`
with an optional `exp` (unix seconds); the service does not set one, so keys it issues are
perpetual.

Public key (embedded in `crates/licence` and in `src/index.js`):

```text
h8tzU24qynHmmF39v3MBcdl6KtCtOdK83YDelQQ0Jq4
```

## Endpoints

| Method | Path | Behaviour |
| --- | --- | --- |
| `GET` | `/claim?session_id=cs_…` | Fetches the Checkout Session from Stripe, requires `payment_status` of `paid` or `no_payment_required`, checks that the session came from one of `PAYMENT_LINKS`, mints at most once per session (KV key `session:<id>`), emails the key, and returns an HTML page with the key, a copy button and a link to `/designer/#key=<key>`. The part after `#` is never sent to a server. |
| `POST` | `/webhook` | Stripe webhook backup. Verifies `Stripe-Signature`, then mints for `checkout.session.completed` and `checkout.session.async_payment_succeeded`. |
| `GET` | `/health` | `{"ok":true,"mode":"test"|"live"}`. |

Errors are HTML pages: `400` for a malformed session id, `402` while payment is still unpaid, `403`
when the payment was for another product, `409` when Stripe returns no customer email, `500` for a
Stripe or signing failure. The webhook answers `200` for unpaid and other products' sessions.

The Stripe account sells other products as well, and Stripe tells this webhook about every checkout.
`PAYMENT_LINKS` in `wrangler.live.jsonc` lists the links that sell Batchmark Pro. Add a new link there
before it goes on sale, or its buyers get no key.

`STRIPE_API` (default `https://api.stripe.com`) exists so a local run can point at the Stripe CLI
proxy. A live key is refused unless `ALLOW_LIVE=1`.

## Tests

```sh
cd services/licence && npm test
```

They run the Worker against a stand-in for Stripe, with the public test seed.

## Local run

Local runs sign with the public test seed (32 bytes of `0x07`), so nothing made on a workstation is
accepted by the live designer or the released program. Three terminals:

```sh
# 1. Stripe CLI proxy: answers GET /v1/checkout/sessions/<id> with the logged-in sandbox session.
node ~/.agents/skills/stripe-sandbox/cli-proxy.mjs 12111

# 2. The designer, built to accept keys signed with the test seed.
tools/build-designer.sh --test-key   # writes target/designer-test/pkg; serve it as /designer/pkg/

# 3. The Worker, with the proxy as the Stripe API.
cd services/licence && npx wrangler@4.45.0 dev --local --port 8788 \
  --var "STRIPE_KEY:via-proxy" \
  --var "STRIPE_API:http://127.0.0.1:12111" \
  --var "LICENCE_SIGNING_KEY:BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc" \
  --var "LICENCE_PUBLIC_KEY:6kpsY-KcUgq-9VB7Ey7F-ZVHdq6-vnuSQh7qaRRG0iw" \
  --var "PAYMENT_LINKS:plink_1UiJhmRCupACf0ZE3yTKLpul" \
  --var "DESIGNER_URL:http://127.0.0.1:8000/designer/"
```

The sandbox payment link in `site/sandbox-links.json` returns to `http://localhost:8788/claim/`. Pay
with `4242 4242 4242 4242`. To exercise the webhook, run
`stripe listen --events checkout.session.completed --forward-to http://localhost:8788/webhook` and pass
`--var "STRIPE_WEBHOOK_SECRET:$(stripe listen --print-secret 2>/dev/null)"`. Never grep or tail the
listen log: it prints the signing secret. Cancel the sandbox subscription afterwards, and stop the
proxy, wrangler and `workerd`.

## Keys without Stripe

```sh
LICENCE_SIGNING_KEY=BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc \
  cargo run -p batchmark-licence --bin licence-mint -- --email dev@example.com --days 30
```

That key works only in a test build. The live seed is in the workstation secret store as
`BATCHMARK_LICENCE_SIGNING_KEY` and in the Worker as `LICENCE_SIGNING_KEY`; use it only to replace a
customer's lost key.

## Deploy

```sh
npx wrangler@4.45.0 deploy --config wrangler.live.jsonc
curl https://licence.batchmark.dev/health     # {"ok":true,"mode":"live"}
```

The Worker is `batchmark-licence` on `licence.batchmark.dev`. Its secrets are `STRIPE_KEY`,
`STRIPE_WEBHOOK_SECRET`, `LICENCE_SIGNING_KEY` and `EMAIL_TOKEN`. The Checkout success URL is
`https://licence.batchmark.dev/claim?session_id={CHECKOUT_SESSION_ID}`.
