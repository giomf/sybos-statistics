use crate::io::{CATEGORY_COLUMN_NAME, CODE_COLUMN_NAME};
use anyhow::Result;
use plotly::{
    Configuration, Layout, Pie, Plot,
    common::{Anchor, Domain, Font},
    layout::Annotation,
};
use polars::prelude::*;

pub fn alarm_plot(
    overview: &DataFrame,
    detail_fire: &DataFrame,
    detail_technical: &DataFrame,
) -> Result<()> {
    let overview_lables = get_str_vec_from(overview, CATEGORY_COLUMN_NAME)?;
    let overview_values = get_u32_vec_from(overview, "count")?;

    let fire_detail_labels = get_str_vec_from(detail_fire, CODE_COLUMN_NAME)?;
    let fire_detail_values = get_u32_vec_from(detail_fire, "count")?;

    let technical_detail_labels = get_str_vec_from(detail_technical, CODE_COLUMN_NAME)?;
    let technical_detail_values = get_u32_vec_from(detail_technical, "count")?;

    let mut plot = Plot::new();

    let overview_trace = Pie::new(overview_values)
        .labels(overview_lables)
        .hole(0.4)
        .text_info("label+percent+value")
        .domain(Domain::new().x(&[0.25, 0.75]).y(&[0.5, 1.0]));
    plot.add_trace(overview_trace);
    let fire_trace = Pie::new(fire_detail_values)
        .labels(fire_detail_labels)
        .hole(0.4)
        .text_info("label+percent+value")
        .domain(Domain::new().x(&[0.0, 0.5]).y(&[0.0, 0.5]));
    plot.add_trace(fire_trace);

    let technical_trace = Pie::new(technical_detail_values)
        .labels(technical_detail_labels)
        .hole(0.4)
        .text_info("label+percent+value")
        .domain(Domain::new().x(&[0.5, 1.0]).y(&[0.0, 0.5]));
    plot.add_trace(technical_trace);

    let layout = Layout::new()
        .title("Einsätze 2025")
        .auto_size(true)
        .show_legend(false)
        .annotations(vec![
            Annotation::new()
                .text("Gesamt<br>Einsätze")
                .x(0.5)
                .y(0.75)
                .show_arrow(false)
                .x_anchor(Anchor::Center)
                .y_anchor(Anchor::Middle)
                .font(Font::new().size(14)),
            Annotation::new()
                .text("Brand<br>Einsätze")
                .x(0.25)
                .y(0.25)
                .x_anchor(Anchor::Center)
                .y_anchor(Anchor::Middle)
                .show_arrow(false)
                .font(Font::new().size(14)),
            Annotation::new()
                .text("Technische<br>Einsätze")
                .x(0.75)
                .y(0.25)
                .x_anchor(Anchor::Center)
                .y_anchor(Anchor::Middle)
                .show_arrow(false)
                .font(Font::new().size(14)),
        ]);

    plot.set_layout(layout);
    plot.set_configuration(Configuration::default().responsive(true).fill_frame(true));
    plot.show();

    Ok(())
}

pub fn get_str_vec_from<'a>(df: &'a DataFrame, column: &str) -> Result<Vec<&'a str>> {
    Ok(df.column(column)?.str()?.into_no_null_iter().collect())
}

pub fn get_u32_vec_from(df: &DataFrame, column: &str) -> Result<Vec<u32>> {
    Ok(df.column(column)?.u32()?.into_no_null_iter().collect())
}
