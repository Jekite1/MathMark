//! MathMark CLI.

use std::env;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use mm_ast::Definition;
use mm_eval::Evaluator;
use mm_export::{latex_document, page, svg, table_html, typst_document};
use mm_parser::parse_document;
use mm_plot::{sample, PlotData};
use mm_table::{evaluate, evaluate_generated, EvaluatedTable};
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
        "table" => {
            let path = args.get(1).map(PathBuf::from).ok_or(CliError::Usage)?;
            cmd_table(path)
        }
        "plot" => {
            let path = args.get(1).map(PathBuf::from).ok_or(CliError::Usage)?;
            cmd_plot(path)
        }
        "export" => {
            let path = args.get(1).map(PathBuf::from).ok_or(CliError::Usage)?;
            cmd_export(path)
        }
        "typst" => {
            let path = args.get(1).map(PathBuf::from).ok_or(CliError::Usage)?;
            cmd_typst(path)
        }
        "latex" => {
            let path = args.get(1).map(PathBuf::from).ok_or(CliError::Usage)?;
            cmd_latex(path)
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
    let doc = parse_document(&text).map_err(|e| parse_error(&buffer, &e))?;
    let mut ev = Evaluator::new();
    let defs: Vec<Definition> = doc.definitions().cloned().collect();
    let (_, order) =
        mm_eval::definition_graph(&defs).map_err(|e| CliError::Message(e.to_string()))?;
    for idx in order {
        let def = &defs[idx];
        let value = ev
            .eval_definition(def)
            .map_err(|e| CliError::Message(format!("error in '{}': {e}", def.name)))?;
        println!("{} = {}", def.name, value);
    }
    Ok(())
}

fn cmd_table(path: PathBuf) -> Result<(), CliError> {
    let text = read_file(&path)?;
    let buffer = Buffer::new(SourceId(0), text.clone());
    let doc = parse_document(&text).map_err(|e| parse_error(&buffer, &e))?;
    let mut ev = Evaluator::new();
    let defs: Vec<Definition> = doc.definitions().cloned().collect();
    let (_, order) =
        mm_eval::definition_graph(&defs).map_err(|e| CliError::Message(e.to_string()))?;
    for idx in order {
        let def = &defs[idx];
        ev.eval_definition(def)
            .map_err(|e| CliError::Message(format!("error in '{}': {e}", def.name)))?;
    }
    for table in doc.tables() {
        let evaluated =
            evaluate(table, &ev).map_err(|e| CliError::Message(format!("table error: {e}")))?;
        print_table(&evaluated);
    }
    for table in doc.generated_tables() {
        let evaluated = evaluate_generated(table, &ev)
            .map_err(|e| CliError::Message(format!("table error: {e}")))?;
        print_table(&evaluated);
    }
    Ok(())
}

fn cmd_plot(path: PathBuf) -> Result<(), CliError> {
    let text = read_file(&path)?;
    let buffer = Buffer::new(SourceId(0), text.clone());
    let doc = parse_document(&text).map_err(|e| parse_error(&buffer, &e))?;
    let mut ev = Evaluator::new();
    let defs: Vec<Definition> = doc.definitions().cloned().collect();
    let (_, order) =
        mm_eval::definition_graph(&defs).map_err(|e| CliError::Message(e.to_string()))?;
    for idx in order {
        let def = &defs[idx];
        ev.eval_definition(def)
            .map_err(|e| CliError::Message(format!("error in '{}': {e}", def.name)))?;
    }
    let mut tables: Vec<EvaluatedTable> = Vec::new();
    for table in doc.tables() {
        tables.push(
            evaluate(table, &ev).map_err(|e| CliError::Message(format!("table error: {e}")))?,
        );
    }
    for table in doc.generated_tables() {
        tables.push(
            evaluate_generated(table, &ev)
                .map_err(|e| CliError::Message(format!("table error: {e}")))?,
        );
    }
    for spec in doc.plots() {
        let data = sample(spec, &defs, &ev, &tables)
            .map_err(|e| CliError::Message(format!("plot error: {e}")))?;
        println!("{}", svg(&data, 640.0, 420.0));
    }
    Ok(())
}

struct EvaluatedDoc {
    definitions: Vec<(String, String)>,
    tables: Vec<EvaluatedTable>,
    plots: Vec<PlotData>,
}

fn evaluate_document(path: &PathBuf) -> Result<EvaluatedDoc, CliError> {
    let text = read_file(path)?;
    let buffer = Buffer::new(SourceId(0), text.clone());
    let doc = parse_document(&text).map_err(|e| parse_error(&buffer, &e))?;
    let mut ev = Evaluator::new();
    let defs: Vec<Definition> = doc.definitions().cloned().collect();
    let (_, order) =
        mm_eval::definition_graph(&defs).map_err(|e| CliError::Message(e.to_string()))?;

    let mut definitions = Vec::new();
    for idx in order {
        let def = &defs[idx];
        let value = ev
            .eval_definition(def)
            .map_err(|e| CliError::Message(format!("error in '{}': {e}", def.name)))?;
        definitions.push((def.name.clone(), value.to_string()));
    }
    let mut tables = Vec::new();
    for t in doc.tables() {
        tables.push(evaluate(t, &ev).map_err(|e| CliError::Message(format!("table error: {e}")))?);
    }
    for t in doc.generated_tables() {
        tables.push(
            evaluate_generated(t, &ev)
                .map_err(|e| CliError::Message(format!("table error: {e}")))?,
        );
    }
    let mut plots = Vec::new();
    for spec in doc.plots() {
        plots
            .push(sample(spec, &defs, &ev, &tables).map_err(|e| CliError::Message(e.to_string()))?);
    }
    Ok(EvaluatedDoc {
        definitions,
        tables,
        plots,
    })
}

fn cmd_export(path: PathBuf) -> Result<(), CliError> {
    let d = evaluate_document(&path)?;
    let mut body = String::new();
    if !d.definitions.is_empty() {
        body.push_str("<h2>Definitions</h2>\n<ul>\n");
        for (name, value) in &d.definitions {
            body.push_str(&format!("<li><code>{name}</code> = {value}</li>\n"));
        }
        body.push_str("</ul>\n");
    }
    for t in &d.tables {
        body.push_str(&table_html(t));
    }
    for p in &d.plots {
        body.push_str(&svg(p, 640.0, 420.0));
    }
    println!("{}", page("MathMark", &body));
    Ok(())
}

fn cmd_typst(path: PathBuf) -> Result<(), CliError> {
    let d = evaluate_document(&path)?;
    println!(
        "{}",
        typst_document("MathMark", &d.definitions, &d.tables, &d.plots)
    );
    Ok(())
}

fn cmd_latex(path: PathBuf) -> Result<(), CliError> {
    let d = evaluate_document(&path)?;
    println!(
        "{}",
        latex_document("MathMark", &d.definitions, &d.tables, &d.plots)
    );
    Ok(())
}

fn parse_error(buffer: &Buffer, e: &mm_parser::ParseError) -> CliError {
    let (line, col) = buffer.line_col(e.span.start as usize);
    CliError::Message(format!("parse error at {line}:{col}: {}", e.message))
}

fn print_table(table: &EvaluatedTable) {
    let headers: Vec<String> = table
        .columns
        .iter()
        .map(|c| match c.unit {
            Some(unit) => format!("{} [{}]", c.name, unit),
            None => c.name.clone(),
        })
        .collect();

    let mut rows: Vec<Vec<String>> = Vec::new();
    for row in &table.rows {
        rows.push(
            row.iter()
                .map(|cell| match cell {
                    Some(q) => q.to_string(),
                    None => String::new(),
                })
                .collect(),
        );
    }

    let ncols = headers.len();
    let mut widths = vec![0usize; ncols];
    for (i, h) in headers.iter().enumerate() {
        widths[i] = widths[i].max(h.chars().count());
    }
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            if i < ncols {
                widths[i] = widths[i].max(cell.chars().count());
            }
        }
    }

    for level in &table.header_levels {
        let mut row = vec![String::new(); ncols];
        for group in level {
            if group.start < ncols {
                row[group.start] = group.label.clone();
            }
        }
        print_row(&row, &widths);
    }
    print_row(&headers, &widths);
    let sep: Vec<String> = widths.iter().map(|w| "-".repeat(*w)).collect();
    print_row(&sep, &widths);
    for row in &rows {
        print_row(row, &widths);
    }
    println!();
}

fn print_row(cells: &[String], widths: &[usize]) {
    for (i, cell) in cells.iter().enumerate() {
        if i > 0 {
            print!("  ");
        }
        let pad = widths[i].saturating_sub(cell.chars().count());
        print!("{cell}{}", " ".repeat(pad));
    }
    println!();
}

fn read_file(path: &PathBuf) -> Result<String, CliError> {
    fs::read_to_string(path).map_err(|e| CliError::io(path.clone(), e))
}

fn print_usage() {
    println!("mathmark — engineering calculation notebook (CLI)");
    println!();
    println!("USAGE:");
    println!("  mathmark <file.calc.md>         print buffer stats");
    println!("  mathmark eval <file.calc.md>    evaluate definitions");
    println!("  mathmark table <file.calc.md>   evaluate tables");
    println!("  mathmark plot <file.calc.md>    render plots as SVG");
    println!("  mathmark export <file.calc.md>  render a self-contained HTML document");
    println!("  mathmark typst <file.calc.md>   emit a Typst document (CeTZ plots)");
    println!("  mathmark latex <file.calc.md>   emit a LaTeX document (pgfplots figures)");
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
            CliError::Usage => {
                write!(
                    f,
                    "usage: mathmark [eval|table|plot|export|typst|latex] <file.calc.md>"
                )
            }
            CliError::Io { path, source } => {
                write!(f, "cannot read '{}': {source}", path.display())
            }
            CliError::Message(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for CliError {}
