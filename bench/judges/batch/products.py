#!/usr/bin/env python3
"""The product list J9 prints labels from, and what should come out of it.

`products.xlsx` is this list as a small food producer would keep it: a title above the column names,
barcode numbers Excel has stored as numbers, real Excel dates, a column for how many cases there
are, a second sheet that has nothing to do with labels, and rows with the mistakes people make.
Write it again with `uv run --with openpyxl bench/judges/batch/products.py`.

The barcode numbers use 950 11015, which GS1 keeps for examples.
"""

import datetime
from pathlib import Path

WORKBOOK = Path(__file__).with_name("products.xlsx")
FIRST_ROW = 4
HEADERS = ["Product", "Pack", "Unit barcode", "Case GTIN", "Lot no.", "Best before end", "Cases", "Customer"]


def check_digit(body):
    total = sum(int(digit) * (3 if index % 2 == 0 else 1) for index, digit in enumerate(reversed(body)))
    return str(-total % 10)


def gtin(number, indicator="0"):
    body = f"{indicator}950110153{number:03d}"
    return body + check_digit(body)


def day(year, month, date):
    return datetime.date(year, month, date)


# name, pack, number, lot, best before, cases, customer
LIST = [
    ("Bramble Jam", "340 g x 6", 101, "L27014", day(2028, 3, 31), 4, "Farm shop"),
    ("Raspberry Jam", "340 g x 6", 102, "L27015", day(2028, 3, 31), 4, "Farm shop"),
    ("Strawberry & Rhubarb Jam", "340 g x 6", 103, "L27016", day(2028, 4, 30), 3, "Farm shop"),
    ("Seville Orange Marmalade, thick cut", "340 g x 6", 104, "L27017", day(2028, 4, 30), 2, "Depot 4"),
    ("Lemon Curd", "310 g x 6", 105, "L27018", day(2027, 11, 30), 2, "Depot 4"),
    ("Oat Biscuits", "180 g x 12", 106, "B-1182", day(2027, 9, 15), 6, "Depot 4"),
    ("Ginger Biscuits", "180 g x 12", 107, "B-1183", day(2027, 9, 15), 6, "Depot 4"),
    ("Cheese & Chive Crackers", "150 g x 12", 108, "B-1184", day(2027, 9, 30), 3, "Depot 4"),
    ("Tomato Chutney", "290 g x 6", 109, "C 0915", day(2028, 8, 31), 3, "Depot 4"),
    ("Apple & Cider Chutney", "290 g x 6", 110, "C0916", day(2028, 8, 31), 3, "Farm shop"),
    ("Spiced Pear Chutney", "290 g x 6", 111, "C0917", day(2028, 8, 31), 1, "Farm shop"),
    ("Crème Fraîche Dressing", "250 ml x 8", 112, "D221", day(2027, 6, 14), 2, "Depot 2"),
    ("Honey Mustard Dressing", "250 ml x 8", 113, "D222", day(2027, 6, 14), 2, "Depot 2"),
    ("Beetroot Dressing", "250 ml x 8", 114, "D223", None, 2, "Depot 2"),
    ("Granola", "500 g x 6", 115, "G07", day(2027, 10, 31), 0, "Farm shop"),
    ("Maple Granola with Pecans and Toasted Coconut", "500 g x 6", 116, "G08", day(2027, 10, 31), 2, "Farm shop"),
    ("Porridge Oats", "1 kg x 6", 117, "G09", day(2028, 1, 31), 5, "Depot 2"),
    ("Pickled Onions", "440 g x 6", 118, "P/27/031", day(2028, 9, 30), 2, "Depot 2"),
    ("Pickled Beetroot", "440 g x 6", 119, day(2027, 3, 7), day(2028, 9, 30), 2, "Depot 2"),
    ("Piccalilli", "290 g x 6", 120, "P/27/033", day(2028, 9, 30), 1, "Depot 2"),
    ("Mint Sauce", "190 g x 12", 121, "S-441.2", day(2028, 2, 29), 2, "Depot 2"),
    ("Horseradish Sauce", "190 g x 12", 122, "S-442.1", day(2027, 12, 31), 2, "Depot 2"),
    ("Tartare Sauce", "190 g x 12", 123, "S-443.1", day(2027, 12, 31), 1, "Depot 4"),
    ("Smoked Chilli Ketchup", "300 ml x 8", 124, "K110", day(2028, 5, 31), 3, "Depot 4"),
    ("Brown Sauce", "300 ml x 8", 125, "K111", day(2028, 5, 31), 3, "Depot 4"),
    ("Gift Hamper, large", "1 x 4", 126, "H2027-01", day(2027, 6, 14), 1, "Farm shop"),
]

# What is wrong with each bad row, and words the page has to use about it.
BAD = {
    109: "a space",
    113: "last digit should be",
    114: "no best before date",
    119: "into a date",
    123: "has 11 digits",
}


def case_number(number):
    """The cell for a case: mostly a number without its leading zero, as Excel leaves it."""
    code = gtin(number)
    if number == 113:  # two digits swapped
        return int(code[1:-3] + code[-2] + code[-3] + code[-1])
    if number == 123:  # digits missing
        return int(code[1:-2])
    if number in (106, 107, 108):  # typed as text, one with spaces
        return code if number != 107 else f"{code[:1]} {code[1:8]} {code[8:]}"
    return int(code)


def expected():
    """`(row number, copies, {ai: value})` for each row that should print."""
    out = []
    for index, (_, _, number, lot, date, cases, _) in enumerate(LIST):
        if number in BAD or not cases:
            continue
        out.append(
            (FIRST_ROW + index, cases, {"01": gtin(number), "15": date.strftime("%y%m%d"), "10": lot})
        )
    return out


def bad_rows():
    return {FIRST_ROW + index: BAD[item[2]] for index, item in enumerate(LIST) if item[2] in BAD}


def write():
    from openpyxl import Workbook
    from openpyxl.styles import Font

    book = Workbook()
    notes = book.active
    notes.title = "Notes"
    notes.append(["Ask Jo before changing pack sizes"])
    notes.append(["New prices from 1 February"])
    sheet = book.create_sheet("Case labels")
    sheet["A1"] = "Hollin Farm Kitchen: cases to label, week 1"
    sheet["A1"].font = Font(bold=True, size=14)
    for column, header in enumerate(HEADERS, 1):
        sheet.cell(FIRST_ROW - 1, column, header).font = Font(bold=True)
    for index, (name, pack, number, lot, date, cases, customer) in enumerate(LIST):
        row = FIRST_ROW + index
        unit = "9501101" + f"9{number:03d}"[:5].rjust(5, "0")
        values = [name, pack, int(unit + check_digit(unit)), case_number(number), lot, date, cases, customer]
        for column, value in enumerate(values, 1):
            cell = sheet.cell(row, column, value)
            if column in (3, 4):
                cell.number_format = "0"
            if isinstance(value, datetime.date):
                cell.number_format = "dd/mm/yyyy"
    for column, width in zip("ABCDEFGH", (44, 14, 16, 18, 12, 16, 8, 14)):
        sheet.column_dimensions[column].width = width
    book.save(WORKBOOK)


if __name__ == "__main__":
    write()
    print(f"{WORKBOOK}: {len(LIST)} rows, {len(expected())} to print, {sum(copies for _, copies, _ in expected())} labels")
