// Runs the designer's spreadsheet code against the wasm build that ships.
//   node --test apps/designer/test/*.test.mjs
import assert from "node:assert/strict";
import fs from "node:fs";
import test from "node:test";

import { initSync } from "../web/pkg/batchmark_designer_wasm.js";
import { FORMATS, barAdvice, barcodeValue, buildLabel } from "../web/label.js";
import { checkRow, decodeText, detectDateOrder, findHeaderRow, matchColumns, parseCsv, parseDate } from "../web/rows.js";

initSync({ module: fs.readFileSync(new URL("../web/pkg/batchmark_designer_wasm_bg.wasm", import.meta.url)) });

const TODAY = new Date(2026, 11, 27);
const HEADERS = ["Product", "Case barcode", "Lot", "Best before", "Labels"];

function setup(changes = {}) {
  const matched = matchColumns(HEADERS);
  return {
    sources: Object.fromEntries(Object.entries(matched).map(([field, column]) => [field, { from: "column", column }])),
    dateKind: "15",
    dateOrder: "dmy",
    symbology: "gs1-128",
    stock: { width: 100, height: 150, dpi: 203 },
    ...changes,
  };
}

function row(values, changes) {
  const cells = values.map((value) => (typeof value === "object" ? value : { kind: "text", text: value }));
  return checkRow({ number: 7, cells }, setup(changes), TODAY);
}

const GOOD = ["Bramble jam", "05012345678900", "L2701", "31/03/2027", "4"];
const withCell = (index, value) => GOOD.map((cell, at) => (at === index ? value : cell));

function onlyProblem(values, pattern, changes) {
  const result = row(values, changes);
  assert.equal(result.problems.length, 1, JSON.stringify(result.problems));
  assert.match(result.problems[0], pattern);
}

test("a good row is ready to print", () => {
  const result = row(GOOD);
  assert.deepEqual(result.problems, []);
  assert.deepEqual(result.warnings, []);
  assert.equal(result.copies, 4);
  assert.equal(result.barcode.text, "(01)05012345678900(15)270331(10)L2701");
  assert.equal(result.barcode.payload, "01050123456789001527033110L2701");
});

test("8, 12 and 13 digit numbers are carried as 14", () => {
  assert.equal(row(withCell(1, "5012345678900")).barcode.elements[0][1], "05012345678900");
  assert.equal(row(withCell(1, "036000291452")).barcode.elements[0][1], "00036000291452");
  assert.equal(row(withCell(1, "9638-5074")).barcode.elements[0][1], "00000096385074");
});

test("bad barcode numbers are explained", () => {
  onlyProblem(withCell(1, ""), /no barcode number/);
  onlyProblem(withCell(1, "05012345678901"), /last digit should be 0/);
  onlyProblem(withCell(1, "36000291452"), /11 digits.*dropped a zero/);
  onlyProblem(withCell(1, "123"), /has 3 digits\. A GTIN has 8, 12, 13 or 14\.$/);
  onlyProblem(withCell(1, "5.01235E+12"), /Excel has shortened/);
  onlyProblem(withCell(1, "JAM-01"), /has “J” in it.*Code 128/);
});

test("bad lot numbers are explained", () => {
  onlyProblem(withCell(2, ""), /no lot number/);
  onlyProblem(withCell(2, "L 27"), /has a space in it/);
  onlyProblem(withCell(2, "L27é"), /“é”/);
  onlyProblem(withCell(2, "L2701-L2701-L2701-L2701"), /23 characters long\. GS1 allows 20/);
  onlyProblem(withCell(2, { kind: "date", text: "2027-03-01" }), /turned this lot number into a date/);
  assert.equal(row(withCell(2, "l27(b)")).barcode.payload, "01050123456789001527033110l27(b)");
});

test("every mistake in a row is listed at once", () => {
  const result = row(["", "05012345678901", "L 27", "31/02/2027", "two"]);
  assert.equal(result.problems.length, 5, JSON.stringify(result.problems));
});

test("bad dates and amounts are explained", () => {
  onlyProblem(withCell(3, ""), /no best before date/);
  onlyProblem(withCell(3, "31/02/2027"), /not a date that can be read/);
  onlyProblem(withCell(3, "46477"), /not a date that can be read/);
  onlyProblem(withCell(3, "Mar 2027"), /has no day/, { dateKind: "17" });
  onlyProblem(withCell(4, ""), /no number of labels/);
  onlyProblem(withCell(4, "1.5"), /not a whole number/);
  onlyProblem(withCell(4, "-2"), /not a whole number/);
  onlyProblem(withCell(4, "250000"), /asks for 250,000 labels/);
  assert.equal(row(withCell(4, "0")).copies, 0);
  assert.equal(row(withCell(4, "1,200")).copies, 1200);
});

test("Excel errors and letters the font lacks stop a row", () => {
  onlyProblem(withCell(0, { kind: "error", text: "#REF!" }), /Excel shows the error #REF!/);
  onlyProblem(withCell(0, "Jam 茶"), /cannot print “茶”/);
  onlyProblem(withCell(0, ""), /no product name/);
});

test("a date that has passed is a warning", () => {
  const result = row(withCell(3, "26/12/2026"));
  assert.deepEqual(result.problems, []);
  assert.match(result.warnings[0], /already passed/);
  assert.deepEqual(row(withCell(3, "27/12/2026")).warnings, []);
});

test("fields can be left off or the same for every row", () => {
  const { sources } = setup();
  const fixed = row(GOOD, { sources: { ...sources, lot: { from: "same", value: "X1" }, date: { from: "none" }, copies: { from: "none" } } });
  assert.equal(fixed.barcode.text, "(01)05012345678900(10)X1");
  assert.equal(fixed.copies, 1);
});

test("dates are read the way people type them", () => {
  const read = (text, order = "dmy") => {
    const date = parseDate(text, order);
    return date && [date.y, date.m, date.d];
  };
  assert.deepEqual(read("2027-03-31"), [2027, 3, 31]);
  assert.deepEqual(read("2027-03-31T00:00:00"), [2027, 3, 31]);
  assert.deepEqual(read("3/4/27"), [2027, 4, 3]);
  assert.deepEqual(read("3/4/27", "mdy"), [2027, 3, 4]);
  assert.deepEqual(read("31.03.2027"), [2027, 3, 31]);
  assert.deepEqual(read("31-Mar-27"), [2027, 3, 31]);
  assert.deepEqual(read("31st March 2027"), [2027, 3, 31]);
  assert.deepEqual(read("Mar 31, 2027"), [2027, 3, 31]);
  assert.deepEqual(read("29/02/2028"), [2028, 2, 29]);
  assert.deepEqual(read("March 2027"), [2027, 3, 0]);
  assert.deepEqual(read("03/2027"), [2027, 3, 0]);
  for (const bad of ["29/02/2027", "31/13/2027", "0/3/2027", "soon", "20270331", "32 Mar 2027"]) assert.equal(read(bad), null, bad);
});

test("the date order comes from the column", () => {
  assert.deepEqual(detectDateOrder(["03/04/2027", "31/03/2027"]), { numeric: true, order: "dmy", certain: true });
  assert.deepEqual(detectDateOrder(["03/04/2027", "03/31/2027"]), { numeric: true, order: "mdy", certain: true });
  assert.deepEqual(detectDateOrder(["03/04/2027"]), { numeric: true, order: "dmy", certain: false });
  assert.equal(detectDateOrder(["2027-03-31"]).numeric, false);
});

test("columns are found by the names people use", () => {
  const find = (...headers) => matchColumns(headers);
  assert.deepEqual(find("SKU", "Description", "Unit barcode", "Outer case barcode", "Batch No.", "BBE", "Qty"), {
    product: 1, code: 3, lot: 4, date: 5, copies: 6,
  });
  assert.deepEqual(find("Item", "GTIN-14", "Lot #", "Use By Date"), { product: 0, code: 1, lot: 2, date: 3, copies: -1 });
  // "Beans" has "ean" in it and "Production date" is not a best before date.
  assert.deepEqual(find("Beans", "Production date", "Price"), { product: -1, code: -1, lot: -1, date: -1, copies: -1 });
});

test("a title above the column names is skipped", () => {
  const rows = parseCsv("Glencam Foods,,\n\nProduct,Barcode,Lot\nJam,5012345678900,L1\n");
  assert.equal(findHeaderRow(rows), 1);
  assert.deepEqual(rows.map((entry) => entry.number), [1, 3, 4]);
});

test("CSV files in the shapes spreadsheets write", () => {
  const cells = (text) => parseCsv(text).map((entry) => entry.cells.map((cell) => cell.text));
  assert.deepEqual(cells('a;b;c\r\n"x;1";2;3\r\n'), [["a", "b", "c"], ["x;1", "2", "3"]]);
  assert.deepEqual(cells("a\tb\n1\t2"), [["a", "b"], ["1", "2"]]);
  assert.deepEqual(cells('a,b\n"5"" pot","two\nlines"'), [["a", "b"], ['5" pot', "two\nlines"]]);
  assert.equal(decodeText(new Uint8Array([0x43, 0x72, 0xe8, 0x6d, 0x65]).buffer), "Crème");
  assert.equal(decodeText(new Uint8Array([0xff, 0xfe, 0x41, 0x00]).buffer), "A");
});

test("each format gets the digits it holds", () => {
  assert.equal(barcodeValue("ean-13", "05012345678900").value, "5012345678900");
  assert.equal(barcodeValue("itf-14", "5012345678900").value, "05012345678900");
  assert.equal(barcodeValue("upc-a", "036000291452").value, "036000291452");
  assert.equal(barcodeValue("ean-8", "00000096385074").value, "96385074");
  assert.match(barcodeValue("ean-13", "15012345678907").problem, /holds 13 digits/);
  assert.match(barcodeValue("upc-e", "036000291452").problem, /6, 7 or 8/);
});

test("all thirteen formats make a label", () => {
  const codes = { code39: "BIN-A4-22", code93: "BIN 42", itf: "123456", codabar: "12-34", "ean-8": "96385074", "upc-e": "01234565", "upc-a": "036000291452" };
  assert.equal(Object.keys(FORMATS).length, 13);
  for (const symbology of Object.keys(FORMATS)) {
    const result = row(withCell(1, codes[symbology] ?? "05012345678900"), { symbology });
    assert.deepEqual(result.problems, [], symbology);
  }
});

test("a value the format cannot hold is explained", () => {
  onlyProblem(withCell(1, "bin a4"), /Codabar cannot hold “bin a4”\. It takes digits/, { symbology: "codabar" });
  onlyProblem(withCell(1, "123"), /ITF cannot hold “123”\. It takes an even number of digits/, { symbology: "itf" });
});

test("a barcode too long for the label stops the row", () => {
  onlyProblem(GOOD, /too long for this label size/, { stock: { width: 30, height: 20, dpi: 203 } });
});

test("a case label splits its barcode so the bars are wide enough", () => {
  const { content, barcode } = row(GOOD);
  const label = buildLabel({ content, barcode, stock: { width: 100, height: 150, dpi: 203 } });
  assert.ok(label.barcodes > 1);
  assert.ok(label.bar >= 0.495, String(label.bar));
  assert.equal(barAdvice("gs1-128", label.bar), "");
  const small = buildLabel({ content, barcode, stock: { width: 100, height: 50, dpi: 203 } });
  assert.equal(small.barcodes, 1);
  assert.match(barAdvice("gs1-128", small.bar), /at least 0\.495 mm/);
});
