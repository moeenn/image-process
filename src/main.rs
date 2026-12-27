mod args;
mod error;
mod images;

use args::Args;
use clap::Parser;
use std::process;

fn main() {
    let args = Args::parse();
    if let Err(e) = images::process(&args) {
        eprintln!("error: {e}.");
        process::exit(1);
    }
}
