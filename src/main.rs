mod args;
mod error;
mod image_process;

use args::Args;
use clap::Parser;
use std::process;

fn main() {
    let args = Args::parse();
    if let Err(e) = image_process::process(&args) {
        eprintln!("error: {}.", e);
        process::exit(1);
    }
}
