use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct LexerArgs {
    /// Input C source file path
    pub input: PathBuf,

    /// Token output file path
    #[arg(short = 'o', long = "target")]
    pub target: Option<PathBuf>,
}
