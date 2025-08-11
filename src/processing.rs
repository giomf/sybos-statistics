use polars::prelude::*;

use crate::io::CATEGORY_COLUMN_NAME;

pub fn category(df: DataFrame) -> DataFrame {
    let total_count = df.height();
    df.lazy()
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
        .collect()
        .unwrap()
}
