//! MathMark CLI — Iteration 0 vertical slice: read a `.calc.md` file and
//! report buffer statistics through the `mm-text` buffer abstraction.

use std::env;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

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
    let mut args = env::args().skip(1);
    let Some(first) = args.next() else {
        print_usage();
        return Err(CliError::Usage);
    };
    if first == "--help" || first == "-h" {
        print_usage();
        return Ok(());
    }

    let path = PathBuf::from(first);
    let text = fs::read_to_string(&path).map_err(|e| CliError::io(path.clone(), e))?;
    let buffer = Buffer::new(SourceId(0), text);

    println!("file : {}", path.display());
    println!("bytes: {}", buffer.len());
    println!("lines: {}", buffer.line_count());
    Ok(())
}

fn print_usage() {
    println!("mathmark — engineering calculation notebook (CLI)");
    println!();
    println!("USAGE:");
    println!("  mathmark <file.calc.md>");
}

#[derive(Debug)]
enum CliError {
    Usage,
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl CliError {
    fn io(path: PathBuf, source: std::io::Error) -> Self {
        CliError::Io { path, source }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage => write!(f, "usage: mathmark <file.calc.md>"),
            CliError::Io { path, source } => {
                write!(f, "cannot read '{}': {source}", path.display())
            }
        }
    }
}

impl std::error::Error for CliError {}
