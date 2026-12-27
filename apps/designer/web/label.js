/*
 * Turns the words on a label into a label document. Used for one label and for every row of a
 * spreadsheet, so both look the same. All positions are millimetres.
 */

import { symbol_info, text_width_mm } from "./pkg/batchmark_designer_wasm.js";

const BLACK = { r: 0, g: 0, b: 0, a: 255 };
const WHITE = { r: 255, g: 255, b: 255, a: 255 };
const MONTHS = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];

/** Bars this wide are what GS1 asks for on cases scanned in warehouses and depots. */
export const CASE_BAR_MM = 0.495;
/** One dot either way in the printer is a third of a two-dot bar, so thinner bars are a risk. */
const MIN_DOTS = 2;
/** Clear paper kept outside the quiet zones when a barcode is sized. */
const EDGE_MM = 1.5;

/**
 * The barcode formats. `takes` says what goes in the barcode:
 *   gs1     the product number with the lot and date
 *   gtin..  the product number alone, in that many digits
 *   text    whatever is in the cell
 * `bar` is the narrowest and widest bar in millimetres that the format is meant to be printed at.
 */
export const FORMATS = {
  "gs1-128": { name: "GS1-128", engine: "Gs1_128", takes: "gs1", bar: [0.25, 1.0] },
  code128: { name: "Code 128", engine: "Code128", takes: "text", bar: [0.19, 0.6], accepts: "plain letters, digits and punctuation" },
  qr: { name: "QR", engine: "Qr", takes: "gs1", matrix: true, quiet: 4 },
  "data-matrix": { name: "Data Matrix", engine: "DataMatrix", takes: "gs1", matrix: true, quiet: 1 },
  "itf-14": { name: "ITF-14", engine: "Itf14", takes: "gtin14", pro: true, bar: [0.25, 1.0] },
  "ean-13": { name: "EAN-13", engine: "Ean13", takes: "gtin13", pro: true, bar: [0.264, 0.51] },
  "ean-8": { name: "EAN-8", engine: "Ean8", takes: "gtin8", pro: true, bar: [0.264, 0.51] },
  "upc-a": { name: "UPC-A", engine: "UpcA", takes: "gtin12", pro: true, bar: [0.264, 0.51] },
  "upc-e": { name: "UPC-E", engine: "UpcE", takes: "upce", pro: true, bar: [0.264, 0.51] },
  code39: { name: "Code 39", engine: "Code39", takes: "text", pro: true, bar: [0.19, 0.6], accepts: "capital letters, digits, spaces and - . $ / + %" },
  code93: { name: "Code 93", engine: "Code93", takes: "text", pro: true, bar: [0.19, 0.6], accepts: "capital letters, digits, spaces and - . $ / + %" },
  itf: { name: "ITF", engine: "Itf", takes: "text", pro: true, bar: [0.19, 0.6], accepts: "an even number of digits" },
  codabar: { name: "Codabar", engine: "Codabar", takes: "text", pro: true, bar: [0.19, 0.6], accepts: "digits and - $ : / . +" },
};

const DIGITS = { gtin14: 14, gtin13: 13, gtin12: 12, gtin8: 8 };

export function mm(value) {
  return Math.round(Number(value) * 1000);
}

function clamp(value, low, high) {
  return Math.min(high, Math.max(low, value));
}

/** The digits of a barcode number as typed, without the spaces and hyphens people add. */
export function bareNumber(value) {
  return String(value ?? "").replace(/[\s-]+/g, "");
}

/** A barcode number of 8, 12, 13 or 14 digits as the 14 digits GS1 data carries, or "". */
export function gtin14(value) {
  const digits = bareNumber(value);
  return /^(\d{8}|\d{12,14})$/.test(digits) ? digits.padStart(14, "0") : "";
}

/**
 * What a format that holds a product number or plain text should encode for `code`:
 * `{ value }`, or `{ problem }` in words when the format cannot hold it.
 */
export function barcodeValue(symbology, code) {
  const format = FORMATS[symbology];
  const text = String(code ?? "").trim();
  if (text.includes("${")) return { problem: "A barcode here cannot hold a dollar sign followed by a curly bracket." };
  if (format.takes === "text") return { value: text };
  if (format.takes === "upce") {
    const digits = bareNumber(text);
    return /^\d{6,8}$/.test(digits)
      ? { value: digits }
      : { problem: "UPC-E holds a short number of 6, 7 or 8 digits. Use UPC-A for a 12-digit number." };
  }
  const full = gtin14(text);
  if (!full) return { value: bareNumber(text) };
  const digits = DIGITS[format.takes] ?? 14;
  const value = full.slice(14 - digits);
  if (/[1-9]/.test(full.slice(0, 14 - digits))) {
    return {
      problem: `${format.name} holds ${digits} digits and this number has more. Use ${
        digits === 13 ? "ITF-14 or GS1-128 for a case number" : "GS1-128, ITF-14 or EAN-13"
      }.`,
    };
  }
  return { value };
}

/** `{ y, m, d }` as it is printed. `d` is 0 when only the month is known. */
export function displayDate(date) {
  if (!date) return "";
  const month = MONTHS[date.m - 1] ?? "";
  return date.d ? `${String(date.d).padStart(2, "0")} ${month} ${date.y}` : `${month} ${date.y}`;
}

/** `{ y, m, d }` as the six digits a barcode carries. */
export function gs1Date(date) {
  const two = (value) => String(value).padStart(2, "0");
  return date ? `${two(date.y % 100)}${two(date.m)}${two(date.d)}` : "";
}

export function dateCaption(date, kind) {
  if (kind !== "15") return "USE BY";
  return date && !date.d ? "BEST BEFORE END" : "BEST BEFORE";
}

/** The GS1 fields of a label. Fixed-length fields come first, which keeps the barcode short. */
export function gs1Elements({ code, lot, date, dateKind }) {
  const elements = [];
  const number = bareNumber(code);
  if (number) elements.push(["01", gtin14(number) || number]);
  if (date) elements.push([dateKind === "15" ? "15" : "17", gs1Date(date)]);
  if (lot) elements.push(["10", lot]);
  return elements;
}

export function writeElements(elements) {
  return elements.map(([ai, value]) => `(${ai})${value}`).join("");
}

// --------------------------------------------------------------------- text

function widthOf(text, sizeMm, dpi) {
  return text ? text_width_mm(text, mm(sizeMm), dpi) : 0;
}

/** The largest size from `sizeMm` down to `minSize` at which every line fits, else `minSize`. */
function fitSize(lines, sizeMm, maxWidth, dpi, minSize) {
  let size = sizeMm;
  for (let round = 0; round < 4 && size > minSize; round += 1) {
    const widest = Math.max(...lines.map((line) => widthOf(line, size, dpi)));
    if (widest <= maxWidth) return size;
    size = Math.max(minSize, Math.floor(((size * maxWidth) / widest) * 50 - 0.5) / 50);
  }
  return size;
}

function shorten(text, sizeMm, maxWidth, dpi) {
  if (widthOf(text, sizeMm, dpi) <= maxWidth) return { text, cut: false };
  const letters = Array.from(text);
  while (letters.length && widthOf(`${letters.join("").trimEnd()}...`, sizeMm, dpi) > maxWidth) {
    letters.pop();
  }
  return { text: `${letters.join("").trimEnd()}...`, cut: true };
}

/** Break `text` into at most `count` lines that fit, or null when it needs more. */
function wrap(text, sizeMm, maxWidth, dpi, count) {
  const lines = [];
  let line = "";
  for (const word of text.split(/\s+/)) {
    const longer = line ? `${line} ${word}` : word;
    if (widthOf(longer, sizeMm, dpi) <= maxWidth) {
      line = longer;
      continue;
    }
    if (!line || lines.length + 1 === count) return null;
    lines.push(line);
    line = word;
    if (widthOf(word, sizeMm, dpi) > maxWidth) return null;
  }
  return [...lines, line];
}

// ----------------------------------------------------------------- barcodes

function measureSymbol(symbology, payload, gs1) {
  const info = JSON.parse(symbol_info(symbology, payload, gs1));
  if (!info.ok) return { error: info.error };
  const quiet = FORMATS[symbology].quiet ?? info.quiet_zone;
  return { payload, gs1, quiet, modules: info.modules_x + quiet * 2, human: info.human_readable };
}

/** Whole dots for one bar so that the barcode fits `widthMm` and stays in the format's range. */
function barDots(symbology, modules, widthMm, dpi) {
  const [, widest] = FORMATS[symbology].bar;
  const fits = Math.floor((widthMm * dpi) / 25.4 / modules);
  return Math.max(1, Math.min(fits, Math.floor((widest * dpi) / 25.4 + 0.01)));
}

/**
 * The barcodes for a label. A long GS1-128 on a big label is split in two or three so that its
 * bars reach the width GS1 asks for on cases; the parts are ordinary GS1-128 barcodes.
 */
function chooseSymbols(symbology, payload, gs1, elements, widthMm, dpi, tall) {
  const usable = widthMm - EDGE_MM * 2;
  const whole = { ...measureSymbol(symbology, payload, gs1), elements };
  if (whole.error) return { error: whole.error };
  whole.dots = barDots(symbology, whole.modules, usable, dpi);
  const wideEnough = (dots) => (dots * 25.4) / dpi >= CASE_BAR_MM;
  if (symbology !== "gs1-128" || !tall || !elements || elements.length < 2 || wideEnough(whole.dots)) {
    return { symbols: [whole] };
  }
  const [first, ...rest] = elements;
  const plans = [[elements.slice(0, 2), elements.slice(2)], [[first], rest], elements.map((e) => [e])];
  let best = { symbols: [whole], dots: whole.dots };
  for (const plan of plans) {
    const symbols = plan
      .filter((part) => part.length)
      .map((part) => {
        const raw = part.map(([ai, value]) => ai + value).join("\u001d");
        const symbol = { ...measureSymbol(symbology, raw, true), elements: part };
        return { ...symbol, dots: symbol.error ? 0 : barDots(symbology, symbol.modules, usable, dpi) };
      });
    const dots = Math.min(...symbols.map((symbol) => symbol.dots));
    if (dots > best.dots) best = { symbols, dots };
    if (wideEnough(dots)) break;
  }
  return best;
}

// ------------------------------------------------------------------- layout

/**
 * Lay out one label.
 *
 * `content`  { product, code, lot, date, dateKind }
 * `barcode`  { symbology, payload, gs1, text, elements } or null for a label without one yet
 * `stock`    { width, height, dpi }
 *
 * Returns `{ doc, notes, error, bar, cut }`: `bar` is the bar width in millimetres (or the size of
 * one square for QR and Data Matrix) and `cut` is true when the product name had to be shortened.
 */
export function buildLabel({ content, barcode, stock, copies = 1 }) {
  const { width: W, height: H, dpi } = stock;
  const dot = 25.4 / dpi;
  const nodes = [];
  const add = (kind, x = 0, y = 0) => {
    const id = nodes.length;
    nodes.push({
      id,
      name: null,
      kind,
      transform: { translate: { x: mm(x), y: mm(y) }, rotate: "None" },
      visible: true,
      locked: false,
    });
    return id;
  };
  const root = add({ Group: { children: [] } });
  const children = nodes[root].kind.Group.children;
  const text = (value, size, x, y, color = BLACK) => {
    if (value) children.push(add(textKind(value, size, color), x, y));
  };

  const notes = [];
  const tall = H > 55;
  const compact = H < 38;
  const margin = clamp(W * 0.06, 2.5, tall ? 5 : 4);
  const inner = Math.max(1, W - margin * 2);
  const format = barcode ? FORMATS[barcode.symbology] : null;
  const codeName = !format || format.takes !== "text" ? "GTIN" : "CODE";

  // The product name, reversed out of a solid band.
  let top = margin;
  let cut = false;
  if (content.product) {
    const bandSize = tall ? clamp(H * 0.13, 9, 20) : clamp(H * 0.19, 6.2, 9.5);
    const oneLine = bandSize * (tall ? 0.62 : 0.74);
    const smallest = tall ? oneLine * 0.62 : oneLine * 0.72;
    let size = fitSize([content.product], oneLine, inner, dpi, smallest);
    let lines = [content.product];
    if (widthOf(content.product, size, dpi) > inner) {
      size = tall ? oneLine * 0.66 : oneLine * 0.52;
      lines = wrap(content.product, size, inner, dpi, 2);
      if (!lines) {
        lines = wrap(content.product, size * 0.82, inner, dpi, 2);
        if (lines) size *= 0.82;
      }
      if (!lines) {
        const single = shorten(content.product, smallest, inner, dpi);
        size = smallest;
        lines = [single.text];
        cut = single.cut;
      }
    }
    children.push(add(rectKind(W, bandSize), 0, 0));
    const step = size * 1.08;
    const start = bandSize / 2 - (step * (lines.length - 1)) / 2 - size * 0.451;
    lines.forEach((line, index) => text(line, size, margin, start + index * step, WHITE));
    top = bandSize + (tall ? H * 0.028 : 1.9);
  }

  const facts = [];
  if (content.code) facts.push([codeName, String(content.code).trim()]);
  if (content.lot) facts.push(["LOT", content.lot]);
  if (content.date) facts.push([dateCaption(content.date, content.dateKind), displayDate(content.date)]);

  let choice = { symbols: [] };
  if (barcode) {
    choice = format.matrix
      ? { symbols: [measureSymbol(barcode.symbology, barcode.payload, barcode.gs1)] }
      : chooseSymbols(barcode.symbology, barcode.payload, barcode.gs1, barcode.elements, W, dpi, tall);
    const error = choice.error ?? choice.symbols.find((symbol) => symbol.error)?.error;
    if (error) return { error, notes };
  }

  let bar = null;
  const place = (symbol, dots, heightMm, x, y) => {
    bar = bar === null ? dots * dot : Math.min(bar, dots * dot);
    children.push(
      add(
        {
          Barcode: {
            symbology: format.engine,
            data: symbol.payload,
            gs1: symbol.gs1,
            ecc: null,
            module_size: Math.ceil((dots * 25400) / dpi),
            height: mm(heightMm),
            rotation: "None",
            human_readable: {
              show: false,
              font: { Builtin: "Zero" },
              size: mm(2),
              position: "Below",
              include_check_digit: true,
            },
            quiet_zone_modules: symbol.quiet,
          },
        },
        x,
        y,
      ),
    );
  };

  // A square code sits beside the words when the label is wide enough, and below them otherwise.
  const square = format?.matrix ? choice.symbols[0] : null;
  const beside = square && !tall && W >= 45;
  let factsWidth = inner;
  if (beside) {
    const room = Math.min(H - top - margin * 0.7, W * 0.42, 30);
    const dots = clamp(Math.floor(room / dot / square.modules), MIN_DOTS, 24);
    const size = square.modules * dots * dot;
    place(square, dots, size, W - margin - size, top + Math.max(0, (H - margin * 0.7 - top - size) / 2));
    factsWidth = Math.max(8, W - margin * 2 - size - 1.5);
  }

  if (tall) {
    const scale = clamp(H / 150, 0.5, 1.25);
    const caption = 3.6 * scale;
    const value = 8 * scale;
    const block = caption * 1.05 + value * 1.08;
    const cell = ([name, words], x, width) => {
      text(name, caption, x, top);
      const size = fitSize([words], value, width, dpi, value * 0.4);
      text(words, size, x, top + caption * 1.02 + (value - size) * 0.45);
    };
    const [first, ...others] = facts;
    if (first) {
      cell(first, margin, inner);
      top += block;
    }
    if (others.length) {
      const width = (inner - 4 * scale * (others.length - 1)) / others.length;
      others.forEach((fact, index) => cell(fact, margin + index * (width + 4 * scale), width));
      top += block;
    }
    top += 1.5 * scale;
  } else {
    let size = (compact ? 2.8 : 3.4) * (beside ? 1.2 : 1);
    const line = ([name, words]) => `${name} ${words}`;
    const pair = facts.length === 3 && !beside ? [line(facts[1]), line(facts[2])] : null;
    const half = (factsWidth - 3) / 2;
    if (pair && pair.every((words) => widthOf(words, size, dpi) <= half)) {
      text(line(facts[0]), size, margin, top);
      text(pair[0], size, margin, top + size * 1.2);
      text(pair[1], size, margin + half + 3, top + size * 1.2);
      top += size * 2.4;
    } else {
      size = fitSize(facts.map(line), size, factsWidth, dpi, 1.9);
      for (const fact of facts) {
        text(line(fact), size, margin, top);
        top += size * 1.2;
      }
    }
    top += compact ? 0.5 : 1;
  }

  if (square && !beside) {
    const room = Math.min(H - top - margin * 0.7, inner, tall ? H * 0.36 : 30);
    const dots = clamp(Math.floor(room / dot / square.modules), MIN_DOTS, 24);
    const size = square.modules * dots * dot;
    place(square, dots, size, (W - size) / 2, top + Math.max(0, (H - margin * 0.7 - top - size) / 2));
  } else if (!square && choice.symbols.length) {
    const count = choice.symbols.length;
    const captionSize = tall ? 3.6 * clamp(H / 150, 0.75, 1.25) : compact ? 2.3 : 2.8;
    const gap = tall ? 3.4 : 0;
    const bottom = H - (tall ? margin * 0.8 : 1.4);
    const each = (bottom - top - gap * (count - 1)) / count;
    const barHeight = clamp(each - captionSize * 1.15, 4, tall ? (count > 1 ? 38 : 48) : 24);
    const used = (barHeight + captionSize * 1.15) * count + gap * (count - 1);
    let y = top + Math.max(0, (bottom - top - used) / 2);
    for (const symbol of choice.symbols) {
      const symbolWidth = symbol.modules * symbol.dots * dot;
      const quiet = symbol.quiet * symbol.dots * dot;
      const x = Math.max(0, (W - symbolWidth) / 2);
      // The engine leaves the quiet zone above the bars too, where it is not needed.
      place(symbol, symbol.dots, barHeight, x, y - quiet);
      const words =
        format.takes === "gs1"
          ? symbol.elements ? writeElements(symbol.elements) : barcode.text
          : symbol.human || barcode.text;
      const captionWidth = Math.max(symbolWidth - quiet, W * 0.5);
      const size = fitSize([words], captionSize, Math.min(captionWidth, inner), dpi, 1.6);
      const shown = shorten(words, size, inner, dpi).text;
      text(shown, size, (W - widthOf(shown, size, dpi)) / 2, y + barHeight + size * 0.12);
      y += barHeight + captionSize * 1.15 + gap;
    }
  }

  return {
    doc: {
      schema: 3,
      id: "label",
      name: content.product || "label",
      label: {
        size: { width: mm(W), height: mm(H) },
        gap: mm(3),
        margin: { top: 0, right: 0, bottom: 0, left: 0 },
        dpi,
        orientation: W > H ? "Landscape" : "Portrait",
        copies,
      },
      root,
      nodes,
      variables: [],
      metadata: {},
    },
    notes,
    cut,
    bar,
    barcodes: choice.symbols.length,
    // Below two dots the printer cannot keep narrow and wide bars apart.
    tooThin: bar !== null && bar < dot * MIN_DOTS - 0.001,
  };
}

/** Advice about the width of the bars, or "" when there is nothing to say. */
export function barAdvice(symbology, bar) {
  const format = FORMATS[symbology];
  if (bar === null || bar === undefined) return "";
  if (format.matrix) {
    return bar < 0.38
      ? `The squares in this ${format.name} code are ${bar.toFixed(2)} mm wide, which is small for a hand scanner. A bigger label gives bigger squares.`
      : "";
  }
  const width = bar.toFixed(2);
  if (bar < format.bar[0] - 0.005) {
    return `The bars are ${width} mm wide, which is thinner than ${format.name} should be printed. Use a wider label or less text in the barcode.`;
  }
  if ((symbology === "gs1-128" || symbology === "itf-14") && bar < CASE_BAR_MM) {
    return `The bars are ${width} mm wide. GS1 asks for at least 0.495 mm on cases that are scanned in a warehouse or depot, so use a bigger label for those.`;
  }
  return "";
}

function textKind(value, sizeMm, color) {
  return {
    Text: {
      text: String(value).replaceAll("${", "$ {"),
      style: {
        font: { Builtin: "Zero" },
        size: mm(sizeMm),
        bold: false,
        italic: false,
        underline: false,
        color,
        letter_spacing: 0,
        line_height_milli: 1200,
      },
      align: "Left",
      vertical_align: "Top",
      wrap: "None",
      overflow: "Clip",
      max_lines: 1,
      frame: null,
    },
  };
}

function rectKind(width, height) {
  return {
    Shape: {
      shape: { Rect: { size: { width: mm(width), height: mm(height) }, corner_radius: 0 } },
      stroke: null,
      fill: BLACK,
    },
  };
}
