import init, {
  emit_zpl,
  gs1_check,
  layout_json,
  render_png,
  render_svg,
  symbol_info,
} from "./pkg/batchmark_designer_wasm.js";

/*
 * The page owns the data; the wasm module is a stateless label compiler. Every render builds a
 * fresh LabelDoc from the form, asks labeldoc for the raster + layout, and swaps the proof image.
 */

const $ = (id) => document.getElementById(id);

const BLACK = { r: 0, g: 0, b: 0, a: 255 };
const WHITE = { r: 255, g: 255, b: 255, a: 255 };
const MONTHS = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];

const state = {
  engineReady: false,
  orientation: "Landscape",
  manualGs1: false,
  gs1Text: "",
  gs1: null,
  rows: [],
  activeRow: null,
  latest: null,
  renderSeq: 0,
  renderTimer: 0,
  toastTimer: 0,
  objectUrl: "",
};

const els = {
  product: $("product-name"),
  gtin: $("gtin"),
  lot: $("lot"),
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
  note: $("preview-note"),
  diagnostics: $("diagnostics"),
  diagTitle: $("diag-title"),
  diagList: $("diag-list"),
  toast: $("toast"),
};

// ------------------------------------------------------------------ helpers

function clamp(value, low, high, fallback) {
  const number = Number(value);
  if (!Number.isFinite(number)) return fallback;
  return Math.min(high, Math.max(low, number));
}

function int(value, low, high, fallback) {
  return Math.round(clamp(value, low, high, fallback));
}

function mm(value) {
  return Math.round(Number(value) * 1000);
}

function clean(value, fallback = "") {
  const text = String(value ?? "").trim();
  return text === "" ? fallback : text;
}

function displayExpiry(value) {
  if (!value) return "-";
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!match) return value;
  const month = MONTHS[Number(match[2]) - 1] || match[2];
  return `${match[3]} ${month} ${match[1]}`;
}

function gs1Expiry(value) {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  return match ? `${match[1].slice(2)}${match[2]}${match[3]}` : "";
}

function currentSize() {
  const width = clamp(els.width.value, 20, 300, 70);
  const height = clamp(els.height.value, 15, 300, 45);
  return { wMm: width, hMm: height, stockW: width, stockH: height };
}

function currentSymbology() {
  return document.querySelector('input[name="symbology"]:checked')?.value || "gs1-128";
}

function selectedDpi() {
  return int(els.dpi.value, 72, 600, 300);
}

function hasContent() {
  return Boolean(
    clean(els.product.value) ||
      clean(els.gtin.value) ||
      clean(els.lot.value) ||
      clean(els.expiry.value),
  );
}

function composeGs1() {
  const parts = [];
  const gtin = clean(els.gtin.value).replace(/\s+/g, "");
  const lot = clean(els.lot.value);
  const expiry = gs1Expiry(clean(els.expiry.value));
  if (gtin) parts.push(`(01)${gtin}`);
  if (lot) parts.push(`(10)${lot}`);
  if (expiry) parts.push(`(17)${expiry}`);
  return parts.join("");
}

function gs1Canonical() {
  return state.gs1?.canonical || "";
}

function barcodePayload(symbology) {
  const gtin = clean(els.gtin.value).replace(/\s+/g, "");
  if (symbology === "code128") return gtin;
  if (symbology === "gs1-128") return gs1Canonical();
  return gs1Canonical() || gtin;
}

// ------------------------------------------------------------- label document

function styleFor(sizeMm, options = {}) {
  return {
    font: { Builtin: "A" },
    size: mm(sizeMm),
    bold: Boolean(options.bold),
    italic: false,
    underline: false,
    color: options.color || BLACK,
    letter_spacing: 0,
    line_height_milli: 1200,
  };
}

function textKind(text, sizeMm, options = {}) {
  return {
    Text: {
      text: String(text ?? ""),
      style: styleFor(sizeMm, options),
      align: options.align || "Left",
      vertical_align: options.verticalAlign || "Top",
      wrap: "None",
      overflow: "Shrink",
      max_lines: 1,
      frame: options.frameWidthMm
        ? {
            width: mm(options.frameWidthMm),
            height: mm(options.frameHeightMm || sizeMm * 1.5),
          }
        : null,
    },
  };
}

/*
 * labeldoc's current bitmap text node lays out at its natural width and ignores `frame`;
 * measure it exactly (5x7 glyphs, 6-dot advance, scale = floor(size_px / 7)) so the designer
 * can shrink and truncate to the stock instead of letting type run off the plate.
 */
function measureText(text, sizeMm, dpi) {
  const microns = mm(sizeMm);
  const sizePx = Math.max(7, Math.floor((microns * dpi) / 25400));
  const scale = Math.max(1, Math.floor(sizePx / 7));
  const characters = Array.from(String(text)).length;
  const widthPx = characters ? (characters * 6 - 1) * scale : 0;
  return {
    scale,
    sizePx,
    widthPx,
    widthMm: (widthPx * 25.4) / dpi,
    heightMm: (7 * scale * 25.4) / dpi,
  };
}

function fitText(text, sizeMm, maxWidthMm, dpi, minSize) {
  let size = sizeMm;
  while (size > minSize && measureText(text, size, dpi).widthMm > maxWidthMm) {
    size = Math.max(minSize, Math.round((size - 0.05) * 100) / 100);
  }
  let output = String(text);
  if (measureText(output, size, dpi).widthMm > maxWidthMm) {
    const suffix = "...";
    while (output.length > 0 && measureText(output + suffix, size, dpi).widthMm > maxWidthMm) {
      output = output.slice(0, -1);
    }
    output = `${output.replace(/\s+$/, "")}${suffix}`;
  }
  const metrics = measureText(output, size, dpi);
  return { text: output, sizeMm: size, widthMm: metrics.widthMm };
}

function fitLines(lines, sizeMm, maxWidthMm, dpi, minSize) {
  let size = sizeMm;
  while (
    size > minSize &&
    lines.some((line) => measureText(line, size, dpi).widthMm > maxWidthMm)
  ) {
    size = Math.max(minSize, Math.round((size - 0.05) * 100) / 100);
  }
  return {
    sizeMm: size,
    lines: lines.map((line) => fitText(line, size, maxWidthMm, dpi, size).text),
  };
}

function rectKind(widthMm, heightMm, fill) {
  return {
    Shape: {
      shape: { Rect: { size: { width: mm(widthMm), height: mm(heightMm) }, corner_radius: 0 } },
      stroke: null,
      fill,
    },
  };
}

function buildDocument() {
  const { wMm, hMm } = currentSize();
  const dpi = selectedDpi();
  const gtin = clean(els.gtin.value);
  const lot = clean(els.lot.value);
  const expiry = clean(els.expiry.value);
  const product = clean(els.product.value, "PRODUCT NAME");
  const symbology = currentSymbology();
  const payload = barcodePayload(symbology);
  const gs1Encoded =
    symbology === "gs1-128" ||
    ((symbology === "qr" || symbology === "data-matrix") && Boolean(gs1Canonical()));
  const notes = [];
  const errors = [];

  const nodes = [];
  const add = (kind, xMm = 0, yMm = 0) => {
    const id = nodes.length;
    nodes.push({
      id,
      name: null,
      kind,
      transform: { translate: { x: mm(xMm), y: mm(yMm) }, rotate: "None" },
      visible: true,
      locked: false,
    });
    return id;
  };

  const rootId = add({ Group: { children: [] } });
  const children = [];

  const margin = Math.min(4, Math.max(2.5, wMm * 0.06));
  const compact = hMm < 38;
  const tall = hMm > 55;
  const bandHeight = tall ? clamp(hMm * 0.13, 9, 14) : clamp(hMm * 0.19, 6.2, 9);
  const bandText = tall ? clamp(bandHeight * 0.55, 4.5, 7.5) : clamp(bandHeight * 0.5, 2.8, 4.8);
  const contentWidth = Math.max(1, wMm - margin * 2);

  // Black masthead band with reversed product name.
  const fittedProduct = fitText(product, bandText, contentWidth, dpi, 2.1);
  children.push(add(rectKind(wMm, bandHeight, BLACK), 0, 0));
  children.push(
    add(
      textKind(fittedProduct.text, fittedProduct.sizeMm, { color: WHITE }),
      margin,
      Math.max(0.8, (bandHeight - fittedProduct.sizeMm * 0.98) / 2),
    ),
  );

  // Hairline rule under the band.
  children.push(add(rectKind(contentWidth, 0.28, BLACK), margin, bandHeight + 1.55));

  const detailSize = compact ? 2.45 : tall ? clamp(hMm * 0.06, 3, 4.5) : 2.7;
  const detailStep = compact ? 3.15 : tall ? detailSize + 1.3 : 3.55;
  const detailsTop = bandHeight + (compact ? 2.9 : tall ? detailSize * 1.4 : 3.45);
  const lines = compact
    ? [`GTIN  ${gtin || "-"}`, `LOT ${lot || "-"} / EXP ${displayExpiry(expiry)}`]
    : [
        `GTIN  ${gtin || "-"}`,
        `LOT   ${lot || "-"}`,
        `EXP   ${displayExpiry(expiry)}`,
      ];

  let symbol = null;
  if (payload) {
    try {
      const info = JSON.parse(symbol_info(symbology, payload, gs1Encoded));
      if (info.ok) {
        symbol = info;
      } else {
        errors.push(`The ${symbology.toUpperCase()} symbol could not be encoded: ${info.error}`);
      }
    } catch (error) {
      errors.push(`Symbol check failed: ${error}`);
    }
  } else {
    notes.push("Enter a GTIN or GS1 element string to generate a barcode.");
  }

  const twoDimensional = symbology === "qr" || symbology === "data-matrix";
  let textWidthMm = contentWidth;
  let barcodeBlock = null;

  if (symbol && twoDimensional) {
    // Matrix standards: QR needs a 4-module quiet zone, Data Matrix one module.
    const quiet = symbology === "qr" ? 4 : 1;
    const modules = symbol.modules_x + quiet * 2;
    const sideBySide = wMm >= 58 && hMm >= 38;
    let targetMm;
    let symbolY;
    if (sideBySide) {
      const maxByHeight = hMm - detailsTop - Math.max(3, margin * 0.7);
      targetMm = Math.max(
        9,
        Math.min(tall ? clamp(hMm * 0.25, 22, 38) : 22, maxByHeight, wMm * 0.4),
      );
      symbolY = null; // centred in the remaining column after sizing
    } else {
      targetMm = Math.max(
        8,
        Math.min(
          tall ? clamp(hMm * 0.32, 22, 34) : 22,
          wMm - margin * 2,
          hMm - detailsTop - lines.length * detailStep - 2.4,
        ),
      );
      symbolY = detailsTop + lines.length * detailStep + 1;
    }
    let modulePx = Math.floor((targetMm * dpi) / 25.4 / modules);
    modulePx = Math.max(2, Math.min(modulePx, 22));
    const moduleMicrons = Math.max(1, Math.ceil((modulePx * 25400) / dpi));
    const actualModulePx = Math.max(1, Math.floor((moduleMicrons * dpi) / 25400));
    const symbolMm = (modules * actualModulePx * 25.4) / dpi;
    let xMm;
    let yMm;
    if (sideBySide) {
      xMm = wMm - margin - symbolMm;
      const room = Math.max(0, hMm - margin - symbolMm - detailsTop);
      yMm = tall ? detailsTop : detailsTop + room / 2;
      textWidthMm = Math.max(10, xMm - margin - 1.4);
    } else {
      xMm = (wMm - symbolMm) / 2;
      yMm = Math.min(symbolY, hMm - margin - symbolMm);
    }
    barcodeBlock = {
      kind: {
        Barcode: {
          symbology: symbology === "qr" ? "Qr" : "DataMatrix",
          data: payload,
          gs1: gs1Encoded,
          ecc: null,
          module_size: moduleMicrons,
          height: mm(symbolMm),
          rotation: "None",
          human_readable: {
            show: false,
            font: { Builtin: "A" },
            size: mm(2),
            position: "Below",
            include_check_digit: true,
          },
          quiet_zone_modules: quiet,
        },
      },
      x: xMm,
      y: yMm,
    };
  }

  const fittedDetails = fitLines(lines, detailSize, textWidthMm, dpi, compact ? 1.5 : 1.7);
  for (let index = 0; index < fittedDetails.lines.length; index += 1) {
    children.push(
      add(
        textKind(fittedDetails.lines[index], fittedDetails.sizeMm),
        margin,
        detailsTop + index * detailStep,
      ),
    );
  }

  const barcodeTopBase = detailsTop + lines.length * detailStep + (compact ? 0.6 : 1.1);
  if (symbol && !twoDimensional) {
    const quiet = symbol.quiet_zone ?? 10;
    const totalModules = symbol.modules_x + quiet * 2;
    const availablePx = Math.max(1, ((wMm - margin * 2) * dpi) / 25.4);
    let modulePx = Math.floor(availablePx / totalModules);
    modulePx = Math.max(1, Math.min(modulePx, 14));
    const moduleMicrons = Math.max(1, Math.ceil((modulePx * 25400) / dpi));
    const actualModulePx = Math.max(1, Math.floor((moduleMicrons * dpi) / 25400));
    const barcodeWidthMm = (totalModules * actualModulePx * 25.4) / dpi;
    if (barcodeWidthMm > wMm - margin * 2 + 0.1) {
      notes.push("The barcode is wider than the label stock at this resolution. Use a wider label or shorter data.");
    }
    const hriSize = compact ? 1.9 : 2.15;
    const quietTopMm = (quiet * actualModulePx * 25.4) / dpi;
    const bottom = hMm - Math.max(2.6, margin * 0.65);
    const barHeight = clamp(
      bottom - barcodeTopBase - quietTopMm - hriSize - 1.3,
      4,
      tall ? clamp(hMm * 0.22, 20, 40) : 12,
    );
    const slack = Math.max(
      0,
      bottom - barcodeTopBase - (quietTopMm + barHeight + hriSize + 1.3),
    );
    const barcodeTop = barcodeTopBase + (tall ? slack / 2 : 0);
    const xMm = Math.max(margin, margin + (wMm - margin * 2 - barcodeWidthMm) / 2);
    const hriY = barcodeTop + quietTopMm + barHeight + 0.85;
    const hriText =
      symbology === "gs1-128" ? state.gs1Text || payload : gtin || payload;
    const fittedHri = fitText(hriText, hriSize, barcodeWidthMm, dpi, 1.15);
    if (hriY + fittedHri.sizeMm > hMm - 0.4) {
      notes.push("The label height is too short for the barcode and human-readable text. Increase the height.");
    }

    barcodeBlock = {
      kind: {
        Barcode: {
          symbology: symbology === "gs1-128" ? "Gs1_128" : "Code128",
          data: payload,
          gs1: symbology === "gs1-128",
          ecc: null,
          module_size: moduleMicrons,
          height: mm(barHeight),
          rotation: "None",
          human_readable: {
            show: false,
            font: { Builtin: "A" },
            size: mm(hriSize),
            position: "Below",
            include_check_digit: true,
          },
          quiet_zone_modules: quiet,
        },
      },
      x: xMm,
      y: barcodeTop,
    };

    children.push(add(barcodeBlock.kind, barcodeBlock.x, barcodeBlock.y));
    children.push(
      add(
        textKind(fittedHri.text, fittedHri.sizeMm),
        xMm + Math.max(0, (barcodeWidthMm - fittedHri.widthMm) / 2),
        hriY,
      ),
    );
  } else if (barcodeBlock) {
    children.push(add(barcodeBlock.kind, barcodeBlock.x, barcodeBlock.y));
  }

  nodes[rootId].kind.Group.children = children;

  const documentJson = {
    schema: 3,
    id: "designer-preview",
    name: product,
    label: {
      size: { width: mm(wMm), height: mm(hMm) },
      gap: mm(3),
      margin: { top: 0, right: 0, bottom: 0, left: 0 },
      dpi,
      orientation: state.orientation,
      copies: int(els.copies.value, 1, 64, 1),
    },
    root: rootId,
    nodes,
    variables: [],
    metadata: { designer: "label-designer" },
  };

  return { doc: documentJson, notes, errors, wMm, hMm, dpi };
}

// ------------------------------------------------------------------ renderer

function setDiagnostics(kind, title, notes = []) {
  els.diagnostics.dataset.state = kind;
  els.diagTitle.textContent = title;
  els.diagList.replaceChildren();
  if (notes.length) {
    els.diagList.hidden = false;
    for (const note of notes) {
      const item = document.createElement("li");
      item.textContent = note;
      els.diagList.append(item);
    }
  } else {
    els.diagList.hidden = true;
  }
}

function setDownloads(enabled) {
  for (const id of ["download-png", "download-svg", "download-zpl"]) {
    $(id).disabled = !enabled;
  }
}

function setPaperRatio(wMm, hMm) {
  els.paper.style.setProperty("--paper-ratio", `${wMm} / ${hMm}`);
}

function showEmpty() {
  state.latest = null;
  state.renderSeq += 1;
  document.body.dataset.render = "empty";
  els.preview.hidden = true;
  els.preview.removeAttribute("src");
  els.empty.hidden = false;
  els.errorState.hidden = true;
  setPaperRatio(currentSize().wMm, currentSize().hMm);
  const { wMm, hMm } = currentSize();
  els.meta.textContent = `${formatNumber(wMm)} × ${formatNumber(hMm)} mm · blank stock`;
  els.note.textContent = `PNG proof · ${selectedDpi()} dpi`;
  if (state.objectUrl) {
    URL.revokeObjectURL(state.objectUrl);
    state.objectUrl = "";
  }
  setDiagnostics("idle", state.engineReady ? "Ready · blank stock" : "Starting the label renderer");
  setDownloads(false);
}

function showRenderError(error) {
  state.latest = null;
  state.renderSeq += 1;
  document.body.dataset.render = "error";
  if (state.objectUrl) {
    URL.revokeObjectURL(state.objectUrl);
    state.objectUrl = "";
  }
  els.preview.hidden = true;
  els.preview.removeAttribute("src");
  els.empty.hidden = true;
  els.errorState.hidden = false;
  setPaperRatio(currentSize().wMm, currentSize().hMm);
  els.errorCopy.textContent = String(error?.message || error || "Unknown rendering error.");
  els.meta.textContent = "no proof";
  setDiagnostics("error", "Render failed", [String(error?.message || error || "Unknown error")]);
  setDownloads(false);
}

function formatNumber(value) {
  return Number.isInteger(value) ? String(value) : value.toFixed(1);
}

function diagnosticsFor(layout, notes) {
  const problems = [];
  const warnings = [];
  for (const diagnostic of layout.diagnostics || []) {
    const message = `${diagnostic.code}: ${diagnostic.message}`;
    if (diagnostic.severity === "Error") problems.push(message);
    else warnings.push(message);
  }
  const allWarnings = warnings.concat(notes);
  if (problems.length) {
    return { kind: "error", title: `${problems.length} layout error${problems.length === 1 ? "" : "s"}`, notes: problems.concat(allWarnings) };
  }
  if (allWarnings.length) {
    return { kind: "warning", title: `Rendered with ${allWarnings.length} note${allWarnings.length === 1 ? "" : "s"}`, notes: allWarnings };
  }
  const items = layout.pages?.[0]?.items?.length ?? 0;
  return { kind: "ok", title: `Ready · ${items} placed item${items === 1 ? "" : "s"}`, notes: [] };
}

function scheduleRender() {
  window.clearTimeout(state.renderTimer);
  state.renderTimer = window.setTimeout(renderNow, 35);
}

async function renderNow() {
  if (!state.engineReady) return;
  const sequence = ++state.renderSeq;

  if (!hasContent()) {
    showEmpty();
    return;
  }

  document.body.dataset.render = "pending";
  try {
    const built = buildDocument();
    if (built.errors.length) {
      showRenderError(new Error(built.errors.join(" · ")));
      return;
    }
    const docJson = JSON.stringify(built.doc);
    const png = render_png(docJson, built.dpi);
    const layout = JSON.parse(layout_json(docJson, built.dpi));

    if (sequence !== state.renderSeq) return;

    const blob = new Blob([png], { type: "image/png" });
    const url = URL.createObjectURL(blob);

    await new Promise((resolve, reject) => {
      els.preview.onload = () => resolve();
      els.preview.onerror = () => reject(new Error("The PNG proof could not be decoded by this browser."));
      els.preview.src = url;
    });

    if (sequence !== state.renderSeq) {
      URL.revokeObjectURL(url);
      return;
    }

    if (state.objectUrl) URL.revokeObjectURL(state.objectUrl);
    state.objectUrl = url;
    state.latest = { png, docJson, dpi: built.dpi, width: layout.pages[0].width, height: layout.pages[0].height };

    els.preview.hidden = false;
    els.empty.hidden = true;
    els.errorState.hidden = true;
    els.preview.alt = `Label proof for ${clean(els.product.value, "this stock")}${
      clean(els.gtin.value) ? `, GTIN ${clean(els.gtin.value)}` : ""
    }`;
    els.meta.textContent = `${formatNumber(built.wMm)} × ${formatNumber(built.hMm)} mm · ${built.dpi} dpi · ${formatNumber(layout.pages[0].width)} × ${formatNumber(layout.pages[0].height)} px`;
    els.note.textContent = `PNG proof · ${built.dpi} dpi · ${state.orientation.toLowerCase()}`;

    const summary = diagnosticsFor(layout, built.notes);
    setDiagnostics(summary.kind, summary.title, summary.notes);
    setDownloads(true);
    document.body.dataset.render = "done";
  } catch (error) {
    if (sequence === state.renderSeq) showRenderError(error);
  }
}

// ------------------------------------------------------------------ GS1 panel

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

function renderGs1Panel(result, text) {
  els.gs1Panel.replaceChildren();
  if (!text) {
    gs1Placeholder("Enter a GTIN, lot number, or expiry date to build an element string, or type one directly above.");
    setGs1Status("empty", "No data");
    return;
  }

  const elements = result.elements || [];
  const issues = result.issues || [];
  const errors = issues.filter((issue) => issue.severity === "Error");

  if (elements.length) {
    const list = document.createElement("ul");
    list.className = "gs1-elements";
    for (const element of elements) {
      const item = document.createElement("li");
      item.className = "gs1-element";
      const ai = document.createElement("span");
      ai.className = "ai";
      ai.textContent = `AI ${element.ai}`;
      const value = document.createElement("span");
      value.className = "value";
      value.textContent = element.value;
      item.append(ai, value);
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
      const code = document.createElement("code");
      code.textContent = issue.code || "gs1.issue";
      const message = document.createElement("span");
      message.textContent = `${issue.message}${issue.ai ? ` · AI (${issue.ai})` : ""}`;
      item.append(code, message);
      list.append(item);
    }
    els.gs1Panel.append(list);
  }

  if (result.ok && result.canonical) {
    const canonical = document.createElement("p");
    canonical.className = "gs1-canonical";
    canonical.append("Canonical  ");
    const code = document.createElement("code");
    code.textContent = result.canonical.replace(/\u001d/g, "␝");
    canonical.append(code);
    els.gs1Panel.append(canonical);
  } else if (!elements.length && !issues.length) {
    gs1Placeholder("No GS1 elements were found in this string.");
  }

  els.gs1Panel.dataset.state = result.ok ? "valid" : "invalid";
  if (result.ok) {
    setGs1Status("valid", `Valid · ${elements.length} AI`);
  } else {
    setGs1Status("invalid", `${errors.length || issues.length} error${(errors.length || issues.length) === 1 ? "" : "s"}`);
  }
}

function updateSymbologyWarning() {
  const gtin = clean(els.gtin.value).replace(/\s+/g, "");
  const hasGs1Data = Boolean(gtin || clean(els.gs1Input.value));
  els.symWarning.hidden = !(currentSymbology() === "code128" && hasGs1Data);
}

function refreshGs1() {
  updateSymbologyWarning();
  if (!state.engineReady) return;
  const text = clean(els.gs1Input.value);
  state.gs1Text = text;
  if (!text) {
    state.gs1 = null;
    gs1Placeholder("Enter a GTIN, lot number, or expiry date to build an element string, or type one directly above.");
    setGs1Status("empty", "No data");
    return;
  }
  try {
    const result = JSON.parse(gs1_check(text));
    state.gs1 = result;
    renderGs1Panel(result, text);
  } catch (error) {
    state.gs1 = {
      ok: false,
      elements: [],
      issues: [{ severity: "Error", code: "ui.gs1", message: String(error), ai: null }],
      canonical: "",
    };
    renderGs1Panel(state.gs1, text);
  }
}

function syncGs1FromFields() {
  const text = composeGs1();
  els.gs1Input.value = text;
  state.manualGs1 = false;
  els.gs1Mode.textContent = "from fields";
  refreshGs1();
}

function updateGtinHint() {
  if (!state.engineReady) return;
  const gtin = clean(els.gtin.value).replace(/\s+/g, "");
  els.gtinHint.classList.remove("is-ok", "is-error");
  if (!gtin) {
    els.gtin.setAttribute("aria-invalid", "false");
    els.gtinHint.textContent = "Enter 14 digits to verify the GS1 check digit.";
    return;
  }
  try {
    const result = JSON.parse(gs1_check(`(01)${gtin}`));
    if (result.ok) {
      els.gtin.setAttribute("aria-invalid", "false");
      els.gtinHint.textContent = "GTIN-14 check digit is valid.";
      els.gtinHint.classList.add("is-ok");
      return;
    }
    const first = result.issues?.[0];
    els.gtin.setAttribute("aria-invalid", "true");
    els.gtinHint.textContent = first ? first.message : "This GTIN is invalid.";
    els.gtinHint.classList.add("is-error");
  } catch (error) {
    els.gtin.setAttribute("aria-invalid", "true");
    els.gtinHint.textContent = String(error);
    els.gtinHint.classList.add("is-error");
  }
}

function onDataInput() {
  updateGtinHint();
  if (!state.manualGs1) {
    syncGs1FromFields();
  } else {
    refreshGs1();
  }
  scheduleRender();
}

// ------------------------------------------------------------------ downloads

function slug(value) {
  const text = String(value || "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
  return text.slice(0, 32) || "label";
}

function triggerDownload(bytes, mime, extension) {
  const blob = new Blob([bytes], { type: mime });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `batchmark-${slug(clean(els.gtin.value))}.${extension}`;
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1200);
  showToast(`${extension.toUpperCase()} · ${Math.max(1, Math.round(blob.size / 1024))} KB downloaded`);
}

function download(kind) {
  if (!state.latest) return;
  try {
    if (kind === "png") {
      triggerDownload(state.latest.png, "image/png", "png");
    } else if (kind === "svg") {
      const svg = render_svg(state.latest.docJson, state.latest.dpi);
      triggerDownload(svg, "image/svg+xml", "svg");
    } else {
      const zpl = emit_zpl(state.latest.docJson);
      triggerDownload(zpl, "text/plain", "zpl");
    }
  } catch (error) {
    showToast(`Export failed: ${error?.message || error}`);
  }
}

function showToast(message) {
  els.toast.textContent = message;
  els.toast.classList.add("is-visible");
  window.clearTimeout(state.toastTimer);
  state.toastTimer = window.setTimeout(() => els.toast.classList.remove("is-visible"), 2600);
}

// ----------------------------------------------------------------------- CSV

function parseCsv(text) {
  const rows = [];
  let row = [];
  let cell = "";
  let quoted = false;
  for (let index = 0; index < text.length; index += 1) {
    const character = text[index];
    if (quoted) {
      if (character === '"') {
        if (text[index + 1] === '"') {
          cell += '"';
          index += 1;
        } else {
          quoted = false;
        }
      } else {
        cell += character;
      }
    } else if (character === '"') {
      quoted = true;
    } else if (character === ",") {
      row.push(cell);
      cell = "";
    } else if (character === "\n") {
      row.push(cell);
      rows.push(row);
      row = [];
      cell = "";
    } else if (character !== "\r") {
      cell += character;
    }
  }
  if (cell !== "" || row.length) {
    row.push(cell);
    rows.push(row);
  }
  return rows.filter((entry) => entry.some((value) => value.trim() !== ""));
}

const HEADER_ALIASES = {
  product: ["product", "name", "productname", "description", "item"],
  gtin: ["gtin", "gtin14", "ean", "ean13", "barcode", "upc"],
  lot: ["lot", "lotcode", "batch", "batchcode"],
  expiry: ["expiry", "exp", "expires", "bestbefore", "bestbeforeend", "bbd", "date"],
};

function normalizeHeader(value) {
  return String(value || "").trim().toLowerCase().replace(/^\ufeff/, "").replace(/[\s_-]+/g, "");
}

function csvError(message) {
  const error = $("csv-error");
  error.hidden = false;
  error.textContent = message;
}

function clearCsvError() {
  const error = $("csv-error");
  error.hidden = true;
  error.textContent = "";
}

function loadCsv(file) {
  if (!file) return;
  clearCsvError();
  if (file.size > 2_000_000) {
    csvError("This file is larger than 2 MB. Choose a smaller CSV batch.");
    return;
  }
  file
    .text()
    .then((text) => importCsv(text, file.name))
    .catch((error) => csvError(`Could not read the file: ${error?.message || error}`));
}

function importCsv(text, fileName) {
  const parsed = parseCsv(text);
  if (!parsed.length) {
    csvError("The selected CSV file is empty.");
    return;
  }
  const headers = parsed[0].map(normalizeHeader);
  const column = {};
  for (const [field, aliases] of Object.entries(HEADER_ALIASES)) {
    column[field] = headers.findIndex((header) => aliases.includes(header));
  }
  if (column.gtin < 0) {
    csvError("No GTIN column was found. Include column headers such as product, gtin, lot, and expiry.");
    return;
  }

  const rows = [];
  let skipped = 0;
  for (const cells of parsed.slice(1)) {
    const value = (index) => (index >= 0 ? String(cells[index] ?? "").trim() : "");
    const gtin = value(column.gtin).replace(/\s+/g, "");
    if (!gtin) {
      skipped += 1;
      continue;
    }
    rows.push({
      product: value(column.product),
      gtin,
      lot: value(column.lot),
      expiry: value(column.expiry),
    });
  }

  if (!rows.length) {
    csvError("No valid rows were found. Each row requires a GTIN value.");
    return;
  }

  state.rows = rows;
  state.activeRow = null;
  $("csv-file").textContent = fileName;
  $("csv-count").textContent = `${rows.length} row${rows.length === 1 ? "" : "s"}${skipped ? ` · ${skipped} skipped` : ""}`;
  $("csv-meta").hidden = false;
  $("csv-wrap").hidden = false;
  renderCsvRows();
  showToast(`${rows.length} row${rows.length === 1 ? "" : "s"} imported`);
}

function renderCsvRows() {
  const body = $("csv-rows");
  body.replaceChildren();
  state.rows.forEach((row, index) => {
    const tr = document.createElement("tr");
    tr.dataset.csvRow = String(index);
    if (state.activeRow === index) tr.classList.add("is-active");
    const cells = [
      String(index + 1).padStart(2, "0"),
      row.product || "—",
      row.gtin,
      row.lot || "—",
      row.expiry || "—",
    ];
    for (const value of cells) {
      const td = document.createElement("td");
      td.textContent = value;
      tr.append(td);
    }
    const action = document.createElement("td");
    const button = document.createElement("button");
    button.type = "button";
    button.className = "row-btn";
    button.dataset.row = String(index);
    button.textContent = state.activeRow === index ? "Active" : "Preview";
    action.append(button);
    tr.append(action);
    body.append(tr);
  });
}

function applyRow(index) {
  const row = state.rows[index];
  if (!row) return;
  state.activeRow = index;
  els.product.value = row.product || "";
  els.gtin.value = row.gtin;
  els.lot.value = row.lot || "";
  els.expiry.value = /^\d{4}-\d{2}-\d{2}$/.test(row.expiry) ? row.expiry : "";
  syncGs1FromFields();
  updateGtinHint();
  renderCsvRows();
  scheduleRender();
}

function clearCsv() {
  state.rows = [];
  state.activeRow = null;
  $("csv-input").value = "";
  $("csv-meta").hidden = true;
  $("csv-wrap").hidden = true;
  $("csv-rows").replaceChildren();
  clearCsvError();
}

// --------------------------------------------------------------------- wiring

function paintOrientation() {
  for (const button of document.querySelectorAll("[data-orientation]")) {
    const active = button.dataset.orientation === state.orientation;
    button.classList.toggle("is-active", active);
    button.setAttribute("aria-pressed", String(active));
  }
}

function setOrientation(orientation) {
  state.orientation = orientation;
  const width = clamp(els.width.value, 20, 300, 70);
  const height = clamp(els.height.value, 15, 300, 45);
  const wantsLandscape = orientation === "Landscape";
  if (width !== height && width > height !== wantsLandscape) {
    els.width.value = String(height);
    els.height.value = String(width);
    els.preset.value = "custom";
  }
  paintOrientation();
  scheduleRender();
}

async function boot() {
  try {
    await init();
    state.engineReady = true;
    document.body.dataset.engine = "ready";
    updateGtinHint();
    syncGs1FromFields();
    showEmpty();
    document.body.dataset.ready = "true";
  } catch (error) {
    document.body.dataset.engine = "error";
    document.body.dataset.ready = "error";
    els.empty.hidden = true;
    els.errorState.hidden = false;
    els.errorCopy.textContent = String(error?.message || error);
    setDiagnostics("error", "The label engine failed to load", [String(error?.message || error)]);
    setDownloads(false);
  }
}

for (const input of [els.product, els.gtin, els.lot, els.expiry, els.copies]) {
  input.addEventListener("input", onDataInput);
}

for (const input of [els.width, els.height]) {
  input.addEventListener("input", () => {
    els.preset.value = "custom";
    const width = clamp(els.width.value, 20, 300, 70);
    const height = clamp(els.height.value, 15, 300, 45);
    if (width !== height) {
      state.orientation = width > height ? "Landscape" : "Portrait";
      paintOrientation();
    }
    const { wMm, hMm } = currentSize();
    setPaperRatio(wMm, hMm);
    if (!hasContent()) showEmpty();
    scheduleRender();
  });
}

els.dpi.addEventListener("change", scheduleRender);

els.preset.addEventListener("change", () => {
  const preset = els.preset.value;
  if (preset === "70x45") {
    els.width.value = "70";
    els.height.value = "45";
  } else if (preset === "50x30") {
    els.width.value = "50";
    els.height.value = "30";
  } else if (preset === "100x50") {
    els.width.value = "100";
    els.height.value = "50";
  } else if (preset === "4x6") {
    els.width.value = "101.6";
    els.height.value = "152.4";
  } else {
    els.width.focus();
    return;
  }
  const { wMm, hMm } = currentSize();
  if (wMm !== hMm) {
    state.orientation = wMm > hMm ? "Landscape" : "Portrait";
    paintOrientation();
  }
  setPaperRatio(wMm, hMm);
  if (!hasContent()) showEmpty();
  scheduleRender();
});

for (const button of document.querySelectorAll("[data-orientation]")) {
  button.addEventListener("click", () => setOrientation(button.dataset.orientation));
}

els.gs1Input.addEventListener("input", () => {
  state.manualGs1 = true;
  els.gs1Mode.textContent = "manual input";
  refreshGs1();
  scheduleRender();
});

$("gs1-sync").addEventListener("click", () => {
  syncGs1FromFields();
  updateGtinHint();
  scheduleRender();
});

for (const radio of document.querySelectorAll('input[name="symbology"]')) {
  radio.addEventListener("change", () => {
    updateSymbologyWarning();
    scheduleRender();
  });
}

$("download-png").addEventListener("click", () => download("png"));
$("download-svg").addEventListener("click", () => download("svg"));
$("download-zpl").addEventListener("click", () => download("zpl"));

function applyPresetLabel({ preset, width, height, symbology, product, gtin, lot, expiry }) {
  els.preset.value = preset;
  els.width.value = String(width);
  els.height.value = String(height);
  state.orientation = width >= height ? "Landscape" : "Portrait";
  paintOrientation();
  setPaperRatio(width, height);
  const radio = document.querySelector(`input[name="symbology"][value="${symbology}"]`);
  if (radio) radio.checked = true;
  els.product.value = product;
  els.gtin.value = gtin;
  els.lot.value = lot;
  els.expiry.value = expiry;
  els.copies.value = "1";
  updateSymbologyWarning();
  syncGs1FromFields();
  updateGtinHint();
  scheduleRender();
}

$("load-example").addEventListener("click", () => {
  applyPresetLabel({
    preset: "70x45",
    width: 70,
    height: 45,
    symbology: "gs1-128",
    product: "Cold Brew Concentrate",
    gtin: "09501101530003",
    lot: "LOT-2406-A",
    expiry: "2027-03-31",
  });
});

$("load-case").addEventListener("click", () => {
  applyPresetLabel({
    preset: "100x50",
    width: 100,
    height: 50,
    symbology: "gs1-128",
    product: "Oat Milk Barista Case 12x1L",
    gtin: "09501101530010",
    lot: "CASE-408",
    expiry: "2027-09-30",
  });
});

$("load-matrix").addEventListener("click", () => {
  applyPresetLabel({
    preset: "50x30",
    width: 50,
    height: 30,
    symbology: "data-matrix",
    product: "Sea Salt Caramels 90g",
    gtin: "09501101530027",
    lot: "B2612",
    expiry: "2027-06-15",
  });
});

$("load-sample-csv").addEventListener("click", () => {
  const sample = [
    "product,gtin,lot,expiry",
    "Cold Brew Concentrate,09501101530003,LOT-2406-A,2027-03-31",
    "Oat Milk Barista Case 12x1L,09501101530010,CASE-408,2027-09-30",
    "Sea Salt Caramels 90g,09501101530027,B2612,2027-06-15",
  ].join("\n");
  importCsv(sample, "sample-batch.csv");
  applyRow(0);
});

const dropzone = $("csv-drop");
const fileInput = $("csv-input");
fileInput.addEventListener("change", () => loadCsv(fileInput.files?.[0]));
for (const event of ["dragenter", "dragover"]) {
  dropzone.addEventListener(event, (event) => {
    event.preventDefault();
    dropzone.classList.add("is-drag");
  });
}
for (const event of ["dragleave", "drop"]) {
  dropzone.addEventListener(event, (event) => {
    event.preventDefault();
    dropzone.classList.remove("is-drag");
  });
}
dropzone.addEventListener("drop", (event) => {
  const file = event.dataTransfer?.files?.[0];
  if (file) loadCsv(file);
});

$("csv-rows").addEventListener("click", (event) => {
  const button = event.target.closest("button[data-row]");
  if (button) applyRow(Number(button.dataset.row));
});

$("csv-clear").addEventListener("click", clearCsv);

// Keep the empty proof in proportion while the stock changes before the first render.
setPaperRatio(currentSize().wMm, currentSize().hMm);
boot();
