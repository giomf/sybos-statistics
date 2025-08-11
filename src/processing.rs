use std::fmt::Display;

use crate::io::{
    ARRIVED_COLUMN, CATEGORY_COLUMN, CODE_COLUMN, END_COLUMN, OUT_COLUMN, START_COLUMN,
};
use anyhow::Result;
use polars::prelude::*;

static ALARM_CODE_SUFFIX: [&str; 7] = ["NOTFNA", "NOTF", r"MANV\d*", "-NF", "Y", "BAB", "X"];
const MICROSECOND_TO_SECONDS_FACTOR: f64 = 1_000_000.0;
const MICROSECOND_TO_MINUTES_FACTOR: f64 = MICROSECOND_TO_SECONDS_FACTOR * 60.0;
const MICROSECOND_TO_HOUR_FACTOR: f64 = MICROSECOND_TO_MINUTES_FACTOR * 60.0;
pub const DURATION_START_ARRIVED_END_COLUMN: &str = "duration_start_arrived_end";
pub const DURATION_START_END_COLUMN: &str = "duration_start_end";
pub const DURATION_START_OUT_COLUMN: &str = "duration_start_out";
pub const DURATION_START_ARRIVED_COLUMN: &str = "duration_start_arrived";

pub enum Category {
    Fire,
    TechnicalAid,
    _FirstAid,
}

impl Display for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Category::Fire => write!(f, "Brand Einsatz"),
            Category::TechnicalAid => write!(f, "Technischer Einsatz"),
            Category::_FirstAid => write!(f, "Erstversorung"),
        }
    }
}

pub fn category(df: DataFrame) -> Result<DataFrame> {
    let total_count = df.height();
    Ok(df
        .lazy()
        .group_by([col(CATEGORY_COLUMN)])
        .agg([len().alias("count")])
        .with_columns([
            (col("count").cast(DataType::Float64) / lit(total_count as f64) * lit(100.0))
                .alias("percentage"),
        ])
        .sort(
            ["count"],
            SortMultipleOptions::default().with_order_descending(true),
        )
        .collect()?)
}

pub fn category_detail(df: DataFrame, category: Category) -> Result<DataFrame> {
    let suffix_pattern = format!(r"({})$", ALARM_CODE_SUFFIX.join("|"));
    Ok(df
        .lazy()
        .filter(col(CATEGORY_COLUMN).eq(lit(category.to_string())))
        .with_columns([col(CODE_COLUMN)
            .str()
            .replace_all(lit(suffix_pattern), lit(""), false)])
        .group_by([col(CODE_COLUMN)])
        .agg([len().alias("count")])
        .with_columns([
            (col("count").cast(DataType::Float64) / col("count").sum() * lit(100.0))
                .alias("percentage"),
        ])
        .sort(
            ["count"],
            SortMultipleOptions::default().with_order_descending(true),
        )
        .collect()?)
}

pub fn duration_start_end(df: DataFrame) -> Result<DataFrame> {
    Ok(df
        .lazy()
        .select([
            ((col(END_COLUMN) - col(START_COLUMN)).cast(DataType::Float64)
                / lit(MICROSECOND_TO_HOUR_FACTOR))
            .alias(DURATION_START_END_COLUMN),
        ])
        .collect()?)
}

pub fn duration_start_arrived_end(df: DataFrame) -> Result<DataFrame> {
    Ok(df
        .lazy()
        .filter(col(ARRIVED_COLUMN).is_not_null())
        .select([
            ((col(END_COLUMN) - col(START_COLUMN)).cast(DataType::Float64)
                / lit(MICROSECOND_TO_HOUR_FACTOR))
            .alias(DURATION_START_ARRIVED_END_COLUMN),
        ])
        .collect()?)
}

pub fn duration_start_out(df: DataFrame) -> Result<DataFrame> {
    Ok(df
        .lazy()
        .filter(col(OUT_COLUMN).is_not_null())
        .select([
            ((col(OUT_COLUMN) - col(START_COLUMN)).cast(DataType::Float64)
                / lit(MICROSECOND_TO_MINUTES_FACTOR))
            .alias(DURATION_START_OUT_COLUMN),
        ])
        .collect()?)
}

pub fn duration_start_arrived(df: DataFrame) -> Result<DataFrame> {
    Ok(df
        .lazy()
        .filter(col(ARRIVED_COLUMN).is_not_null())
        .select([
            ((col(ARRIVED_COLUMN) - col(START_COLUMN)).cast(DataType::Float64)
                / lit(MICROSECOND_TO_MINUTES_FACTOR))
            .alias(DURATION_START_ARRIVED_COLUMN),
        ])
        .collect()?)
}
