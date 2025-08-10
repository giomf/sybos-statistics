mod data;

use clap::Parser;
use std::path::PathBuf;

use crate::data::read_excel;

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
    dbg!(df);
}
