use crate::{
    io::{CATEGORY_COLUMN, CODE_COLUMN},
    processing::{
        DURATION_START_ARRIVED_COLUMN, DURATION_START_ARRIVED_END_COLUMN,
        DURATION_START_END_COLUMN, DURATION_START_OUT_COLUMN,
    },
};
use anyhow::Result;
use plotly::{
    BoxPlot, Configuration, Layout, Pie, Plot,
    box_plot::BoxPoints,
    common::{Anchor, Domain, Font},
    layout::{Annotation, Axis},
};
use polars::prelude::*;

pub fn categories(
    overview: &DataFrame,
    detail_fire: &DataFrame,
    detail_technical: &DataFrame,
) -> Result<()> {
    let overview_lables = get_str_vec_from(overview, CATEGORY_COLUMN)?;
    let overview_values = get_u32_vec_from(overview, "count")?;

    let fire_detail_labels = get_str_vec_from(detail_fire, CODE_COLUMN)?;
    let fire_detail_values = get_u32_vec_from(detail_fire, "count")?;

    let technical_detail_labels = get_str_vec_from(detail_technical, CODE_COLUMN)?;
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

pub fn duration_start_end(start_end: &DataFrame, start_arrived_end: &DataFrame) -> Result<()> {
    let start_end = get_f64_vec_from(start_end, DURATION_START_END_COLUMN)?;
    let start_arrived_out = get_f64_vec_from(start_arrived_end, DURATION_START_ARRIVED_END_COLUMN)?;

    let start_end = BoxPlot::<f64, f64>::new(start_end)
        .name("Start - Ende")
        .box_points(BoxPoints::All);
    let start_arrived_out = BoxPlot::<f64, f64>::new(start_arrived_out)
        .name("Start - Ende (Wenn Angekommen)")
        .box_points(BoxPoints::All);

    let mut plot = Plot::new();
    plot.add_trace(start_end);
    plot.add_trace(start_arrived_out);

    let layout = Layout::new()
        .title("Einsatzdauer Start - Ende")
        .show_legend(false)
        .y_axis(Axis::new().title("Zeit (Stunden)"));
    plot.set_layout(layout);
    plot.set_configuration(Configuration::default().responsive(true).fill_frame(true));
    plot.show();
    Ok(())
}

pub fn duration_start_arrived(start_out: &DataFrame, start_arrived: &DataFrame) -> Result<()> {
    let start_out = get_f64_vec_from(start_out, DURATION_START_OUT_COLUMN)?;
    let start_arrived = get_f64_vec_from(start_arrived, DURATION_START_ARRIVED_COLUMN)?;

    let start_out = BoxPlot::<f64, f64>::new(start_out)
        .name("Start - Ausfahrt (Wenn Ausfahrt)")
        .box_points(BoxPoints::All);
    let start_arrived = BoxPlot::<f64, f64>::new(start_arrived)
        .name("Start - Am Einsatzort (Wenn Angekommen)")
        .box_points(BoxPoints::All);

    let mut plot = Plot::new();
    plot.add_trace(start_out);
    plot.add_trace(start_arrived);

    let layout = Layout::new()
        .title("Einsatzdauer Start - Am Einsatzort")
        .show_legend(false)
        .y_axis(Axis::new().title("Zeit (Minuten)"));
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

pub fn get_f64_vec_from(df: &DataFrame, column: &str) -> Result<Vec<f64>> {
    Ok(df.column(column)?.f64()?.into_no_null_iter().collect())
}
