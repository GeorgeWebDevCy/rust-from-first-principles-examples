#[test]
fn chapter_7_programs_are_rejected() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*.rs");
}

/// Exercise 1: the signatures that need no annotations.
#[test]
fn chapter_7_exercise_1_programs_compile() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/pass/*.rs");
}
