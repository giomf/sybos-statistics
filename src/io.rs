use calamine::{Data, DataType, Range, Reader, Xlsx, open_workbook};
use polars::prelude::*;
use std::path::Path;

pub const CATEGORY_COLUMN: &str = "Kategorie";
pub const CODE_COLUMN: &str = "Erst-Alarmstichwort";
pub const START_COLUMN: &str = "Erst-Alarmierung";
pub const END_COLUMN: &str = "Ende";
pub const ARRIVED_COLUMN: &str = "Am Einsatzort";
pub const OUT_COLUMN: &str = "Ausfahrt";

pub fn read_excel(path: &Path) -> DataFrame {
    let mut excel: Xlsx<_> = open_workbook(path).unwrap();
    let sheet = excel
        .worksheet_range_at(0)
        .expect("Failed to find workspace")
        .unwrap();

    create_dataframe_from_sheet(&sheet)
}

fn create_dataframe_from_sheet(sheet: &Range<Data>) -> DataFrame {
    let columns = transpose(sheet);
    let mut series: Vec<Column> = vec![];
    for column in columns {
        series.push(Column::new(column[0].clone().into(), &column[1..]))
    }

    DataFrame::new(series)
        .expect("Failed to create dataframe from series")
        .lazy()
        .select([
            col(CATEGORY_COLUMN),
            date_col(START_COLUMN),
            date_col(OUT_COLUMN),
            date_col(ARRIVED_COLUMN),
            date_col("Wieder einsatzbereit"),
            date_col(END_COLUMN),
            col("Straße/Objekt"),
            col("Hausnummer"),
            col("PLZ"),
            col("Ort"),
            col("Stadtteil"),
            col(CODE_COLUMN),
        ])
        .collect()
        .expect("Failed to select columns from dataframe")
}

fn date_col(column: &str) -> Expr {
    col(column).str().to_datetime(
        None,
        None,
        StrptimeOptions {
            format: None,
            strict: false,
            exact: true,
            cache: false,
        },
        lit("raise"),
    )
}

fn transpose(sheet: &Range<Data>) -> Vec<Vec<String>> {
    (0..sheet[0].len())
        .map(|i| {
            sheet
                .rows()
                .map(|row| row[i].get_string().unwrap_or_default().to_string())
                .collect::<Vec<String>>()
        })
        .collect()
}
