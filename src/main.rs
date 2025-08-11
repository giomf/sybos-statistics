mod io;
mod plot;
mod processing;

use crate::{io::read_excel, processing::Category};
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "Sybose Statistics")]
#[command(version = "0.1.0")]
#[command(about = "Creates different statistics from Sybos xlsx files")]
struct Cli {
    /// Path to the data file
    #[arg(long)]
    data: PathBuf,

    /// Generate alarm statistics
    #[arg(long)]
    categories: bool,

    /// Generate weekdays statistics
    #[arg(long)]
    durations: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let df = read_excel(&cli.data);
    if cli.categories {
        let category = processing::category(df.clone())?;
        let category_fire = processing::category_detail(df.clone(), Category::Fire)?;
        let category_technical = processing::category_detail(df.clone(), Category::TechnicalAid)?;
        plot::categories(&category, &category_fire, &category_technical)?;
    }
    if cli.durations {
        let duratio_start_end = processing::duration_start_end(df.clone())?;
        let duration_start_arrived_end = processing::duration_start_arrived_end(df.clone())?;
        let duration_start_arrived = processing::duration_start_arrived(df.clone())?;
        let duration_start_out = processing::duration_start_out(df.clone())?;
        plot::duration_start_end(&duratio_start_end, &duration_start_arrived_end)?;
        plot::duration_start_arrived(&duration_start_out, &duration_start_arrived)?;
    }

    Ok(())
}
