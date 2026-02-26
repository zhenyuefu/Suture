use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "st",
    version,
    about = "Terminal side-by-side diff + merge"
)]
pub struct Args {
    /// Left/base file path
    pub left: PathBuf,

    /// Right/incoming file path
    pub right: PathBuf,

    /// Output path for merged result
    #[arg(short, long, default_value = "merged.txt")]
    pub output: PathBuf,
}
