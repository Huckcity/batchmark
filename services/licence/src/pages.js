// What a buyer reads after paying: the claim page, the error page and the email.
// Colours and type follow site/identity.md.

const DESIGNER = "https://batchmark.dev/designer/";

const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

export const escapeHtml = (value) =>
  String(value).replace(
    /[&<>"']/g,
    (character) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[character],
  );

/** The UTC day of a unix time in words, matching `crates/licence::format_date`. */
export function formatDate(unixSeconds) {
  const date = new Date(unixSeconds * 1000);
  return `${date.getUTCDate()} ${MONTHS[date.getUTCMonth()]} ${date.getUTCFullYear()}`;
}

/** The designer with the key after the hash, which a browser does not send to any server. */
const unlockLink = (key, designer = DESIGNER) => `${designer}#key=${key}`;

const STYLE = `
  :root { color-scheme: light; --ink: #16191d; --muted: #4a5058; --dim: #5a6069; --line: #d6d1c5;
          --accent: #175c3a; --wash: #e6f1eb; --mono: ui-monospace, "SFMono-Regular", Menlo, Consolas, "Liberation Mono", monospace; }
  * { box-sizing: border-box; }
  body { margin: 0; background: #f5f2ea; color: var(--ink); font: 16px/1.6 "Avenir Next", "Segoe UI", system-ui, -apple-system, sans-serif; }
  header { background: #fff; border-bottom: 1px solid var(--line); }
  header a { display: flex; align-items: center; gap: 10px; max-width: 860px; margin: 0 auto; padding: 18px 24px;
             color: inherit; font-weight: 700; font-size: 17px; letter-spacing: -.02em; line-height: 1; text-decoration: none; }
  header svg { width: 32px; height: 19px; }
  .rule { height: 4px; background: repeating-linear-gradient(90deg, var(--line) 0 1px, transparent 1px 16px); }
  main { max-width: 860px; margin: 0 auto; padding: 48px 24px 72px; }
  .eyebrow { margin: 0 0 12px; color: var(--accent); font: 600 11px/1.5 var(--mono); letter-spacing: .14em; text-transform: uppercase; }
  h1 { margin: 0; font-size: clamp(30px, 5vw, 44px); line-height: 1.1; letter-spacing: -.028em; }
  h2 { margin: 0 0 14px; font-size: 20px; line-height: 1.3; letter-spacing: -.015em; }
  p { margin: 0 0 14px; }
  a { color: var(--accent); text-underline-offset: 3px; }
  .lede { margin: 16px 0 26px; color: var(--muted); font-size: 17px; }
  .lede strong { color: var(--ink); overflow-wrap: anywhere; }
  .card { margin-top: 22px; padding: 26px; background: #fff; border: 1px solid var(--line); border-radius: 2px; }
  .card p { color: var(--muted); }
  .btn { display: inline-flex; align-items: center; justify-content: center; min-height: 48px; padding: 8px 22px; border: 1px solid #7d786c;
         border-radius: 2px; background: #fff; color: var(--ink); font-family: inherit; font-size: 15px; font-weight: 600; line-height: 1.3; text-align: center; text-decoration: none; cursor: pointer; }
  .btn:hover { border-color: var(--accent); background: var(--wash); color: var(--accent); }
  .btn-primary { border-color: var(--accent); background: var(--accent); color: #fff; }
  .btn-primary:hover { background: #10452b; border-color: #10452b; color: #fff; }
  :focus-visible { outline: 2px solid var(--accent); outline-offset: 3px; }
  .key { display: block; margin: 0 0 14px; padding: 14px 16px; border: 1px dashed #7d786c; border-radius: 2px; background: #fcfaf3;
         font: 13px/1.6 var(--mono); overflow-wrap: anywhere; user-select: all; }
  ol { margin: 0; padding-left: 22px; color: var(--muted); }
  li { margin-bottom: 8px; padding-left: 4px; }
  li::marker { color: var(--accent); font-weight: 700; }
  details { margin-top: 22px; color: var(--muted); }
  summary { color: var(--ink); font-weight: 600; cursor: pointer; }
  pre { margin: 14px 0 0; padding: 16px 18px; overflow-x: auto; background: #181c20; color: #f0ede6; border-radius: 2px; font: 13px/1.65 var(--mono); }
  .note { margin: 26px 0 0; color: var(--dim); font-size: 14px; }
  @media (max-width: 560px) { main { padding-top: 34px; } .card { padding: 20px 18px; } .btn { width: 100%; } }
`;

const page = (title, body) => `<!doctype html>
<html lang="en-GB">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<meta name="referrer" content="no-referrer">
<title>${title}</title>
<style>${STYLE}</style>
</head>
<body>
<header><a href="https://batchmark.dev/"><svg viewBox="0 0 34 20" aria-hidden="true"><path d="M0 0h3v20H0zM5 0h2v20H5zM10 0h4v20h-4zM17 0h2v20h-2zM22 0h3v20h-3zM28 0h2v20h-2z"/></svg>Batchmark</a><div class="rule"></div></header>
<main>
${body}
</main>
</body>
</html>`;

export function keyPage({ key, email, mailed, paidUntil }, designer) {
  const safeKey = escapeHtml(key);
  const lede = `This key belongs to <strong>${escapeHtml(email)}</strong>${mailed ? ", and we have emailed it to that address so you can find it again" : ""}.`;
  const term = paidUntil
    ? ` It covers your paid year until ${escapeHtml(formatDate(paidUntil))} (with a 14-day grace period), and we email a fresh key when your subscription renews.`
    : "";
  return page(
    "Your Batchmark Pro licence key",
    `  <p class="eyebrow">Batchmark Pro</p>
  <h1>Thank you. Here is your licence key</h1>
  <p class="lede">${lede}</p>
  <a class="btn btn-primary" id="open" href="${escapeHtml(unlockLink(key, designer))}">Open the designer with Pro unlocked</a>

  <section class="card" aria-labelledby="key-title">
    <h2 id="key-title">Your key</h2>
    <p>The button above puts the key in for you, and that browser remembers it. To print from another computer, open the designer there and paste the key into the box called Pro licence key.</p>
    <code class="key" id="key">${safeKey}</code>
    <button type="button" class="btn" id="copy">Copy the key</button>
  </section>

  <section class="card" aria-labelledby="first-title">
    <h2 id="first-title">Print your first batch</h2>
    <ol>
      <li>Choose your product spreadsheet. The columns are matched for you and you can change them.</li>
      <li>Set the size of the labels in your printer.</li>
      <li>Look at any rows that need fixing, then fix them or leave them out.</li>
      <li>Download the PDF or the ZPL file. The steps for printing each one are at the bottom of the page.</li>
    </ol>
  </section>

  <details>
    <summary>Using the key on the command line</summary>
    <pre>batchmark licence check --file batchmark.key
batchmark batch --doc label.json --csv rows.csv --outdir out --licence batchmark.key</pre>
  </details>

  <p class="note">Keep this key to yourself. It covers up to five label printers.${term} If you lose it or need help, write to <a href="mailto:support@batchmark.dev">support@batchmark.dev</a> from the address you paid with.</p>
<script>
  const button = document.getElementById("copy");
  const key = document.getElementById("key");
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(key.textContent.trim());
      button.textContent = "Copied";
    } catch {
      getSelection().selectAllChildren(key);
      button.textContent = "Press Ctrl and C to copy";
    }
    setTimeout(() => { button.textContent = "Copy the key"; }, 3000);
  });
</script>`,
  );
}

export function errorPage(message) {
  return page(
    "Batchmark licence",
    `  <p class="eyebrow">Batchmark Pro</p>
  <h1>There is no key to show yet</h1>
  <p class="lede">${escapeHtml(message)}</p>
  <p>If you have paid, write to <a href="mailto:support@batchmark.dev">support@batchmark.dev</a> with your receipt and we will send you your key.</p>`,
  );
}

export function licenceMail({ key, paidUntil, renewal = false }, designer) {
  const link = unlockLink(key, designer);
  const opening = renewal
    ? "Your Batchmark Pro subscription has renewed. Here is your new licence key, which replaces the one from your previous year."
    : "Thank you for buying Batchmark Pro.";
  const validity = paidUntil
    ? `This key covers your paid year until ${formatDate(paidUntil)} (with a 14-day grace period). When your subscription renews each year, we email you a fresh key.`
    : "When your subscription renews each year, we email you a fresh key.";
  const steps = renewal
    ? [
        "Open the designer with the link above. It replaces the old key in that browser automatically.",
        "If you print from other computers, open batchmark.dev/designer there and paste the key below into the box called Pro licence key.",
      ]
    : [
        "Open the designer with the link above. Pro is unlocked in that browser from then on.",
        "Choose your product spreadsheet, set the size of your labels and look at any rows that need fixing.",
        "Download the PDF or the ZPL file and print it. The steps for each one are on the page.",
      ];
  const other = renewal
    ? "Your renewed key:"
    : "To print from another computer, open batchmark.dev/designer there and paste this key into the box called Pro licence key:";
  const keep = `Keep this email so you can find the key again. The key covers up to five label printers. ${validity}`;
  const cli =
    "If your IT team uses the command line program, save the key as batchmark.key and add --licence batchmark.key to the batch command.";
  const help = "If anything does not work, reply to this email.";
  return {
    subject: renewal ? "Your renewed Batchmark Pro licence key" : "Your Batchmark Pro licence key",
    text: [
      opening,
      `Open the designer with Pro unlocked:\n${link}`,
      steps.map((step, index) => `${index + 1}. ${step}`).join("\n"),
      `${other}\n\n${key}`,
      keep,
      cli,
      help,
    ].join("\n\n"),
    html: `<div style="font:16px/1.6 'Segoe UI',system-ui,sans-serif;color:#16191d">
<p>${escapeHtml(opening)}</p>
<p><a href="${escapeHtml(link)}" style="display:inline-block;padding:12px 20px;background:#175c3a;color:#ffffff;text-decoration:none;font-weight:600">Open the designer with Pro unlocked</a></p>
<ol>${steps.map((step) => `<li>${escapeHtml(step)}</li>`).join("")}</ol>
<p>${escapeHtml(other)}</p>
<pre style="white-space:pre-wrap;word-break:break-all;padding:12px;border:1px dashed #7d786c;background:#fcfaf3;font:13px/1.6 Consolas,Menlo,monospace">${escapeHtml(key)}</pre>
<p>${escapeHtml(keep)}</p>
<p>${escapeHtml(cli)}</p>
<p>${escapeHtml(help)}</p>
</div>`,
  };
}
