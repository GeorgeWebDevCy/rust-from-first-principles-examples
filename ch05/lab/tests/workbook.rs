//! Each question is a prediction: `pass` means "compiles and runs", `compile_fail`
//! means "the compiler rejects it". A wrong prediction makes this test fail.
#[test]
fn ownership_workbook() {
    let t = trybuild::TestCases::new();
    t.pass("tests/workbook/q01.rs");
    t.pass("tests/workbook/q02.rs");
    t.pass("tests/workbook/q03.rs");
    t.pass("tests/workbook/q04.rs");
    t.compile_fail("tests/workbook/q05.rs");
    t.pass("tests/workbook/q06.rs");
    t.compile_fail("tests/workbook/q07.rs");
    t.pass("tests/workbook/q08.rs");
    t.compile_fail("tests/workbook/q09.rs");
    t.pass("tests/workbook/q10.rs");
    t.compile_fail("tests/workbook/q11.rs");
    t.pass("tests/workbook/q12.rs");
}
