mod io;
mod plot;
mod processing;

use crate::{io::read_excel, plot::alarm_plot, processing::Category};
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
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.categories {
        let df = read_excel(&cli.data);
        let category = processing::category(df.clone())?;
        let detail_fire = processing::category_detail(df.clone(), Category::Fire)?;
        let detail_technical = processing::category_detail(df, Category::TechnicalAid)?;
        alarm_plot(&category, &detail_fire, &detail_technical)?;
    }

    Ok(())
}
