//! `#[derive(Record)]` used from outside `lumen-core`, as other crates will use it.
use lumen_core::Record;
use lumen_core::record::write_csv;

#[derive(Record)]
struct Visit<'a, T: std::fmt::Display> {
    #[record(rename = "where")]
    place: &'a str,
    count: T,
    #[record(skip)]
    _private: (),
}

#[test]
fn a_generic_struct_with_a_lifetime_is_a_record() {
    let visits = [
        Visit {
            place: "harbour",
            count: 3,
            _private: (),
        },
        Visit {
            place: "mill, north",
            count: 1,
            _private: (),
        },
    ];
    assert_eq!(Visit::<u32>::COLUMNS, ["where", "count"]);
    let mut out = Vec::new();
    write_csv(&visits, &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "where,count\nharbour,3\n\"mill, north\",1\n"
    );
}

#[test]
fn derive_errors_are_reported_where_they_are() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*.rs");
}
