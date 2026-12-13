//! MathMark CLI.

use std::env;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use mm_eval::Evaluator;
use mm_parser::parse_document;
use mm_text::Buffer;
use mm_util::SourceId;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), CliError> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(first) = args.first() else {
        print_usage();
        return Err(CliError::Usage);
    };
    if first == "--help" || first == "-h" {
        print_usage();
        return Ok(());
    }

    match first.as_str() {
        "eval" => {
            let path = args.get(1).map(PathBuf::from).ok_or(CliError::Usage)?;
            cmd_eval(path)
        }
        _ => cmd_stats(PathBuf::from(first)),
    }
}

fn cmd_stats(path: PathBuf) -> Result<(), CliError> {
    let text = read_file(&path)?;
    let buffer = Buffer::new(SourceId(0), text);
    println!("file : {}", path.display());
    println!("bytes: {}", buffer.len());
    println!("lines: {}", buffer.line_count());
    Ok(())
}

fn cmd_eval(path: PathBuf) -> Result<(), CliError> {
    let text = read_file(&path)?;
    let buffer = Buffer::new(SourceId(0), text.clone());
    let doc = parse_document(&text).map_err(|e| {
        let (line, col) = buffer.line_col(e.span.start as usize);
        CliError::Message(format!("parse error at {line}:{col}: {}", e.message))
    })?;

    let mut ev = Evaluator::new();
    for def in &doc.definitions {
        let value = ev
            .eval_definition(def)
            .map_err(|e| CliError::Message(format!("error in '{}': {e}", def.name)))?;
        println!("{} = {}", def.name, value);
    }
    Ok(())
}

fn read_file(path: &PathBuf) -> Result<String, CliError> {
    fs::read_to_string(path).map_err(|e| CliError::io(path.clone(), e))
}

fn print_usage() {
    println!("mathmark — engineering calculation notebook (CLI)");
    println!();
    println!("USAGE:");
    println!("  mathmark <file.calc.md>        print buffer stats");
    println!("  mathmark eval <file.calc.md>   evaluate definitions and print results");
}

#[derive(Debug)]
enum CliError {
    Usage,
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Message(String),
}

impl CliError {
    fn io(path: PathBuf, source: std::io::Error) -> Self {
        CliError::Io { path, source }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage => write!(f, "usage: mathmark [eval] <file.calc.md>"),
            CliError::Io { path, source } => {
                write!(f, "cannot read '{}': {source}", path.display())
            }
            CliError::Message(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for CliError {}
