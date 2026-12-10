#[test]
fn chapter_6_programs_are_rejected() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*.rs");
}

/// Exercise 1's fragments that do compile.
#[test]
fn chapter_6_exercise_1_programs_compile() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/pass/*.rs");
}
