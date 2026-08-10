#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

fn model_with_span() -> crate::model::Model<'static> {
    // Sheets in tab order: Sheet1, Acct1, Acct2, Acct3
    let mut model = new_empty_model();
    model.add_sheet("Acct1").unwrap();
    model.add_sheet("Acct2").unwrap();
    model.add_sheet("Acct3").unwrap();
    model._set("Acct1!A1", "1");
    model._set("Acct2!A1", "2");
    model._set("Acct3!A1", "3");
    model._set("Acct1!A2", "10");
    model._set("Acct2!A2", "20");
    model._set("Acct3!A2", "30");
    model
}

#[test]
fn test_3d_sum_single_cell_span() {
    let mut model = model_with_span();
    model._set("Sheet1!B1", "=SUM(Acct1:Acct3!A1)");
    model._set("Sheet1!B2", "=SUM(Acct1:Acct2!A1)");
    model._set("Sheet1!B3", "=SUM(Acct1:Acct3!A1:A2)");
    model.evaluate();
    assert_eq!(model._get_text("Sheet1!B1"), "6");
    assert_eq!(model._get_text("Sheet1!B2"), "3");
    assert_eq!(model._get_text("Sheet1!B3"), "66");
}

#[test]
fn test_3d_quoted_span() {
    let mut model = new_empty_model();
    model.add_sheet("Acct 1").unwrap();
    model.add_sheet("Acct 2").unwrap();
    model._set("Acct 1!A1", "4");
    model._set("Acct 2!A1", "5");
    model._set("Sheet1!B1", "='Acct 1:Acct 2'!A1+1");
    model._set("Sheet1!B2", "=SUM('Acct 1:Acct 2'!A1)");
    model.evaluate();
    assert_eq!(model._get_text("Sheet1!B2"), "9");
    // formula round-trips with the span quoted as a single unit
    assert_eq!(model._get_formula("Sheet1!B2"), "=SUM('Acct 1:Acct 2'!A1)");
}

#[test]
fn test_3d_span_aggregators() {
    let mut model = model_with_span();
    model._set("Sheet1!B1", "=AVERAGE(Acct1:Acct3!A1)");
    model._set("Sheet1!B2", "=MAX(Acct1:Acct3!A1)");
    model._set("Sheet1!B3", "=MIN(Acct1:Acct3!A1)");
    model._set("Sheet1!B4", "=COUNT(Acct1:Acct3!A1)");
    model._set("Sheet1!B5", "=COUNTA(Acct1:Acct3!A1)");
    model._set("Sheet1!B6", "=PRODUCT(Acct1:Acct3!A1)");
    model._set("Sheet1!B7", "=MEDIAN(Acct1:Acct3!A1)");
    model._set("Sheet1!B8", "=LARGE(Acct1:Acct3!A1,1)");
    model._set("Sheet1!B9", "=SMALL(Acct1:Acct3!A1,1)");
    model._set("Sheet1!B10", "=STDEV(Acct1:Acct3!A1)");
    model._set("Sheet1!B11", "=SUBTOTAL(9,Acct1:Acct3!A1)");
    model.evaluate();
    assert_eq!(model._get_text("Sheet1!B1"), "2");
    assert_eq!(model._get_text("Sheet1!B2"), "3");
    assert_eq!(model._get_text("Sheet1!B3"), "1");
    assert_eq!(model._get_text("Sheet1!B4"), "3");
    assert_eq!(model._get_text("Sheet1!B5"), "3");
    assert_eq!(model._get_text("Sheet1!B6"), "6");
    assert_eq!(model._get_text("Sheet1!B7"), "2");
    assert_eq!(model._get_text("Sheet1!B8"), "3");
    assert_eq!(model._get_text("Sheet1!B9"), "1");
    assert_eq!(model._get_text("Sheet1!B10"), "1");
    assert_eq!(model._get_text("Sheet1!B11"), "6");
}

#[test]
fn test_3d_span_reversed_is_normalized() {
    let mut model = model_with_span();
    model._set("Sheet1!B1", "=SUM(Acct3:Acct1!A1)");
    model.evaluate();
    assert_eq!(model._get_text("Sheet1!B1"), "6");
}

#[test]
fn test_3d_span_unknown_sheet_errors() {
    let mut model = model_with_span();
    model._set("Sheet1!B1", "=SUM(Acct1:NoSuch!A1)");
    model.evaluate();
    let result = model._get_text("Sheet1!B1");
    assert!(result.starts_with('#'), "expected an error, got {result}");
}

#[test]
fn test_3d_bare_reference() {
    let mut model = model_with_span();
    // single cell: first sheet of the span
    model._set("Sheet1!B1", "=Acct1:Acct3!A1");
    // multi cell: cannot be materialized in a cell
    model._set("Sheet1!B2", "=Acct1:Acct3!A1:A2");
    model._set("Sheet1!B3", "=-SUM(Acct1:Acct3!A1)*2");
    model.evaluate();
    assert_eq!(model._get_text("Sheet1!B1"), "1");
    assert_eq!(model._get_text("Sheet1!B2"), "#VALUE!");
    assert_eq!(model._get_text("Sheet1!B3"), "-12");
}

#[test]
fn test_3d_formula_round_trip() {
    let mut model = model_with_span();
    model._set("Sheet1!B1", "=SUM(Acct1:Acct3!A1)");
    model._set("Sheet1!B2", "=SUM(Acct1:Acct3!$A$1:B2)");
    model.evaluate();
    assert_eq!(model._get_formula("Sheet1!B1"), "=SUM(Acct1:Acct3!A1)");
    assert_eq!(model._get_formula("Sheet1!B2"), "=SUM(Acct1:Acct3!$A$1:B2)");
}
