import init, {
  emit_zpl,
  gs1_check,
  gs1_check_elements,
  layout_json,
  render_png,
  render_svg,
} from "./pkg/batchmark_designer_wasm.js";
import { createBatch } from "./batch.js";
import { FORMATS, bareNumber, barAdvice, barcodeValue, buildLabel, gs1Elements, writeElements } from "./label.js";
import { licence, memory } from "./licence.js";
import { explainIssue } from "./rows.js";

/*
 * The page has two views that share the label size, the barcode format, the licence key and the
 * preview: one label typed into the form, and a spreadsheet with a label for each row (batch.js).
 */

const $ = (id) => document.getElementById(id);
const SETTINGS = "batchmark.batch";

const state = {
  engineReady: false,
  view: "single",
  orientation: "Landscape",
  manualGs1: false,
  gs1: null,
  latest: null,
  renderSeq: 0,
  renderTimer: 0,
  toastTimer: 0,
  objectUrl: "",
  /** Label size and barcode format of the view that is not showing. */
  parked: {
    single: { preset: "70x45", width: 70, height: 45, dpi: 300, symbology: "gs1-128" },
    batch: { preset: "100x150", width: 100, height: 150, dpi: 203, symbology: "gs1-128" },
  },
};

const els = {
  product: $("product-name"),
  gtin: $("gtin"),
  lot: $("lot"),
  dateKind: $("date-kind"),
  expiry: $("expiry"),
  copies: $("copies"),
  width: $("label-width"),
  height: $("label-height"),
  dpi: $("dpi"),
  preset: $("stock-preset"),
  gs1Input: $("gs1-input"),
  gs1Status: $("gs1-status"),
  gs1Panel: $("gs1-panel"),
  gs1Mode: $("gs1-mode"),
  gtinHint: $("gtin-hint"),
  symWarning: $("sym-warning"),
  preview: $("preview"),
  paper: $("paper"),
  empty: $("empty-state"),
  errorState: $("error-state"),
  errorCopy: $("error-copy"),
  meta: $("preview-meta"),
  diagnostics: $("diagnostics"),
  diagTitle: $("diag-title"),
  diagList: $("diag-list"),
  toast: $("toast"),
};

const PRESETS = {
  "70x45": [70, 45],
  "50x30": [50, 30],
  "100x50": [100, 50],
  "100x150": [100, 150],
  "4x6": [101.6, 152.4],
};

// ------------------------------------------------------------------ helpers

function clamp(value, low, high, fallback) {
  const number = Number(value);
  if (value === "" || !Number.isFinite(number)) return fallback;
  return Math.min(high, Math.max(low, number));
}

function clean(value) {
  return String(value ?? "").trim();
}

function formatNumber(value) {
  return Number.isInteger(value) ? String(value) : value.toFixed(1);
}

function stock() {
  return {
    width: clamp(els.width.value, 20, 300, 70),
    height: clamp(els.height.value, 15, 300, 45),
    dpi: Math.round(clamp(els.dpi.value, 72, 600, 300)),
  };
}

function symbology() {
  return document.querySelector('input[name="symbology"]:checked')?.value || "gs1-128";
}

function selectSymbology(value) {
  const radio = document.querySelector(`input[name="symbology"][value="${value}"]`);
  if (radio) radio.checked = true;
}

function paintList(list, sentences) {
  list.replaceChildren(
    ...sentences.map((sentence) => {
      const item = document.createElement("li");
      item.textContent = sentence;
      return item;
    }),
  );
}

// ------------------------------------------------------------------ preview

function setDiagnostics(kind, title, notes = []) {
  els.diagnostics.dataset.state = kind;
  els.diagTitle.textContent = title;
  paintList(els.diagList, notes);
  els.diagList.hidden = !notes.length;
}

function setDownloads(enabled) {
  for (const id of ["download-png", "download-svg", "download-zpl"]) $(id).disabled = !enabled;
}

function paintPaper() {
  const { width, height } = stock();
  els.paper.style.setProperty("--paper-ratio", `${width} / ${height}`);
  els.paper.dataset.shape = height > width * 1.1 ? "tall" : "wide";
}

/** Show the blank label, a list of reasons there is no label, or the label itself. */
function show(part) {
  els.empty.hidden = part !== "empty";
  els.errorState.hidden = part !== "error";
  els.preview.hidden = part !== "label";
  document.body.dataset.render = part === "label" ? "done" : part;
  if (part === "label") return;
  state.latest = null;
  state.renderSeq += 1;
  els.preview.removeAttribute("src");
  if (state.objectUrl) URL.revokeObjectURL(state.objectUrl);
  state.objectUrl = "";
  paintPaper();
  setDownloads(false);
}

function sizeText() {
  const { width, height, dpi } = stock();
  return `${formatNumber(width)} × ${formatNumber(height)} mm · ${dpi} dpi`;
}

function showEmpty() {
  show("empty");
  els.meta.textContent = sizeText();
  setDiagnostics("idle", state.engineReady ? "Ready" : "Starting up");
}

/** Reasons are whole sentences. `title` says which label they are about. */
function showProblem(title, reasons) {
  show("error");
  $("error-title").textContent = title;
  paintList(els.errorCopy, reasons);
  els.meta.textContent = sizeText();
  setDiagnostics("error", "No label to print");
}

/** Draw a finished label document and say what to watch for. */
async function showLabel(label, alt, notes = []) {
  const docJson = JSON.stringify(label.doc);
  const { dpi } = stock();
  const sequence = ++state.renderSeq;
  const png = render_png(docJson, dpi);
  const layout = JSON.parse(layout_json(docJson, dpi));
  const problems = (layout.diagnostics || []).filter((entry) => entry.severity === "Error");
  if (problems.length) {
    showProblem("This label could not be made", problems.map((entry) => `${entry.message}.`));
    return;
  }
  const url = URL.createObjectURL(new Blob([png], { type: "image/png" }));
  await new Promise((resolve, reject) => {
    els.preview.onload = resolve;
    els.preview.onerror = () => reject(new Error("This browser could not draw the label."));
    els.preview.src = url;
  });
  if (sequence !== state.renderSeq) {
    URL.revokeObjectURL(url);
    return;
  }
  if (state.objectUrl) URL.revokeObjectURL(state.objectUrl);
  state.objectUrl = url;
  state.latest = { png, docJson, dpi };
  paintPaper();
  show("label");
  els.preview.alt = alt;
  els.meta.textContent = sizeText();
  if (notes.length) setDiagnostics("warning", "Check this before you print", notes);
  else setDiagnostics("ok", "Ready to print");
}

// ----------------------------------------------------------------- one label

function singleContent() {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(els.expiry.value);
  return {
    product: clean(els.product.value),
    code: clean(els.gtin.value),
    lot: clean(els.lot.value),
    date: match ? { y: Number(match[1]), m: Number(match[2]), d: Number(match[3]) } : null,
    dateKind: els.dateKind.value,
  };
}

/** The barcode of the form as `{ barcode }`, or `{ problem }` in words. */
function singleBarcode(content) {
  const chosen = symbology();
  const format = FORMATS[chosen];
  if (format.takes === "gs1") {
    if (!state.gs1?.canonical) return { barcode: null };
    const elements = state.gs1.elements.map(({ ai, value }) => [ai, value]);
    return {
      barcode: { symbology: chosen, payload: state.gs1.canonical, gs1: true, text: writeElements(elements), elements },
    };
  }
  if (!content.code) return { barcode: null };
  const { value, problem } = barcodeValue(chosen, content.code);
  return problem ? { problem } : { barcode: { symbology: chosen, payload: value, gs1: false, text: value } };
}

function scheduleRender() {
  window.clearTimeout(state.renderTimer);
  state.renderTimer = window.setTimeout(renderNow, 35);
}

async function renderNow() {
  if (!state.engineReady) return;
  if (state.view === "batch") {
    batch.recheck();
    return;
  }
  const content = singleContent();
  if (!content.product && !content.code && !content.lot && !content.date) {
    showEmpty();
    return;
  }
  document.body.dataset.render = "pending";
  const chosen = symbology();
  const format = FORMATS[chosen];
  try {
    const { barcode, problem } = singleBarcode(content);
    if (problem) {
      showProblem("This label could not be made", [problem]);
      return;
    }
    const copies = Math.round(clamp(els.copies.value, 1, 64, 1));
    const label = buildLabel({ content, barcode, stock: stock(), copies });
    if (label.error) {
      showProblem("This label could not be made", [
        format.accepts
          ? `${format.name} cannot hold “${content.code}”. It takes ${format.accepts}.`
          : `The barcode number does not fit ${format.name}. ${label.error}.`,
      ]);
      return;
    }
    const notes = [...label.notes];
    if (!barcode) notes.push("There is no barcode on this label yet. Type a barcode number to add one.");
    if (barcode?.gs1 && !state.gs1.ok) {
      notes.push("The GS1 check found a mistake, so a retailer could reject this barcode. The GS1 check below says what is wrong.");
    }
    if (label.cut) notes.push("The product name is too long for the label, so it is cut short.");
    const advice = barcode ? barAdvice(chosen, label.bar) : "";
    if (advice) notes.push(advice);
    const locked = format.pro && !licence.pro;
    if (locked) notes.push(`${format.name} needs a Pro licence key to download. GS1-128, Code 128, QR and Data Matrix are free.`);
    const alt = `Preview of the label for ${content.product || "this product"}${content.code ? `, barcode number ${content.code}` : ""}`;
    await showLabel(label, alt, notes);
    setDownloads(Boolean(state.latest) && !locked);
  } catch (error) {
    showProblem("This label could not be made", [String(error?.message || error)]);
  }
}

// ---------------------------------------------------------------- GS1 panel

function setGs1Status(kind, label) {
  els.gs1Status.dataset.state = kind;
  els.gs1Status.textContent = label;
}

function gs1Placeholder(text) {
  const placeholder = document.createElement("p");
  placeholder.className = "gs1-placeholder";
  placeholder.textContent = text;
  els.gs1Panel.replaceChildren(placeholder);
  els.gs1Panel.dataset.state = "empty";
}

const GS1_NAMES = { "01": "Barcode number", 10: "Lot", 15: "Best before", 17: "Use by" };

function renderGs1Panel(result) {
  els.gs1Panel.replaceChildren();
  const { elements, issues } = result;
  if (elements.length) {
    const list = document.createElement("ul");
    list.className = "gs1-elements";
    for (const element of elements) {
      const item = document.createElement("li");
      item.className = "gs1-element";
      const ai = document.createElement("span");
      ai.className = "ai";
      ai.textContent = `(${element.ai})`;
      ai.title = GS1_NAMES[element.ai] ?? "";
      const value = document.createElement("span");
      value.className = "value";
      value.textContent = element.value;
      item.append(ai, value);
      if (GS1_NAMES[element.ai]) {
        const name = document.createElement("span");
        name.className = "name";
        name.textContent = GS1_NAMES[element.ai];
        item.append(name);
      }
      list.append(item);
    }
    els.gs1Panel.append(list);
  }
  if (issues.length) {
    const list = document.createElement("ul");
    list.className = "issue-list";
    for (const issue of issues) {
      const item = document.createElement("li");
      item.className = "gs1-issue";
      item.textContent = explainIssue(issue, elements);
      list.append(item);
    }
    els.gs1Panel.append(list);
  }
  els.gs1Panel.dataset.state = result.ok ? "valid" : "invalid";
  if (result.ok) setGs1Status("valid", "Valid");
  else setGs1Status("invalid", `${issues.length} problem${issues.length === 1 ? "" : "s"}`);
}

function updateSymbologyWarning() {
  els.symWarning.hidden = !(state.view === "single" && symbology() === "code128" && clean(els.gtin.value));
}

function checkGs1(run) {
  try {
    state.gs1 = JSON.parse(run());
  } catch (error) {
    state.gs1 = { ok: false, elements: [], issues: [{ code: "ui", message: String(error), ai: null }], canonical: "" };
  }
  renderGs1Panel(state.gs1);
}

/** Check what is in the GS1 box, whether the form filled it or someone typed it. */
function refreshGs1() {
  updateSymbologyWarning();
  if (!state.engineReady) return;
  const text = clean(els.gs1Input.value);
  if (!text) {
    state.gs1 = null;
    gs1Placeholder("Type a barcode number, lot or date above and the GS1 data is built and checked here. You can also type GS1 data yourself.");
    setGs1Status("empty", "No data");
    return;
  }
  checkGs1(() =>
    state.manualGs1 ? gs1_check(text) : gs1_check_elements(JSON.stringify(gs1Elements(singleContent()))),
  );
}

function syncGs1FromFields() {
  els.gs1Input.value = writeElements(gs1Elements(singleContent()));
  state.manualGs1 = false;
  els.gs1Mode.textContent = "from fields";
  refreshGs1();
}

function updateGtinHint() {
  if (!state.engineReady) return;
  const number = bareNumber(els.gtin.value);
  const say = (text, kind) => {
    els.gtinHint.textContent = text;
    els.gtinHint.classList.toggle("is-ok", kind === "ok");
    els.gtinHint.classList.toggle("is-error", kind === "error");
    els.gtin.setAttribute("aria-invalid", String(kind === "error"));
  };
  if (!number) {
    say("Type the 8, 12, 13 or 14 digits and the check digit is tested.");
    return;
  }
  if (FORMATS[symbology()].takes === "text" && /\D/.test(number)) {
    say(`${FORMATS[symbology()].name} can hold your own codes as well as barcode numbers.`);
    return;
  }
  const [element] = gs1Elements({ code: number });
  const result = JSON.parse(gs1_check_elements(JSON.stringify([element])));
  if (result.ok) say("The check digit is right.", "ok");
  else say(explainIssue(result.issues[0], [{ ai: "01", value: number }]), "error");
}

function onDataInput() {
  updateGtinHint();
  if (state.manualGs1) refreshGs1();
  else syncGs1FromFields();
  scheduleRender();
}

// ------------------------------------------------------------------ downloads

function slug(value) {
  const text = String(value || "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
  return text.slice(0, 40).replace(/-+$/, "") || "label";
}

function save(blob, name) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = name;
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  return url;
}

function download(kind) {
  if (!state.latest) return;
  const copies = Math.round(clamp(els.copies.value, 1, 64, 1));
  const files = {
    png: ["image/png", () => state.latest.png],
    svg: ["image/svg+xml", () => render_svg(state.latest.docJson, state.latest.dpi)],
    zpl: ["text/plain", () => emit_zpl(state.latest.docJson, copies)],
  };
  try {
    const [type, make] = files[kind];
    const blob = new Blob([make()], { type });
    const url = save(blob, `batchmark-${slug(clean(els.gtin.value))}.${kind}`);
    window.setTimeout(() => URL.revokeObjectURL(url), 1200);
    showToast(`${kind.toUpperCase()} downloaded, ${Math.max(1, Math.round(blob.size / 1024))} KB`);
  } catch (error) {
    showToast(`The file could not be made. ${error?.message || error}`);
  }
}

function showToast(message) {
  els.toast.textContent = message;
  els.toast.classList.add("is-visible");
  window.clearTimeout(state.toastTimer);
  state.toastTimer = window.setTimeout(() => els.toast.classList.remove("is-visible"), 2600);
}

// ---------------------------------------------------------------- label size

function setOrientation(orientation) {
  state.orientation = orientation;
  for (const button of document.querySelectorAll("[data-orientation]")) {
    const active = button.dataset.orientation === orientation;
    button.classList.toggle("is-active", active);
    button.setAttribute("aria-pressed", String(active));
  }
}

function setStock({ preset, width, height, dpi }) {
  els.preset.value = preset;
  els.width.value = String(width);
  els.height.value = String(height);
  if (dpi) els.dpi.value = String(dpi);
  if (width !== height) setOrientation(width > height ? "Landscape" : "Portrait");
  paintStockText();
}

function paintStockText() {
  const { width, height, dpi } = stock();
  for (const place of document.querySelectorAll("[data-stock-size]")) {
    place.textContent = `${formatNumber(width)} × ${formatNumber(height)} mm`;
  }
  for (const place of document.querySelectorAll("[data-stock-dpi]")) place.textContent = `${dpi} dpi`;
}

function onStockChange() {
  paintStockText();
  paintPaper();
  rememberBatch();
  scheduleRender();
}

// --------------------------------------------------------------------- views

function currentSetup() {
  return { preset: els.preset.value, ...stock(), symbology: symbology() };
}

/** The label size and format of the last batch, so a weekly run starts where the last one ended. */
function rememberBatch() {
  if (state.view === "batch") memory.set(SETTINGS, JSON.stringify(currentSetup()));
}

function recallBatch() {
  try {
    const saved = JSON.parse(memory.get(SETTINGS) ?? "null");
    if (saved && FORMATS[saved.symbology] && saved.width >= 20 && saved.height >= 15) state.parked.batch = saved;
  } catch {
    memory.remove(SETTINGS);
  }
}

function setView(view) {
  if (view !== state.view) {
    state.parked[state.view] = currentSetup();
    state.view = view;
    setStock(state.parked[view]);
    selectSymbology(state.parked[view].symbology);
  }
  document.body.dataset.view = view;
  for (const part of document.querySelectorAll("[data-mode]")) part.hidden = part.dataset.mode !== view;
  for (const tab of document.querySelectorAll(".mode")) {
    if (tab.dataset.view === view) tab.setAttribute("aria-current", "page");
    else tab.removeAttribute("aria-current");
  }
  $("proof-title").textContent = view === "batch" ? "Your labels" : "Your label";
  $("empty-title").textContent = view === "batch" ? "Your labels appear here" : "Blank label";
  $("empty-copy").textContent =
    view === "batch"
      ? "Choose a spreadsheet and its first label is shown here."
      : "Choose a label size, then type a product name and barcode number. The preview updates as you type.";
  updateSymbologyWarning();
  paintFormats();
  paintPaper();
  if (!state.engineReady) return;
  updateGtinHint();
  if (view === "batch") batch.enter();
  else renderNow();
}

function viewFromAddress() {
  return location.hash === "#spreadsheet" ? "batch" : location.hash === "#label" ? "single" : state.view;
}

/** Put a spreadsheet row into the form, at the size and format the batch uses. */
function openSingle(content) {
  state.parked.single = currentSetup();
  els.product.value = content.product;
  els.gtin.value = content.code;
  els.lot.value = content.lot;
  els.dateKind.value = content.dateKind;
  const two = (value) => String(value).padStart(2, "0");
  els.expiry.value = content.date?.d ? `${content.date.y}-${two(content.date.m)}-${two(content.date.d)}` : "";
  els.copies.value = "1";
  syncGs1FromFields();
  setView("single");
  location.hash = "#label";
  window.scrollTo({ top: 0 });
}

// ------------------------------------------------------------------- licence

function paintFormats() {
  $("format-lock").textContent = licence.pro ? "unlocked" : "preview only";
  const format = FORMATS[symbology()];
  $("format-help").textContent = {
    gs1: "Holds the barcode number, lot and date. Retailers and depots ask for GS1-128 on cases.",
    gtin14: "Holds a 14-digit case number, without the lot or date.",
    gtin13: "Holds a 13-digit product number, the kind scanned at a till.",
    gtin12: "Holds a 12-digit product number, the kind scanned at a till in North America.",
    gtin8: "Holds an 8-digit product number for very small packs.",
    upce: "Holds a short UPC of 6 to 8 digits for very small packs.",
    text: `Holds your own codes, such as a shelf or stock number. It takes ${format.accepts}.`,
  }[format.takes];
}

function paintLicence() {
  const { claims } = licence;
  $("licence-entry").hidden = claims.ok;
  $("licence-active").hidden = !claims.ok;
  $("licence-state").textContent = claims.ok ? "unlocked" : "not added";
  $("licence-state").dataset.state = claims.ok ? "ok" : "none";
  $("licence-owner").textContent = claims.ok
    ? `Licensed to ${claims.email}. ${claims.expires ? `It runs until ${claims.expires}.` : "It has no end date."}`
    : "";
  $("licence-error").hidden = !claims.message;
  $("licence-error").textContent = claims.message ?? "";
  $("nav-licence").textContent = claims.ok ? "Pro unlocked" : "I have a key";
  document.body.dataset.licence = claims.ok ? "pro" : "free";
  paintFormats();
  batch.licenceChanged();
  if (state.engineReady && state.view === "single") renderNow();
}

function addLicence(key) {
  if (!key.trim()) {
    licence.claims = { ok: false, message: "Paste your licence key into the box first." };
  } else if (licence.accept(key).ok) {
    $("licence-key").value = "";
    showToast("Pro is unlocked");
  }
  paintLicence();
}

function goToLicence() {
  $("licence").scrollIntoView({ block: "center" });
  $("licence-key").focus({ preventScroll: true });
}

// -------------------------------------------------------------------- wiring

const batch = createBatch({
  stock,
  symbology,
  licence,
  showEmpty,
  showProblem,
  showLabel,
  save,
  slug,
  toast: showToast,
  openSingle,
  goToLicence,
});

async function boot() {
  try {
    await init();
    state.engineReady = true;
    document.body.dataset.engine = "ready";
    recallBatch();
    licence.load();
    // The page a buyer lands on after paying links here with the key after the hash, which the
    // browser does not send to any server.
    const handed = /^#key=(BMK1\.[\w.-]+)$/.exec(location.hash);
    if (handed) {
      history.replaceState(null, "", "#spreadsheet");
      addLicence(handed[1]);
    }
    paintLicence();
    updateGtinHint();
    syncGs1FromFields();
    setView(viewFromAddress());
    document.body.dataset.ready = "true";
  } catch (error) {
    document.body.dataset.engine = "error";
    document.body.dataset.ready = "error";
    showProblem("The label maker did not load", ["Reload the page. If it still does not load, try a current version of Chrome, Edge, Firefox or Safari."]);
    console.error(error);
  }
}

for (const input of [els.product, els.gtin, els.lot, els.expiry, els.copies, els.dateKind]) {
  input.addEventListener("input", onDataInput);
}

for (const input of [els.width, els.height]) {
  input.addEventListener("input", () => {
    els.preset.value = "custom";
    const { width, height } = stock();
    if (width !== height) setOrientation(width > height ? "Landscape" : "Portrait");
    onStockChange();
  });
}

els.dpi.addEventListener("change", onStockChange);

els.preset.addEventListener("change", () => {
  const preset = els.preset.value;
  if (preset === "custom") {
    els.width.focus();
    return;
  }
  const [width, height] = PRESETS[preset];
  setStock({ preset, width, height });
  onStockChange();
});

for (const button of document.querySelectorAll("[data-orientation]")) {
  button.addEventListener("click", () => {
    const { width, height } = stock();
    const landscape = button.dataset.orientation === "Landscape";
    setOrientation(button.dataset.orientation);
    if (width !== height && width > height !== landscape) setStock({ preset: "custom", width: height, height: width });
    onStockChange();
  });
}

els.gs1Input.addEventListener("input", () => {
  state.manualGs1 = true;
  els.gs1Mode.textContent = "typed in";
  refreshGs1();
  scheduleRender();
});

$("gs1-sync").addEventListener("click", () => {
  syncGs1FromFields();
  scheduleRender();
});

for (const radio of document.querySelectorAll('input[name="symbology"]')) {
  radio.addEventListener("change", () => {
    updateSymbologyWarning();
    updateGtinHint();
    paintFormats();
    rememberBatch();
    scheduleRender();
  });
}

for (const kind of ["png", "svg", "zpl"]) {
  $(`download-${kind}`).addEventListener("click", () => download(kind));
}

function loadExample({ stock: size, format, product, gtin, lot, expiry }) {
  setStock(size);
  selectSymbology(format);
  els.product.value = product;
  els.gtin.value = gtin;
  els.lot.value = lot;
  els.expiry.value = expiry;
  els.copies.value = "1";
  paintFormats();
  updateGtinHint();
  syncGs1FromFields();
  paintPaper();
  scheduleRender();
}

$("load-example").addEventListener("click", () =>
  loadExample({
    stock: { preset: "70x45", width: 70, height: 45 },
    format: "gs1-128",
    product: "Cold Brew Concentrate",
    gtin: "09501101530003",
    lot: "240617",
    expiry: "2027-03-31",
  }),
);

$("load-case").addEventListener("click", () =>
  loadExample({
    stock: { preset: "100x150", width: 100, height: 150 },
    format: "gs1-128",
    product: "Oat Milk Barista Case 12x1L",
    gtin: "09501101530010",
    lot: "CASE-408",
    expiry: "2027-09-30",
  }),
);

$("load-matrix").addEventListener("click", () =>
  loadExample({
    stock: { preset: "50x30", width: 50, height: 30 },
    format: "data-matrix",
    product: "Sea Salt Caramels 90g",
    gtin: "09501101530027",
    lot: "B2612",
    expiry: "2027-06-15",
  }),
);

$("licence-add").addEventListener("click", () => addLicence($("licence-key").value));
$("licence-remove").addEventListener("click", () => {
  licence.remove();
  paintLicence();
  showToast("The key is removed from this browser");
});
$("jump").querySelector("a").addEventListener("click", (event) => {
  event.preventDefault();
  $("proof-title").scrollIntoView();
});
for (const link of document.querySelectorAll("[data-licence], #nav-licence")) {
  link.addEventListener("click", (event) => {
    event.preventDefault();
    goToLicence();
  });
}

// Switch on the click itself; the address changes a moment later and then matches.
document.addEventListener("click", (event) => {
  const view = { "#label": "single", "#spreadsheet": "batch" }[event.target.closest("a")?.getAttribute("href")];
  if (view && state.engineReady && view !== state.view) setView(view);
});
window.addEventListener("hashchange", () => {
  if (viewFromAddress() !== state.view) setView(viewFromAddress());
});

// The blank label keeps the shape of the chosen size while the page loads.
paintPaper();
boot();
