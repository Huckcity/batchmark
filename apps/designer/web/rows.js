/*
 * Spreadsheet rows: reading CSV files, matching columns to the fields on a label, and checking
 * each row. Everything here is plain data in and out; the page is drawn in batch.js.
 */

import { gs1_check_elements, label_problem, missing_characters } from "./pkg/batchmark_designer_wasm.js";
import {
  FORMATS,
  bareNumber,
  barcodeValue,
  buildLabel,
  displayDate,
  gs1Elements,
  gtin14,
  writeElements,
} from "./label.js";

/** Rows checked in one go. */
export const MAX_ROWS = 5000;
/** Labels one row may ask for. */
export const MAX_COPIES = 10000;

// ------------------------------------------------------------------ reading

/** The text of a CSV file. Excel writes UTF-8 with a mark, UTF-16 or the Windows alphabet. */
export function decodeText(buffer) {
  const bytes = new Uint8Array(buffer);
  if (bytes[0] === 0xff && bytes[1] === 0xfe) return new TextDecoder("utf-16le").decode(bytes);
  if (bytes[0] === 0xfe && bytes[1] === 0xff) return new TextDecoder("utf-16be").decode(bytes);
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return new TextDecoder("windows-1252").decode(bytes);
  }
}

/** The character between cells: the one that splits the first line into the most cells. */
function separator(text) {
  const counts = { ",": 0, ";": 0, "\t": 0 };
  let quoted = false;
  for (const character of text) {
    if (character === '"') quoted = !quoted;
    else if (quoted) continue;
    else if (character === "\n") {
      if (Object.values(counts).some((count) => count > 0)) break;
    } else if (character in counts) counts[character] += 1;
  }
  return Object.entries(counts).sort((a, b) => b[1] - a[1])[0][0];
}

/** Rows of a CSV file in the shape the workbook reader uses. Row numbers match a spreadsheet's. */
export function parseCsv(source) {
  const text = source.replace(/^\ufeff/, "");
  const between = separator(text);
  const rows = [];
  let cells = [];
  let cell = "";
  let quoted = false;
  let number = 1;
  const endRow = () => {
    cells.push({ kind: "text", text: cell.trim() });
    if (cells.some((entry) => entry.text !== "")) rows.push({ number, cells });
    number += 1;
    cells = [];
    cell = "";
  };
  for (let index = 0; index < text.length; index += 1) {
    const character = text[index];
    if (quoted) {
      if (character !== '"') cell += character;
      else if (text[index + 1] === '"') {
        cell += '"';
        index += 1;
      } else quoted = false;
    } else if (character === '"' && cell.trim() === "") {
      cell = "";
      quoted = true;
    } else if (character === between) {
      cells.push({ kind: "text", text: cell.trim() });
      cell = "";
    } else if (character === "\n" || character === "\r") {
      if (character === "\r" && text[index + 1] === "\n") index += 1;
      endRow();
    } else cell += character;
  }
  if (cell !== "" || cells.length) endRow();
  return rows;
}

// ----------------------------------------------------------------- matching

export const FIELDS = ["product", "code", "lot", "date", "copies"];

/** Column names that mean each field, best first. Compared without spaces or punctuation. */
const NAMES = {
  product: ["product", "productname", "productdescription", "itemdescription", "description", "itemname", "item", "name", "title", "goods"],
  code: ["casegtin", "casebarcode", "caseean", "outerbarcode", "outercasebarcode", "gtin14", "itf14", "dun14", "tuc", "gtin", "gtin13", "barcode", "barcodenumber", "ean", "ean13", "eancode", "eanbarcode", "upc", "upca", "upccode"],
  lot: ["lot", "lotnumber", "lotno", "lotcode", "batch", "batchnumber", "batchno", "batchcode", "lotbatch", "batchlot"],
  date: ["bestbefore", "bestbeforedate", "bestbeforeend", "bestbeforebbe", "bbe", "bbd", "bb", "useby", "usebydate", "expiry", "expirydate", "expires", "expirationdate", "exp", "expdate"],
  copies: ["labels", "labelstoprint", "numberoflabels", "nooflabels", "labelqty", "labelquantity", "labelcount", "copies", "qty", "quantity", "cases", "numberofcases", "noofcases", "casestoprint"],
};
/** Single words that mark a longer column name, such as "Outer case EAN (14 digit)". */
const WORDS = {
  code: ["gtin", "gtin14", "ean", "barcode", "upc", "itf14", "dun14"],
  lot: ["lot", "batch"],
  date: ["bbe", "bbd", "expiry", "expires"],
  copies: ["labels", "copies", "qty", "quantity"],
  product: ["product", "description"],
};

const squash = (text) => String(text).toLowerCase().replace(/[^a-z0-9]+/g, "");

function score(field, header) {
  const name = squash(header);
  const exact = NAMES[field].indexOf(name);
  if (exact >= 0) return 100 - exact;
  const words = String(header).toLowerCase().split(/[^a-z0-9]+/);
  if (field === "date" && /best\s*before|use\s*by/i.test(header)) return 50;
  if (WORDS[field].some((word) => words.includes(word))) {
    // "Unit barcode" loses to "Case barcode" when a sheet has both.
    return field === "code" && words.some((word) => ["case", "outer", "carton"].includes(word)) ? 45 : 40;
  }
  return 0;
}

/** The column for each field, or -1. A column is used once. */
export function matchColumns(headers) {
  const pairs = [];
  for (const field of FIELDS) {
    headers.forEach((header, column) => {
      const points = score(field, header);
      if (points) pairs.push({ field, column, points });
    });
  }
  pairs.sort((a, b) => b.points - a.points || a.column - b.column);
  const matched = Object.fromEntries(FIELDS.map((field) => [field, -1]));
  const used = new Set();
  for (const { field, column } of pairs) {
    if (matched[field] >= 0 || used.has(column)) continue;
    matched[field] = column;
    used.add(column);
  }
  return matched;
}

/** Which of the first rows holds the column names. Sheets often start with a title. */
export function findHeaderRow(rows) {
  let best = 0;
  let most = 0;
  rows.slice(0, 15).forEach((row, index) => {
    const names = row.cells.map((cell) => (cell.kind === "text" ? cell.text : ""));
    const found = Object.values(matchColumns(names)).filter((column) => column >= 0).length;
    if (found > most) {
      most = found;
      best = index;
    }
  });
  return best;
}

/** Whether a date column name means "use by" (17) or "best before" (15). */
export function dateKindFor(header) {
  return /use\s*by|exp/i.test(header ?? "") ? "17" : "15";
}

// -------------------------------------------------------------------- dates

const MONTH_NAMES = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const NUMERIC = /^(\d{1,2})[/.\-\s](\d{1,2})[/.\-\s](\d{4}|\d{2})$/;

function fullYear(text) {
  return text.length === 2 ? 2000 + Number(text) : Number(text);
}

function realDate(y, m, d) {
  if (m < 1 || m > 12 || d < 0 || d > 31) return null;
  if (d > new Date(Date.UTC(y, m, 0)).getUTCDate()) return null;
  return { y, m, d };
}

/** Read a date the way people type them. `order` is "dmy" or "mdy" for dates like 03/04/2027. */
export function parseDate(source, order) {
  const text = String(source).trim().replace(/[T ]\d{1,2}:\d{2}.*$/, "").replace(/,/g, " ").replace(/\s+/g, " ");
  let match = /^(\d{4})[/.-](\d{1,2})[/.-](\d{1,2})$/.exec(text);
  if (match) return realDate(Number(match[1]), Number(match[2]), Number(match[3]));
  match = NUMERIC.exec(text);
  if (match) {
    const [day, month] = order === "mdy" ? [match[2], match[1]] : [match[1], match[2]];
    return Number(day) ? realDate(fullYear(match[3]), Number(month), Number(day)) : null;
  }
  match = /^(\d{1,2})[/.-](\d{4})$/.exec(text);
  if (match) return realDate(Number(match[2]), Number(match[1]), 0);
  const month = (word) => MONTH_NAMES.indexOf(word.slice(0, 3).toLowerCase()) + 1;
  match = /^(\d{1,2})(?:st|nd|rd|th)?[ -]?([a-z]{3,9})\.?[ -]?(\d{4}|\d{2})$/i.exec(text);
  if (match) return Number(match[1]) ? realDate(fullYear(match[3]), month(match[2]), Number(match[1])) : null;
  match = /^([a-z]{3,9})\.? (\d{1,2})(?:st|nd|rd|th)? (\d{4})$/i.exec(text);
  if (match) return Number(match[2]) ? realDate(Number(match[3]), month(match[1]), Number(match[2])) : null;
  match = /^([a-z]{3,9})\.?[ -](\d{4})$/i.exec(text);
  if (match) return realDate(Number(match[2]), month(match[1]), 0);
  return null;
}

/** Whether a column has dates like 03/04/2027, and which order they are in if the column shows it. */
export function detectDateOrder(values) {
  let numeric = false;
  let dayFirst = false;
  let monthFirst = false;
  for (const value of values) {
    const match = NUMERIC.exec(String(value).trim());
    if (!match) continue;
    numeric = true;
    if (Number(match[1]) > 12) dayFirst = true;
    if (Number(match[2]) > 12) monthFirst = true;
  }
  return { numeric, order: monthFirst && !dayFirst ? "mdy" : "dmy", certain: dayFirst !== monthFirst };
}

// ------------------------------------------------------------------- checks

/** Characters GS1 allows in a lot number: set 82 of the General Specifications. */
const LOT_CHARACTER = /^[!"%&'()*+,\-./0-9:;<=>?A-Z_a-z]$/;

function checkDigit(body) {
  const sum = Array.from(body)
    .reverse()
    .reduce((total, digit, index) => total + Number(digit) * (index % 2 ? 1 : 3), 0);
  return (10 - (sum % 10)) % 10;
}

function numberProblem(cell, symbology) {
  const typed = cell.text;
  if (/^\d(\.\d+)?e\+?\d+$/i.test(typed)) {
    return `Excel has shortened the barcode number to ${typed}, so its last digits are gone. Format the column as text, type the number again and save the file.`;
  }
  const digits = bareNumber(typed);
  const letter = /\D/.exec(digits)?.[0];
  if (letter) {
    return `The barcode number ${typed} has “${letter}” in it. ${FORMATS[symbology].name} takes a GTIN, which is digits only. For your own product codes, choose Code 128.`;
  }
  if (FORMATS[symbology].takes === "upce") return "";
  if (!gtin14(digits)) {
    const hint =
      digits.length >= 9 && digits.length <= 11
        ? " Excel may have dropped a zero from the front."
        : "";
    return `The barcode number ${typed} has ${digits.length} digit${digits.length === 1 ? "" : "s"}. A GTIN has 8, 12, 13 or 14.${hint}`;
  }
  const expected = checkDigit(digits.slice(0, -1));
  if (expected !== Number(digits.at(-1))) {
    return `The barcode number ${typed} is not a real GTIN: its last digit should be ${expected}. A digit is wrong or two are swapped, so check it against your product list.`;
  }
  return "";
}

function lotProblem(lot, issue) {
  if (issue?.code === "gs1.length") {
    return `The lot number ${lot} is ${lot.length} characters long. GS1 allows 20.`;
  }
  const stray = Array.from(lot).find((character) => !LOT_CHARACTER.test(character));
  if (stray) {
    const named = stray === " " ? "a space" : `“${stray}”`;
    return `The lot number ${lot} has ${named} in it, which a GS1 barcode cannot hold. Use letters, digits and marks such as - . /`;
  }
  return "";
}

const FIELD_NAMES = { "01": "barcode number", 10: "lot number", 15: "best before date", 17: "use by date" };

/** A failed GS1 check in words, for data typed as GS1 fields. */
export function explainIssue(issue, elements) {
  const name = FIELD_NAMES[issue.ai] ?? (issue.ai ? `field (${issue.ai})` : "");
  const value = elements.find((element) => element.ai === issue.ai)?.value ?? "";
  if (issue.code === "gs1.check_digit" && /^\d+$/.test(value)) {
    return `The check digit of the ${name} is wrong. For these digits the last one should be ${checkDigit(value.slice(0, -1))}.`;
  }
  if (issue.ai === "10") return lotProblem(value, issue) || `The lot number is not valid: ${issue.message}.`;
  if (issue.ai === "01" && issue.code === "gs1.length") {
    return `The barcode number has ${value.length} digit${value.length === 1 ? "" : "s"}. A GTIN has 8, 12, 13 or 14.`;
  }
  if (issue.code === "gs1.date") return `The ${name} “${value}” is not a real date. Dates are written year, month, day, such as 270331.`;
  if (issue.code === "gs1.parse") return "This is not GS1 data yet. Write each field number in brackets, such as (01) for the barcode number.";
  return `${name ? `The ${name} is not valid: ` : ""}${issue.message}.`;
}

/**
 * The value of a field for one row. `source` is `{ from: "column", column }`,
 * `{ from: "same", value }` for every row alike, or `{ from: "none" }`.
 */
function read(row, source) {
  if (source.from === "column") return row.cells[source.column] ?? { kind: "text", text: "" };
  return { kind: "text", text: source.from === "same" ? String(source.value ?? "").trim() : "" };
}

/**
 * Check one row and work out its label.
 *
 * `setup` is `{ sources, dateKind, dateOrder, symbology, stock }`. Returns
 * `{ number, content, copies, problems, warnings, barcode }`. A row with problems is never printed.
 */
export function checkRow(row, setup, today = new Date()) {
  const { sources, dateKind, dateOrder, symbology, stock } = setup;
  const format = FORMATS[symbology];
  const problems = [];
  const warnings = [];
  const cells = Object.fromEntries(FIELDS.map((field) => [field, read(row, sources[field])]));
  const broken = Object.entries(cells).filter(([, cell]) => cell.kind === "error");
  for (const [, cell] of broken) {
    problems.push(`Excel shows the error ${cell.text} in this row. Fix the formula and save the file.`);
  }
  const ok = (field) => cells[field].kind !== "error";

  // How many labels.
  let copies = 1;
  const asked = cells.copies.text.replace(/,(?=\d{3}\b)/g, "");
  if (sources.copies.from === "column" && ok("copies")) {
    if (asked === "") problems.push("There is no number of labels in this row. Type 0 if it needs none.");
    else if (!/^\d+(\.0+)?$/.test(asked)) problems.push(`“${cells.copies.text}” is not a whole number of labels.`);
    else copies = Number(asked);
  } else if (sources.copies.from === "same") {
    copies = /^\d+$/.test(asked) ? Number(asked) : 1;
  }
  if (copies > MAX_COPIES) {
    problems.push(`This row asks for ${copies.toLocaleString("en-GB")} labels. The most for one row is ${MAX_COPIES.toLocaleString("en-GB")}.`);
  }

  // The product name.
  const product = cells.product.text.replace(/\s+/g, " ").trim();
  if (sources.product.from === "column" && ok("product") && !product) {
    problems.push("There is no product name in this row.");
  }
  const missing = missing_characters(product);
  if (missing) problems.push(`The label font cannot print ${Array.from(missing).map((c) => `“${c}”`).join(" ")} in the product name.`);

  // The barcode number.
  const code = cells.code.text.trim();
  let codeBad = !ok("code");
  if (ok("code") && !code) {
    problems.push("There is no barcode number in this row.");
    codeBad = true;
  } else if (ok("code") && format.takes !== "text") {
    const problem = numberProblem(cells.code, symbology);
    if (problem) {
      problems.push(problem);
      codeBad = true;
    }
  }

  // The lot number.
  const lot = cells.lot.text.trim();
  if (sources.lot.from === "column" && ok("lot")) {
    if (!lot) problems.push("There is no lot number in this row.");
    else if (cells.lot.kind === "date") {
      problems.push(`Excel has turned this lot number into a date (${lot}). Format the column as text, type the lot number again and save the file.`);
    }
  }

  // The date.
  let date = null;
  const dateName = dateKind === "15" ? "best before date" : "use by date";
  if (sources.date.from !== "none" && ok("date")) {
    const typed = cells.date.text;
    if (!typed) problems.push(`There is no ${dateName} in this row.`);
    else {
      date = parseDate(typed, dateOrder);
      if (!date) problems.push(`“${typed}” is not a date that can be read. Write it like 31/03/2027 or 31 Mar 2027.`);
      else if (Math.abs(date.y - today.getFullYear()) > 49) {
        problems.push(`The year in “${typed}” is too far away for a barcode, which holds two digits of the year.`);
      } else if (!date.d && dateKind === "17") {
        problems.push(`The use by date “${typed}” has no day. A use by date needs one.`);
      } else {
        const end = date.d ? new Date(date.y, date.m - 1, date.d + 1) : new Date(date.y, date.m, 1);
        if (end <= today) warnings.push(`The ${dateName} ${displayDate(date)} has already passed.`);
      }
    }
  }

  const content = { product, code: format.takes === "text" ? code : bareNumber(code), lot, date, dateKind };
  const result = { number: row.number, content, copies, problems, warnings, barcode: null, bar: null };
  if (codeBad || problems.length) {
    // The lot is checked with the barcode below, so say what is wrong with it here as well.
    if (lot && cells.lot.kind !== "date" && format.takes === "gs1") {
      const report = JSON.parse(gs1_check_elements(JSON.stringify([["10", lot]])));
      const problem = report.ok ? "" : lotProblem(lot, report.issues[0]);
      if (problem) problems.push(problem);
    }
    return result;
  }

  if (format.takes === "gs1") {
    const elements = gs1Elements(content);
    const report = JSON.parse(gs1_check_elements(JSON.stringify(elements)));
    if (!report.ok) {
      for (const issue of report.issues) {
        problems.push((issue.ai === "10" && lotProblem(lot, issue)) || `The GS1 check failed: ${issue.message}.`);
      }
      return result;
    }
    result.barcode = { symbology, payload: report.canonical, gs1: true, text: writeElements(elements), elements };
  } else {
    const { value, problem } = barcodeValue(symbology, code);
    if (problem) {
      problems.push(problem);
      return result;
    }
    result.barcode = { symbology, payload: value, gs1: false, text: value };
  }

  const label = buildLabel({ content, barcode: result.barcode, stock });
  if (label.error) {
    problems.push(
      format.accepts
        ? `${format.name} cannot hold “${code}”. It takes ${format.accepts}.`
        : `This does not fit in a ${format.name} barcode: ${label.error}.`,
    );
    return result;
  }
  const refused = label_problem(JSON.stringify(label.doc));
  if (refused || label.tooThin) {
    problems.push("The barcode is too long for this label size, so it would not scan. Use a bigger label.");
    return result;
  }
  if (label.cut) warnings.push("The product name is too long for the label, so it is cut short.");
  result.bar = label.bar;
  return result;
}
