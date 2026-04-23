mod args;
mod lexer;
mod utils;

use std::fs;
use std::path::Path;

use args::LexerArgs;
use clap::Parser;
use lexer::Lexer;
use utils::errors::LexerError;

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), LexerError> {
    let args = LexerArgs::parse();

    let source_content = fs::read_to_string(&args.input).map_err(|e| LexerError::ReadInput {
        path: args.input.clone(),
        source: e,
    })?;

    let output_dir = Path::new("test/token");
    fs::create_dir_all(output_dir).map_err(|e| LexerError::CreateOutputDir {
        path: output_dir.to_path_buf(),
        source: e,
    })?;

    let output_path = match &args.target {
        Some(target) => {
            let name = target
                .file_name()
                .ok_or(LexerError::InvalidOutputFilename)?;
            let name = name.to_string_lossy();
            if !name.ends_with(".token") {
                return Err(LexerError::InvalidTokenExtension);
            }
            output_dir.join(name.as_ref())
        }
        None => {
            let stem = args
                .input
                .file_stem()
                .filter(|s| !s.is_empty())
                .or_else(|| args.input.file_name())
                .ok_or(LexerError::InvalidOutputFilename)?;
            output_dir.join(format!("{}.token", stem.to_string_lossy()))
        }
    };

    let mut lexer = Lexer::new(source_content);
    let tokens = lexer.tokenize()?;

    let out = tokens
        .iter()
        .map(|t| t.to_string())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";

    fs::write(&output_path, out.as_bytes()).map_err(|e| LexerError::WriteOutput {
        path: output_path.clone(),
        source: e,
    })?;

    println!(
        "已读取: {}\n已输出: {}（{} 个 token）",
        args.input.display(),
        output_path.display(),
        tokens.len()
    );

    Ok(())
}
