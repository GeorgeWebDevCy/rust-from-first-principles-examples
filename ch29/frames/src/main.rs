//! Polars: read a messy CSV file, clean it, summarise it by group, join it with
//! another table, and save it as Parquet.
use std::fs::File;

use polars::prelude::*;

const READINGS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/readings.csv");
const STATIONS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/stations.csv");

fn read_csv(path: &str) -> PolarsResult<DataFrame> {
    CsvReadOptions::default()
        .with_has_header(true)
        .try_into_reader_with_file_path(Some(path.into()))?
        .finish()
}

fn main() -> PolarsResult<()> {
    let raw = read_csv(READINGS)?;
    println!("raw: {} rows; column types:", raw.height());
    for field in raw.schema().iter_fields() {
        println!("  {}: {}", field.name(), field.dtype());
    }

    // A lazy query: Polars plans the whole pipeline before running any of it.
    let cleaned = raw
        .lazy()
        .with_columns([
            // "North Quay" and "north quay " (with a space) are one station.
            col("station")
                .str()
                .strip_chars(lit(NULL))
                .str()
                .to_lowercase(),
            // "n/a" can't be a number. `cast` turns what doesn't convert into a null;
            // `strict_cast` would fail the whole query instead.
            col("height_m").cast(DataType::Float64),
            col("date").str().to_date(StrptimeOptions::default()),
        ])
        .filter(col("height_m").is_not_null())
        // No tide here reaches 15 m: 53.0 is a typing mistake, not a reading.
        .filter(col("height_m").lt(lit(15.0)))
        .unique_stable(None, UniqueKeepStrategy::First)
        .collect()?;
    println!("cleaned: {} rows\n{cleaned}", cleaned.height());

    let summary = cleaned
        .clone()
        .lazy()
        .group_by([col("station")])
        .agg([
            len().alias("readings"),
            col("height_m").mean().alias("mean_m"),
            col("height_m").max().alias("max_m"),
            col("water_temp_c").mean().alias("mean_temp_c"),
        ])
        .join(
            read_csv(STATIONS)?.lazy(),
            [col("station")],
            [col("station")],
            JoinArgs::new(JoinType::Left),
        )
        .sort(["station"], SortMultipleOptions::default())
        .collect()?;
    println!("{summary}");

    // Parquet keeps the column types, compresses the data, and reads back fast.
    let path = std::env::temp_dir().join("ch29-readings.parquet");
    let mut to_save = cleaned.clone();
    ParquetWriter::new(File::create(&path)?).finish(&mut to_save)?;
    let loaded = ParquetReader::new(File::open(&path)?).finish()?;
    std::fs::remove_file(&path)?;
    println!(
        "read back from Parquet: {}",
        loaded.equals_missing(&cleaned)
    );
    Ok(())
}
