use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch29-frames"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "raw: 13 rows; column types:
  station: str
  date: str
  height_m: str
  water_temp_c: f64
cleaned: 9 rows
shape: (9, 4)
┌─────────────┬────────────┬──────────┬──────────────┐
│ station     ┆ date       ┆ height_m ┆ water_temp_c │
│ ---         ┆ ---        ┆ ---      ┆ ---          │
│ str         ┆ date       ┆ f64      ┆ f64          │
╞═════════════╪════════════╪══════════╪══════════════╡
│ north quay  ┆ 2026-03-01 ┆ 4.21     ┆ 9.5          │
│ north quay  ┆ 2026-03-02 ┆ 4.35     ┆ 9.8          │
│ north quay  ┆ 2026-03-04 ┆ 4.48     ┆ null         │
│ lighthouse  ┆ 2026-03-01 ┆ 5.12     ┆ 8.9          │
│ lighthouse  ┆ 2026-03-02 ┆ 5.3      ┆ 9.0          │
│ lighthouse  ┆ 2026-03-04 ┆ 5.21     ┆ 9.1          │
│ river mouth ┆ 2026-03-01 ┆ 3.02     ┆ 10.4         │
│ river mouth ┆ 2026-03-03 ┆ 3.18     ┆ 10.9         │
│ river mouth ┆ 2026-03-04 ┆ 3.11     ┆ 11.0         │
└─────────────┴────────────┴──────────┴──────────────┘
shape: (3, 7)
┌─────────────┬──────────┬──────────┬───────┬─────────────┬──────────┬────────┐
│ station     ┆ readings ┆ mean_m   ┆ max_m ┆ mean_temp_c ┆ region   ┆ opened │
│ ---         ┆ ---      ┆ ---      ┆ ---   ┆ ---         ┆ ---      ┆ ---    │
│ str         ┆ u32      ┆ f64      ┆ f64   ┆ f64         ┆ str      ┆ i64    │
╞═════════════╪══════════╪══════════╪═══════╪═════════════╪══════════╪════════╡
│ lighthouse  ┆ 3        ┆ 5.21     ┆ 5.3   ┆ 9.0         ┆ Headland ┆ 1872   │
│ north quay  ┆ 3        ┆ 4.346667 ┆ 4.48  ┆ 9.65        ┆ Harbour  ┆ 1898   │
│ river mouth ┆ 3        ┆ 3.103333 ┆ 3.18  ┆ 10.766667   ┆ Estuary  ┆ 1931   │
└─────────────┴──────────┴──────────┴───────┴─────────────┴──────────┴────────┘
read back from Parquet: true
";
