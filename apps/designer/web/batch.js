/*
 * A whole spreadsheet: choose a file, match its columns, check every row, and make one PDF or ZPL
 * file with all the labels.
 */

import { PrintRun, free_labels, max_pdf_pages } from "./pkg/batchmark_designer_wasm.js";
import { FORMATS, barAdvice, buildLabel, displayDate } from "./label.js";
import {
  FIELDS,
  MAX_ROWS,
  checkRow,
  dateKindFor,
  decodeText,
  detectDateOrder,
  findHeaderRow,
  matchColumns,
  parseCsv,
  parseDate,
} from "./rows.js";

const $ = (id) => document.getElementById(id);
const MAX_FILE_BYTES = 20_000_000;
/** Table rows and problems drawn before a "show more" button. */
const TABLE_PAGE = 200;
const PROBLEM_PAGE = 6;

const SAMPLE = `Product,Case barcode,Lot,Best before,Labels
Bramble Jam 340 g x 6,09501101531017,L2701,31/03/2027,4
Raspberry Jam 340 g x 6,09501101531024,L2702,31/03/2027,4
Seville Marmalade 340 g x 6,09501101531031,L2703,30/04/2027,2
Lemon Curd 310 g x 6,09501101531048,L2704,28/02/2027,2
Oat Biscuits 180 g x 12,09501101531055,B-1182,15/06/2027,6
Ginger Biscuits 180 g x 12,09501101531602,B-1183,15/06/2027,6
Cheese Crackers 150 g x 12,09501101531079,B-1184,30/06/2027,3
Tomato Chutney 290 g x 6,09501101531086,C 0915,31/08/2027,3
Apple & Cider Chutney 290 g x 6,09501101531093,C0916,31/08/2027,3
Crème Fraîche Dressing 250 ml x 8,09501101531109,D221,14/02/2027,2
Honey Mustard Dressing 250 ml x 8,09501101531116,D222,14/02/2027,2
Granola 500 g x 6,09501101531123,G07,31/05/2027,0
`;

const FIELD_TEXT = {
  product: { name: "Product name", none: "Leave it off the label" },
  code: { name: "Barcode number", none: "Choose a column" },
  lot: { name: "Lot or batch", none: "Leave it off the label", same: "The same for every row" },
  date: { name: "Date", none: "Leave it off the label", same: "The same for every row" },
  copies: { name: "Labels for each row", none: "One label for each row", same: "The same number for every row" },
};

/** "A", "B" ... "AA" for a column, as the spreadsheet shows it. */
function columnLetter(index) {
  let letters = "";
  for (let rest = index + 1; rest > 0; rest = Math.floor((rest - 1) / 26)) {
    letters = String.fromCharCode(65 + ((rest - 1) % 26)) + letters;
  }
  return letters;
}

const plural = (count, one, many = `${one}s`) => `${count.toLocaleString("en-GB")} ${count === 1 ? one : many}`;
const pause = () => new Promise((resolve) => setTimeout(resolve, 0));

let workbookReader = null;
/** The Excel reader is a second download, fetched the first time a workbook is opened. */
async function readWorkbook(bytes) {
  workbookReader ??= import("./pkg/batchmark_designer_sheet.js").then(async (module) => {
    await module.default();
    return module.read_workbook;
  });
  try {
    return JSON.parse((await workbookReader)(bytes));
  } catch (error) {
    if (typeof error === "string") throw new Error(error);
    workbookReader = null;
    throw new Error("The part of this page that reads Excel files did not load. Check your connection and try again, or save the sheet as CSV.");
  }
}

export function createBatch(page) {
  const state = {
    sheets: [],
    sheet: 0,
    fileName: "",
    /** Index in the sheet's rows of the column names, or -1 when it has none. */
    header: 0,
    sources: {},
    dateKind: "15",
    dateOrder: "dmy",
    /** One result of `checkRow` for each row of the list. */
    checked: [],
    current: 0,
    shownRows: TABLE_PAGE,
    shownProblems: PROBLEM_PAGE,
    checking: 0,
    making: false,
    stop: false,
    fileUrl: "",
  };

  const sheet = () => state.sheets[state.sheet];
  const dataRows = () => sheet().rows.slice(state.header + 1, state.header + 1 + MAX_ROWS);
  const headerCells = () => (state.header >= 0 ? sheet().rows[state.header].cells.map((cell) => cell.text) : []);
  const loaded = () => state.sheets.length > 0;
  const ready = () => state.checked.filter((row) => !row.problems.length && row.copies > 0);
  const bad = () => state.checked.filter((row) => row.problems.length);

  // -------------------------------------------------------------- opening

  function fail(message) {
    $("csv-error").hidden = false;
    $("csv-error").textContent = message;
  }

  async function open(file) {
    if (!file) return;
    $("csv-error").hidden = true;
    if (file.size > MAX_FILE_BYTES) {
      fail("This file is larger than 20 MB. Save the product list on its own and load that.");
      return;
    }
    try {
      const buffer = await file.arrayBuffer();
      const start = new Uint8Array(buffer.slice(0, 4));
      // Workbooks are zip files, except the old .xls, which starts with D0 CF.
      const workbook = (start[0] === 0x50 && start[1] === 0x4b) || (start[0] === 0xd0 && start[1] === 0xcf);
      if (workbook) {
        $("batch-hint").textContent = "Reading the spreadsheet.";
        use(await readWorkbook(new Uint8Array(buffer)), file.name);
      } else {
        openText(decodeText(buffer), file.name);
      }
    } catch (error) {
      fail(error?.message || "This file could not be read.");
    } finally {
      paintHint();
      $("csv-input").value = "";
    }
  }

  function openText(text, name) {
    if (text.includes("\u0000")) throw new Error("This file could not be read as a spreadsheet. Save it as .xlsx or .csv and try again.");
    use([{ name: "", rows: parseCsv(text), truncated: false }], name);
  }

  function use(sheets, name) {
    const filled = sheets.filter((entry) => entry.rows.length);
    if (!filled.length) throw new Error("This spreadsheet has no rows in it.");
    state.sheets = filled;
    state.fileName = name;
    // Start on the sheet that looks most like a product list.
    const matches = filled.map((entry) => {
      const cells = entry.rows[findHeaderRow(entry.rows)].cells.map((cell) => cell.text);
      return Object.values(matchColumns(cells)).filter((column) => column >= 0).length;
    });
    state.sheet = matches.indexOf(Math.max(...matches));
    startSheet();
  }

  function startSheet() {
    state.header = findHeaderRow(sheet().rows);
    match();
  }

  /** Match the columns afresh, then check every row. */
  function match() {
    const headers = headerCells();
    const matched = matchColumns(headers);
    for (const field of FIELDS) {
      state.sources[field] = matched[field] >= 0 ? { from: "column", column: matched[field] } : { from: "none" };
    }
    if (matched.date >= 0) state.dateKind = dateKindFor(headers[matched.date]);
    state.current = 0;
    state.shownRows = TABLE_PAGE;
    state.shownProblems = PROBLEM_PAGE;
    $("skip-bad").checked = false;
    $("only-bad").checked = false;
    findDateOrder();
    arrange();
    paintFile();
    paintMatch();
    recheck({ first: true });
  }

  function findDateOrder() {
    const source = state.sources.date;
    const values = source.from === "column" ? dataRows().map((row) => row.cells[source.column]?.text ?? "") : [];
    const found = detectDateOrder(values);
    state.dateOrder = found.order;
    $("date-order-field").hidden = !found.numeric;
    $("date-order").value = found.order;
  }

  function clear() {
    state.sheets = [];
    state.checked = [];
    state.fileName = "";
    state.checking += 1;
    $("csv-error").hidden = true;
    paintFile();
    enter();
  }

  // -------------------------------------------------------------- columns

  function paintHint() {
    $("batch-hint").textContent = "The file is read on this computer and is not uploaded. One row makes one kind of label.";
  }

  function options(select, entries, chosen) {
    select.replaceChildren(
      ...entries.map(([value, text]) => {
        const option = document.createElement("option");
        option.value = value;
        option.textContent = text;
        return option;
      }),
    );
    select.value = String(chosen);
  }

  function paintFile() {
    $("csv-meta").hidden = !loaded();
    $("sheet-choice").hidden = !loaded();
    $("columns-panel").hidden = !loaded();
    if (!loaded()) {
      $("jump").hidden = true;
      return;
    }
    const count = Math.max(0, sheet().rows.length - state.header - 1);
    $("csv-file").textContent = state.fileName;
    $("csv-count").textContent = plural(count, "row");
    $("sheet-name-field").hidden = state.sheets.length < 2;
    options($("sheet-name"), state.sheets.map((entry, index) => [index, entry.name]), state.sheet);
    const names = sheet().rows.slice(0, 15).map((row, index) => {
      const words = row.cells.map((cell) => cell.text).filter(Boolean).join(", ");
      return [index, `Row ${row.number}: ${words.length > 48 ? `${words.slice(0, 46)}...` : words}`];
    });
    options($("header-row"), [...names, [-1, "This sheet has no column names"]], state.header);
    if (count > MAX_ROWS || sheet().truncated) {
      fail(`This sheet has more than ${MAX_ROWS.toLocaleString("en-GB")} rows. The first ${MAX_ROWS.toLocaleString("en-GB")} are used, so split the list into smaller files for the rest.`);
    }
  }

  function example(field) {
    const source = state.sources[field];
    if (source.from !== "column") return "";
    const cell = dataRows()
      .map((row) => row.cells[source.column]?.text)
      .find(Boolean);
    if (!cell) return "This column is empty.";
    if (field === "date") {
      const date = parseDate(cell, state.dateOrder);
      return date ? `First row: ${displayDate(date)}` : `First row: ${cell}`;
    }
    return `First row: ${cell.length > 60 ? `${cell.slice(0, 58)}...` : cell}`;
  }

  function paintMatch() {
    const headers = headerCells();
    const width = Math.max(0, ...sheet().rows.slice(0, 50).map((row) => row.cells.length));
    const columns = Array.from({ length: width }, (_, index) => [
      `column:${index}`,
      headers[index] ? headers[index] : `Column ${columnLetter(index)}`,
    ]);
    $("match").replaceChildren(
      ...FIELDS.map((field) => {
        const words = FIELD_TEXT[field];
        const source = state.sources[field];
        const row = document.createElement("div");
        row.className = "match-row";
        const label = document.createElement("label");
        label.htmlFor = `match-${field}`;
        label.textContent = words.name;
        const select = document.createElement("select");
        select.id = `match-${field}`;
        const choices = [["none", words.none], ...columns];
        if (words.same) choices.splice(1, 0, ["same", words.same]);
        options(select, choices, source.from === "column" ? `column:${source.column}` : source.from);
        const note = document.createElement("p");
        note.className = "match-note";
        note.textContent = example(field);
        select.addEventListener("change", () => {
          const [from, column] = select.value.split(":");
          state.sources[field] = from === "column" ? { from, column: Number(column) } : { from, value: "" };
          if (field === "date" && from === "column") {
            state.dateKind = dateKindFor(headers[Number(column)] ?? "");
            findDateOrder();
          } else if (field === "date") $("date-order-field").hidden = true;
          paintMatch();
          if (from === "same") $(`same-${field}`).focus();
          recheck();
        });
        row.append(label, select);
        if (source.from === "same") {
          const input = document.createElement("input");
          input.id = `same-${field}`;
          input.type = field === "date" ? "date" : field === "copies" ? "number" : "text";
          if (field === "copies") {
            input.min = "1";
            input.max = "10000";
          }
          input.value = source.value;
          input.setAttribute("aria-label", `${words.name} for every row`);
          input.addEventListener("input", () => {
            source.value = input.value;
            recheck();
          });
          row.append(input);
        }
        if (note.textContent) row.append(note);
        return row;
      }),
    );
    $("batch-date-kind").value = state.dateKind;
    $("batch-date-kind").closest(".field").hidden = state.sources.date.from === "none";
  }

  // ------------------------------------------------------------- checking

  function setup() {
    return {
      sources: state.sources,
      dateKind: state.dateKind,
      dateOrder: state.dateOrder,
      symbology: page.symbology(),
      stock: page.stock(),
    };
  }

  /** Check every row again. Long lists are checked in slices so the page keeps responding. */
  async function recheck({ first = false } = {}) {
    if (!loaded()) {
      enter();
      return;
    }
    const turn = ++state.checking;
    const rows = dataRows();
    const settings = setup();
    const checked = [];
    let slice = performance.now();
    for (const row of rows) {
      checked.push(checkRow(row, settings));
      if (performance.now() - slice > 40) {
        $("batch-note").textContent = `Checking row ${checked.length.toLocaleString("en-GB")} of ${rows.length.toLocaleString("en-GB")}.`;
        await pause();
        if (turn !== state.checking) return;
        slice = performance.now();
      }
    }
    state.checked = checked;
    if (first) state.current = Math.max(0, checked.findIndex((row) => !row.problems.length));
    state.current = Math.min(state.current, Math.max(0, checked.length - 1));
    forgetFile();
    paint();
    showCurrent();
  }

  // -------------------------------------------------------------- results

  function paint() {
    const good = ready();
    const wrong = bad();
    const labels = good.reduce((sum, row) => sum + row.copies, 0);
    $("tally-ready").textContent = good.length.toLocaleString("en-GB");
    $("tally-bad").textContent = wrong.length.toLocaleString("en-GB");
    $("tally-labels").textContent = labels.toLocaleString("en-GB");
    $("tally-bad-cell").dataset.state = wrong.length ? "bad" : "ok";

    $("problems").hidden = !wrong.length;
    if (wrong.length) {
      $("problems-title").textContent =
        wrong.length === 1 ? "1 row cannot be printed as it is" : `${wrong.length.toLocaleString("en-GB")} rows cannot be printed as they are`;
      $("problems-list").replaceChildren(...wrong.slice(0, state.shownProblems).map(problemItem));
      const hidden = wrong.length - state.shownProblems;
      $("problems-more").hidden = hidden <= 0;
      $("problems-more").textContent = `Show ${plural(hidden, "more row")}`;
      $("skip-label").textContent = `Leave ${wrong.length === 1 ? "this row" : `these ${wrong.length.toLocaleString("en-GB")} rows`} out and print the other ${good.length.toLocaleString("en-GB")}`;
    }

    $("jump").hidden = false;
    $("jump-text").textContent = `${plural(good.length, "row")} ready${wrong.length ? ` and ${wrong.length.toLocaleString("en-GB")} to fix` : ""}.`;
    paintNotices(good);
    paintTable();
    paintExport(good, wrong, labels);
  }

  function problemItem(row) {
    const item = document.createElement("li");
    const button = document.createElement("button");
    button.type = "button";
    button.className = "row-link";
    button.textContent = `Row ${row.number}`;
    button.addEventListener("click", () => select(state.checked.indexOf(row)));
    const words = document.createElement("span");
    words.textContent = `${row.content.product ? `${row.content.product}. ` : ""}${row.problems.join(" ")}`;
    item.append(button, words);
    return item;
  }

  function paintNotices(good) {
    const notices = [];
    const bars = good.map((row) => row.bar).filter(Boolean);
    const advice = bars.length ? barAdvice(page.symbology(), Math.min(...bars)) : "";
    if (advice) notices.push(advice);
    const none = state.checked.filter((row) => !row.problems.length && row.copies === 0);
    if (none.length) notices.push(`${rowNames(none)} ${none.length === 1 ? "asks" : "ask"} for 0 labels, so ${none.length === 1 ? "it is" : "they are"} not printed.`);
    const kinds = new Map();
    for (const row of good) {
      for (const warning of row.warnings) {
        if (!kinds.has(warning)) kinds.set(warning, []);
        kinds.get(warning).push(row);
      }
    }
    for (const [warning, rows] of [...kinds].slice(0, 5)) notices.push(`${rowNames(rows)}: ${warning}`);
    if (kinds.size > 5) notices.push("Other rows have notes as well. Choose a row in the table to read them.");
    $("notices").hidden = !notices.length;
    $("notices-list").replaceChildren(
      ...notices.map((notice) => {
        const item = document.createElement("li");
        item.textContent = notice;
        return item;
      }),
    );
  }

  function rowNames(rows) {
    const numbers = rows.slice(0, 6).map((row) => row.number);
    const more = rows.length - numbers.length;
    if (rows.length === 1) return `Row ${numbers[0]}`;
    if (more) return `Rows ${numbers.join(", ")} and ${more.toLocaleString("en-GB")} more`;
    return `Rows ${numbers.slice(0, -1).join(", ")} and ${numbers.at(-1)}`;
  }

  function paintTable() {
    const only = $("only-bad").checked && bad().length > 0;
    $("only-bad").disabled = !bad().length;
    const rows = state.checked.map((row, index) => [row, index]).filter(([row]) => !only || row.problems.length);
    $("csv-rows").replaceChildren(...rows.slice(0, state.shownRows).map(([row, index]) => tableRow(row, index)));
    $("rows-more").hidden = rows.length <= state.shownRows;
    $("rows-more").textContent = `Show ${plural(Math.min(TABLE_PAGE, rows.length - state.shownRows), "more row")}`;
  }

  function status(row) {
    if (row.problems.length) return $("skip-bad").checked ? ["out", "Left out"] : ["bad", "Fix"];
    return row.copies ? ["ok", "Ready"] : ["none", "None asked"];
  }

  function tableRow(row, index) {
    const line = document.createElement("tr");
    line.classList.toggle("is-active", index === state.current);
    const number = document.createElement("td");
    const button = document.createElement("button");
    button.type = "button";
    button.className = "row-link";
    button.dataset.row = String(index);
    button.textContent = String(row.number);
    button.setAttribute("aria-label", `Show row ${row.number}`);
    number.append(button);
    const [kind, words] = status(row);
    const tagCell = document.createElement("td");
    const tag = document.createElement("span");
    tag.className = "tag";
    tag.dataset.state = kind;
    tag.textContent = words;
    tagCell.append(tag);
    const { product, code, lot, date } = row.content;
    line.append(number, tagCell);
    for (const [value, type] of [[product], [code], [lot], [displayDate(date)], [row.copies.toLocaleString("en-GB"), "count"]]) {
      const cell = document.createElement("td");
      cell.textContent = value || "";
      if (value) cell.title = value;
      if (type) cell.className = type;
      line.append(cell);
    }
    return line;
  }

  // -------------------------------------------------------------- preview

  function select(index) {
    state.current = Math.min(Math.max(0, index), state.checked.length - 1);
    for (const line of $("csv-rows").children) {
      const button = line.querySelector("[data-row]");
      line.classList.toggle("is-active", Number(button.dataset.row) === state.current);
    }
    showCurrent();
  }

  async function showCurrent() {
    const row = state.checked[state.current];
    $("row-nav").hidden = !row;
    if (!row) {
      page.showProblem("There are no rows to print", ["Choose the row with the column names, or load another file."]);
      return;
    }
    $("row-position").textContent = `Row ${row.number} · ${(state.current + 1).toLocaleString("en-GB")} of ${state.checked.length.toLocaleString("en-GB")}`;
    $("row-previous").disabled = state.current === 0;
    $("row-next").disabled = state.current === state.checked.length - 1;
    if (row.problems.length) {
      page.showProblem(`Row ${row.number} has no label yet`, row.problems);
      return;
    }
    const label = buildLabel({ content: row.content, barcode: row.barcode, stock: page.stock() });
    const alt = `Preview of the label for row ${row.number}, ${row.content.product || row.content.code}`;
    const notes = [...row.warnings];
    if (!row.copies) notes.unshift("This row asks for 0 labels, so it is not printed.");
    await page.showLabel(label, alt, notes);
  }

  // --------------------------------------------------------------- export

  function forgetFile() {
    if (state.fileUrl) URL.revokeObjectURL(state.fileUrl);
    state.fileUrl = "";
    $("batch-result").hidden = true;
  }

  function paintExport(good = ready(), wrong = bad(), labels = good.reduce((sum, row) => sum + row.copies, 0)) {
    const { pro } = page.licence;
    const format = FORMATS[page.symbology()];
    const locked = format.pro && !pro;
    const waiting = wrong.length > 0 && !$("skip-bad").checked;
    const tryout = Math.min(free_labels(), good.length);
    const count = pro ? labels : tryout;
    const tooMany = pro && labels > max_pdf_pages();
    const blocked = state.making || !good.length || locked || waiting;
    $("batch-pdf").disabled = blocked || tooMany;
    $("batch-zpl").disabled = blocked;
    const amount = count ? (pro ? plural(count, "label") : `first ${plural(count, "label")}`) : "";
    $("batch-pdf").textContent = `Download PDF${amount ? `, ${amount}` : ""}`;
    $("batch-zpl").textContent = `Download ZPL${amount ? `, ${amount}` : ""}`;
    $("offer").hidden = pro;
    $("offer-title").textContent = labels > tryout ? `Print all ${labels.toLocaleString("en-GB")} labels with Pro` : "Print whole batches with Pro";

    let note = "The PDF has one label on each page, at the size of your label. The ZPL file is one file for a Zebra printer.";
    if (!state.checked.length || state.sources.code.from === "none") note = "Choose the column that has the barcode number.";
    else if (!good.length) note = "No row is ready to print yet.";
    else if (waiting) note = "Fix the rows above in your spreadsheet and load it again, or tick the box to leave them out.";
    else if (locked) note = `${format.name} labels need a Pro licence key. GS1-128, Code 128, QR and Data Matrix are free to try.`;
    else if (tooMany) note = `A PDF holds up to ${max_pdf_pages().toLocaleString("en-GB")} labels. Use the ZPL file for this batch, or split the spreadsheet.`;
    $("batch-note").textContent = note;
  }

  async function make(format) {
    if (state.making) return;
    state.making = true;
    state.stop = false;
    forgetFile();
    paintExport();
    $("batch-progress").hidden = false;
    const { pro, key } = page.licence;
    const rows = pro ? ready() : ready().slice(0, free_labels());
    const stock = page.stock();
    const run = new PrintRun(format, key);
    let failure = "";
    let slice = performance.now();
    try {
      for (const [index, row] of rows.entries()) {
        const label = buildLabel({ content: row.content, barcode: row.barcode, stock });
        try {
          run.add(JSON.stringify(label.doc), pro ? row.copies : 1);
        } catch (error) {
          failure = `Row ${row.number} stopped the file. ${error}`;
          break;
        }
        if (performance.now() - slice > 30 || index + 1 === rows.length) {
          $("batch-bar").value = (index + 1) / rows.length;
          $("batch-count").textContent = `Row ${(index + 1).toLocaleString("en-GB")} of ${rows.length.toLocaleString("en-GB")}`;
          await pause();
          if (state.stop) break;
          slice = performance.now();
        }
      }
      if (!failure && !state.stop) finish(run, format);
      else if (failure) page.toast(failure);
    } catch (error) {
      failure = "The file could not be made. The batch may be too big for this browser, so split the spreadsheet and try again.";
      console.error(error);
    } finally {
      run.free();
      state.making = false;
      $("batch-progress").hidden = true;
      paintExport();
      if (failure) {
        $("batch-result").hidden = false;
        $("batch-result").dataset.state = "bad";
        $("batch-result").textContent = failure;
      }
    }
  }

  function finish(run, format) {
    const labels = run.labels();
    const blob = new Blob([run.finish()], { type: format === "pdf" ? "application/pdf" : "text/plain" });
    const name = `labels-${page.slug(state.fileName.replace(/\.[^.]+$/, ""))}-${labels}.${format}`;
    state.fileUrl = page.save(blob, name);
    const left = $("skip-bad").checked ? bad().length : 0;
    const result = $("batch-result");
    result.hidden = false;
    result.dataset.state = "ok";
    result.replaceChildren(`${name} has ${plural(labels, "label")}.${left ? ` ${plural(left, "row")} left out.` : ""} `);
    if (format === "pdf") {
      const link = document.createElement("a");
      link.href = state.fileUrl;
      link.target = "_blank";
      link.textContent = "Open it to print";
      result.append(link);
    } else result.append("Send it to the printer with the steps below.");
  }

  // --------------------------------------------------------------- wiring

  /** Show the parts that belong to a loaded list, or the ones that ask for a file. */
  function arrange() {
    $("run-empty").hidden = loaded();
    $("run-ready").hidden = !loaded();
    $("rows").hidden = !loaded();
    $("howto").hidden = !loaded();
    $("columns-panel").hidden = !loaded();
    $("row-nav").hidden = !loaded();
    $("offer").hidden = !loaded() || page.licence.pro;
  }

  function enter() {
    arrange();
    if (loaded()) recheck();
    else page.showEmpty();
  }

  function sample() {
    $("csv-error").hidden = true;
    openText(SAMPLE, "sample-products.csv");
  }

  const drop = $("csv-drop");
  const input = $("csv-input");
  input.addEventListener("change", () => open(input.files?.[0]));
  for (const name of ["dragenter", "dragover"]) {
    drop.addEventListener(name, (event) => {
      event.preventDefault();
      drop.classList.add("is-drag");
    });
  }
  for (const name of ["dragleave", "drop"]) {
    drop.addEventListener(name, (event) => {
      event.preventDefault();
      drop.classList.remove("is-drag");
    });
  }
  drop.addEventListener("drop", (event) => open(event.dataTransfer?.files?.[0]));

  $("csv-clear").addEventListener("click", clear);
  $("load-sample-csv").addEventListener("click", sample);
  $("load-sample-paper").addEventListener("click", sample);
  $("save-sample-csv").addEventListener("click", () => {
    // The mark at the start tells Excel the file is UTF-8, so accents survive.
    const url = page.save(new Blob(["\ufeff", SAMPLE], { type: "text/csv" }), "sample-products.csv");
    window.setTimeout(() => URL.revokeObjectURL(url), 1200);
  });
  $("sheet-name").addEventListener("change", (event) => {
    state.sheet = Number(event.target.value);
    $("csv-error").hidden = true;
    startSheet();
  });
  $("header-row").addEventListener("change", (event) => {
    state.header = Number(event.target.value);
    match();
  });
  $("batch-date-kind").addEventListener("change", (event) => {
    state.dateKind = event.target.value;
    recheck();
  });
  $("date-order").addEventListener("change", (event) => {
    state.dateOrder = event.target.value;
    paintMatch();
    recheck();
  });
  $("skip-bad").addEventListener("change", paint);
  $("only-bad").addEventListener("change", () => {
    state.shownRows = TABLE_PAGE;
    paintTable();
  });
  $("problems-more").addEventListener("click", () => {
    state.shownProblems += 50;
    paint();
  });
  $("rows-more").addEventListener("click", () => {
    state.shownRows += TABLE_PAGE;
    paintTable();
  });
  $("csv-rows").addEventListener("click", (event) => {
    const button = event.target.closest("tr")?.querySelector("[data-row]");
    if (button) select(Number(button.dataset.row));
  });
  $("row-previous").addEventListener("click", () => select(state.current - 1));
  $("row-next").addEventListener("click", () => select(state.current + 1));
  $("row-open").addEventListener("click", () => page.openSingle(state.checked[state.current].content));
  $("batch-pdf").addEventListener("click", () => make("pdf"));
  $("batch-zpl").addEventListener("click", () => make("zpl"));
  $("batch-stop").addEventListener("click", () => {
    state.stop = true;
  });

  return {
    enter,
    recheck,
    licenceChanged() {
      if (loaded()) paintExport();
    },
  };
}
