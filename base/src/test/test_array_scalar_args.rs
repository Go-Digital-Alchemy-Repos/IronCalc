#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

fn base_model() -> crate::model::Model<'static> {
    let mut model = new_empty_model();
    model._set("A1", "10");
    model._set("B1", "20");
    model._set("C1", "30");
    model
}

// 7a: unary operators over array results
#[test]
fn test_unary_over_arrays() {
    let mut model = base_model();
    model._set("E1", "=-CHOOSECOLS(A1:C1,1)");
    model._set("E2", "=CHOOSECOLS(A1:C1,1)%");
    model._set("E3", "=SUM(-CHOOSECOLS(A1:C1,{1,2}))");
    model._set("E4", "=-CHOOSECOLS(A1:C1,1)*SUM(A1:C1)");
    model._set("E5", "=ROUND(-CHOOSECOLS(A1:C1,1),0)");
    model._set("E6", "=SUM({1,2,3}%)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "-10");
    assert_eq!(model._get_text("E2"), "0.1");
    assert_eq!(model._get_text("E3"), "-30");
    assert_eq!(model._get_text("E4"), "-600");
    assert_eq!(model._get_text("E5"), "-10");
    assert_eq!(model._get_text("E6"), "0.06");
}

#[test]
fn test_unary_array_preserves_error_elements() {
    let mut model = base_model();
    model._set("A2", "=1/0");
    model._set("E1", "=SUM(-A1:A2)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "#DIV/0!");
}

// 7b: two-argument numeric functions over arrays
#[test]
fn test_two_arg_numeric_functions_over_arrays() {
    let mut model = base_model();
    model._set("E1", "=ROUND(CHOOSECOLS(A1:C1,1),0)");
    model._set("E2", "=SUM(ROUND({1.444;2.555},1))");
    model._set("E3", "=SUM(POWER({2;3},2))");
    model._set("E4", "=SUM(MOD({5;7},3))");
    model._set("E5", "=SUM(TRUNC({1.7;2.9}))");
    model._set("E6", "=SUM(MROUND({7;13},5))");
    model._set("E7", "=SUM(CEILING({1.2;2.3},1))");
    model._set("E8", "=SUM(FLOOR({1.8;2.9},1))");
    model._set("E9", "=SUM(QUOTIENT({10;20},3))");
    model._set("E10", "=SUM(LOG({10;100}))");
    model._set("E11", "=SUM(ROUNDUP({1.1;2.1},0))");
    model._set("E12", "=SUM(ROUNDDOWN({1.9;2.9},0))");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "10");
    assert_eq!(model._get_text("E2"), "4"); // 1.4 + 2.6
    assert_eq!(model._get_text("E3"), "13"); // 4 + 9
    assert_eq!(model._get_text("E4"), "3"); // 2 + 1
    assert_eq!(model._get_text("E5"), "3"); // 1 + 2
    assert_eq!(model._get_text("E6"), "20"); // 5 + 15
    assert_eq!(model._get_text("E7"), "5"); // 2 + 3
    assert_eq!(model._get_text("E8"), "3"); // 1 + 2
    assert_eq!(model._get_text("E9"), "9"); // 3 + 6
    assert_eq!(model._get_text("E10"), "3"); // 1 + 2
    assert_eq!(model._get_text("E11"), "5"); // 2 + 3
    assert_eq!(model._get_text("E12"), "3"); // 1 + 2
}

#[test]
fn test_broadcast_shape_rules() {
    let mut model = base_model();
    // 1x1 broadcasts against any shape
    model._set("E1", "=SUM(ROUND({1.44,2.55},{1}))");
    // equal shapes element-wise
    model._set("E2", "=SUM(ROUND({1.44,2.55},{1,0}))");
    // mismatched shapes pad with #N/A
    model._set("E3", "=INDEX({1,2}+{1,2,3},1,3)");
    model._set("E4", "=INDEX({1,2}+{1,2,3},1,1)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "4"); // 1.4 + 2.6
    assert_eq!(model._get_text("E2"), "4.4"); // 1.4 + 3
    assert_eq!(model._get_text("E3"), "#N/A");
    assert_eq!(model._get_text("E4"), "2");
}

#[test]
fn test_choosecols_array_index_arg() {
    let mut model = base_model();
    model._set("E1", "=SUM(CHOOSECOLS(A1:C1,{1,2}))");
    model._set("E2", "=SUM(CHOOSECOLS(A1:C1,{1,2})*2)");
    model._set("E3", "=SUM(CHOOSEROWS(A1:C1,1))");
    model._set("E4", "=SUM(-CHOOSECOLS(A1:C1,{1,3}))");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "30");
    assert_eq!(model._get_text("E2"), "60");
    assert_eq!(model._get_text("E3"), "60");
    assert_eq!(model._get_text("E4"), "-40");
}

// 7c: scalar-index arguments unwrap 1x1 arrays; larger arrays are #VALUE!
#[test]
fn test_scalar_index_args_unwrap_1x1() {
    let mut model = base_model();
    model._set("E1", "=INDEX(A1:C1,1,CHOOSECOLS(A1:C1,1)/10)");
    model._set("E2", "=OFFSET(A1,0,CHOOSECOLS({1},1))");
    model._set("E3", "=LARGE(A1:C1,CHOOSECOLS({2},1))");
    model._set("E4", "=SMALL(A1:C1,CHOOSECOLS({2},1))");
    model._set("E5", "=REPT(\"x\",CHOOSECOLS({3},1))");
    model._set("E6", "=EDATE(45000,CHOOSECOLS({1},1))");
    model._set("F6", "=EDATE(45000,1)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "10");
    assert_eq!(model._get_text("E2"), "20");
    assert_eq!(model._get_text("E3"), "20");
    assert_eq!(model._get_text("E4"), "20");
    assert_eq!(model._get_text("E5"), "xxx");
    assert_eq!(model._get_text("E6"), model._get_text("F6"));
}

#[test]
fn test_scalar_index_args_reject_larger_arrays() {
    let mut model = base_model();
    model._set("E1", "=INDEX(A1:C1,1,{1,2})");
    model._set("E2", "=LARGE(A1:C1,{1,2})");
    model._set("E3", "=REPT(\"x\",{2,3})");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "#VALUE!");
    assert_eq!(model._get_text("E2"), "#VALUE!");
    assert_eq!(model._get_text("E3"), "#VALUE!");
}

// 7d: MATCH/VLOOKUP unwrap a 1x1 array lookup_value
#[test]
fn test_match_vlookup_array_lookup_value() {
    let mut model = base_model();
    model._set("A3", "10");
    model._set("B3", "x");
    model._set("A4", "20");
    model._set("B4", "y");
    model._set("E1", "=MATCH(CHOOSECOLS(A1:C1,1),A1:C1,0)");
    model._set("E2", "=VLOOKUP(CHOOSECOLS(A1:C1,1),A3:B4,2,FALSE)");
    model._set("E3", "=HLOOKUP(CHOOSECOLS(A1:C1,1),A1:C1,1,FALSE)");
    model._set("E4", "=LOOKUP(CHOOSECOLS(A1:C1,1),A3:A4,B3:B4)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "1");
    assert_eq!(model._get_text("E2"), "x");
    assert_eq!(model._get_text("E3"), "10");
    assert_eq!(model._get_text("E4"), "x");
}

// A lookup_value that is a larger array cannot be collapsed in our scalar
// cell architecture; we return #VALUE! (Excel legacy implicit intersection
// would pick the positional element; CSE would spill one result per element).
#[test]
fn test_match_vlookup_multi_element_lookup_value() {
    let mut model = base_model();
    model._set("E1", "=MATCH(CHOOSECOLS(A1:C1,{1,2}),A1:C1,0)");
    model._set("E2", "=VLOOKUP({10,20},A1:C1,1,FALSE)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "#VALUE!");
    assert_eq!(model._get_text("E2"), "#VALUE!");
}
