mod io;
mod processing;

use crate::io::read_excel;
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
}

fn main() {
    let cli = Cli::parse();
    let df = read_excel(&cli.data);
    processing::category(df);
}
