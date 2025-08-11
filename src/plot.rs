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
    common::{Anchor, Domain, Font, Marker},
    layout::{Annotation, Axis},
};
use polars::prelude::*;

pub fn categories(all: &DataFrame, fire: &DataFrame, technical: &DataFrame) -> Result<()> {
    let all_lables = get_str_vec_from(all, CATEGORY_COLUMN)?;
    let all_values = get_u32_vec_from(all, "count")?;
    let all_colors = vec!["rgb(255,90,90)", "rgb(90,90,255)"];

    let fire_labels = get_str_vec_from(fire, CODE_COLUMN)?;
    let fire_values = get_u32_vec_from(fire, "count")?;
    let fire_colors = gradient_colors(fire_values.len(), (255, 90, 90), (255, 240, 240));

    let technical_labels = get_str_vec_from(technical, CODE_COLUMN)?;
    let technical_values = get_u32_vec_from(technical, "count")?;
    let technical_colors = gradient_colors(technical_values.len(), (90, 90, 255), (240, 240, 255));

    let mut plot = Plot::new();

    let all_trace = Pie::new(all_values)
        .labels(all_lables)
        .hole(0.4)
        .text_info("label+percent+value")
        .marker(Marker::new().colors(all_colors))
        .domain(Domain::new().x(&[0.25, 0.75]).y(&[0.5, 1.0]));
    plot.add_trace(all_trace);

    let fire_trace = Pie::new(fire_values)
        .labels(fire_labels)
        .hole(0.4)
        .text_info("label+percent+value")
        .marker(Marker::new().colors(fire_colors))
        .domain(Domain::new().x(&[0.0, 0.5]).y(&[0.0, 0.5]));
    plot.add_trace(fire_trace);

    let technical_trace = Pie::new(technical_values)
        .labels(technical_labels)
        .hole(0.4)
        .text_info("label+percent+value")
        .marker(Marker::new().colors(technical_colors))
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

pub fn gradient_colors(
    length: usize,
    start_color: (u8, u8, u8),
    end_color: (u8, u8, u8),
) -> Vec<String> {
    if length == 1 {
        return vec![format!(
            "rgb({},{},{})",
            start_color.0, start_color.1, start_color.2
        )];
    }

    let mut colors = Vec::with_capacity(length);

    for i in 0..length {
        let ratio = i as f64 / (length - 1) as f64;

        let r = (start_color.0 as f64 + (end_color.0 as f64 - start_color.0 as f64) * ratio) as u8;
        let g = (start_color.1 as f64 + (end_color.1 as f64 - start_color.1 as f64) * ratio) as u8;
        let b = (start_color.2 as f64 + (end_color.2 as f64 - start_color.2 as f64) * ratio) as u8;

        colors.push(format!("rgb({},{},{})", r, g, b));
    }

    colors
}
