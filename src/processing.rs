use std::fmt::Display;

use crate::io::{CATEGORY_COLUMN_NAME, CODE_COLUMN_NAME};
use anyhow::Result;
use polars::prelude::*;

static ALARM_CODE_SUFFIX: [&str; 7] = ["NOTFNA", "NOTF", r"MANV\d*", "-NF", "Y", "BAB", "X"];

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
        .group_by([col(CATEGORY_COLUMN_NAME)])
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
        .filter(col(CATEGORY_COLUMN_NAME).eq(lit(category.to_string())))
        .with_columns([col(CODE_COLUMN_NAME).str().replace_all(
            lit(suffix_pattern),
            lit(""),
            false,
        )])
        .group_by([col(CODE_COLUMN_NAME)])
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
