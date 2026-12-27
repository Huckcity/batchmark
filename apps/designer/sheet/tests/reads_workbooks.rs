//! The same product list saved three ways must read back the same.

use batchmark_designer_sheet::{read, Kind, SheetError};

fn check(bytes: &[u8]) {
    let sheets = read(bytes).expect("a readable workbook");
    assert_eq!(sheets.len(), 1, "the empty Notes sheet is left out");
    let sheet = &sheets[0];
    assert_eq!(sheet.name, "Products");
    let numbers: Vec<usize> = sheet.rows.iter().map(|row| row.number).collect();
    assert_eq!(
        numbers,
        [1, 3, 4, 5, 7],
        "row numbers match the spreadsheet"
    );

    let jam = &sheet.rows[2].cells;
    assert_eq!(jam[0].text, "Bramble jam 340 g x 6");
    assert_eq!(
        (jam[1].kind, jam[1].text.as_str()),
        (Kind::Number, "5012345678900")
    );
    assert_eq!(
        (jam[2].kind, jam[2].text.as_str()),
        (Kind::Date, "2027-03-31")
    );
    assert_eq!(jam[4].text, "2");

    let dip = &sheet.rows[3].cells;
    assert_eq!(dip[0].text, "Crème fraîche & chive dip");
    assert_eq!(
        (dip[1].kind, dip[1].text.as_str()),
        (Kind::Text, "05012345678900")
    );
    assert_eq!(dip[2].text, "2027-04-01");
    assert_eq!(dip[3].text, "2702");
    assert_eq!(dip[4].text, "1.5");

    let biscuits = &sheet.rows[4].cells;
    assert_eq!(biscuits[1].kind, Kind::Error);
    assert_eq!(
        (biscuits[2].kind, biscuits[2].text.as_str()),
        (Kind::Text, "31/03/2027")
    );
    assert_eq!(biscuits[3].text, "0043");
}

#[test]
fn reads_xlsx() {
    check(include_bytes!("products.xlsx"));
}

#[test]
fn reads_xls() {
    check(include_bytes!("products.xls"));
}

#[test]
fn reads_ods() {
    check(include_bytes!("products.ods"));
}

#[test]
fn explains_a_file_that_is_not_a_workbook() {
    assert!(matches!(
        read(b"not a workbook"),
        Err(SheetError::Unreadable)
    ));
}
