//! MathMark Tauri backend: exposes the Rust core to the web frontend.

use std::collections::HashMap;

use serde::Serialize;

use mm_ast::{Block, Definition};
use mm_eval::Evaluator;
use mm_export::svg;
use mm_parser::{PillKind, parse_document, pills};
use mm_plot::sample;
use mm_table::{EvaluatedTable, evaluate, evaluate_generated};

/// A full projection of a document: everything the frontend needs to render.
#[derive(Serialize)]
struct Projection {
    blocks: Vec<BlockItem>,
    diagnostics: Vec<DiagnosticItem>,
    pills: Vec<PillItem>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum BlockItem {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    Definition { name: String, value: String },
    Table { table: TableItem },
    Plot { svg: String },
}

#[derive(Serialize)]
struct TableItem {
    columns: Vec<ColumnItem>,
    header_levels: Vec<Vec<GroupItem>>,
    rows: Vec<Vec<Option<String>>>,
}

#[derive(Serialize)]
struct ColumnItem {
    name: String,
    unit: Option<String>,
}

#[derive(Serialize)]
struct GroupItem {
    label: String,
    start: usize,
    end: usize,
}

#[derive(Serialize)]
struct DiagnosticItem {
    message: String,
    start: usize,
    end: usize,
}

#[derive(Serialize)]
struct PillItem {
    kind: String,
    start: usize,
    end: usize,
}

/// Compute a best-effort projection of `source` for the frontend to render.
#[tauri::command]
fn compute(source: String) -> Projection {
    let mut diagnostics = Vec::new();

    let doc = match parse_document(&source) {
        Ok(doc) => doc,
        Err(e) => {
            diagnostics.push(DiagnosticItem {
                message: e.message,
                start: char_offset(&source, e.span.start as usize),
                end: char_offset(&source, e.span.end as usize),
            });
            return Projection {
                blocks: Vec::new(),
                diagnostics,
                pills: pills_to_items(&source),
            };
        }
    };

    // Evaluate definitions in source order.
    let defs: Vec<Definition> = doc.definitions().cloned().collect();
    let mut ev = Evaluator::new();
    let mut values: HashMap<String, String> = HashMap::new();
    for def in &defs {
        match ev.eval_definition(def) {
            Ok(value) => {
                values.insert(def.name.clone(), value.to_string());
            }
            Err(e) => diagnostics.push(DiagnosticItem {
                message: format!("{}: {e}", def.name),
                start: 0,
                end: 0,
            }),
        }
    }

    // Build ordered blocks for the sheet view.
    let mut blocks = Vec::new();
    for block in &doc.blocks {
        match block {
            Block::Heading { level, text } => blocks.push(BlockItem::Heading {
                level: *level,
                text: text.clone(),
            }),
            Block::Paragraph(text) => blocks.push(BlockItem::Paragraph { text: text.clone() }),
            Block::Definition(def) => {
                if let Some(value) = values.get(&def.name) {
                    blocks.push(BlockItem::Definition {
                        name: def.name.clone(),
                        value: value.clone(),
                    });
                }
            }
            Block::Table(t) => match evaluate(t, &ev) {
                Ok(et) => blocks.push(BlockItem::Table {
                    table: TableItem::from(&et),
                }),
                Err(e) => diagnostics.push(DiagnosticItem {
                    message: format!("table: {e}"),
                    start: 0,
                    end: 0,
                }),
            },
            Block::GeneratedTable(t) => match evaluate_generated(t, &ev) {
                Ok(et) => blocks.push(BlockItem::Table {
                    table: TableItem::from(&et),
                }),
                Err(e) => diagnostics.push(DiagnosticItem {
                    message: format!("table: {e}"),
                    start: 0,
                    end: 0,
                }),
            },
            Block::Plot(spec) => match sample(spec, &defs, &ev) {
                Ok(data) => blocks.push(BlockItem::Plot {
                    svg: svg(&data, 640.0, 420.0),
                }),
                Err(e) => diagnostics.push(DiagnosticItem {
                    message: format!("plot: {e}"),
                    start: 0,
                    end: 0,
                }),
            },
        }
    }

    Projection {
        blocks,
        diagnostics,
        pills: pills_to_items(&source),
    }
}

impl From<&EvaluatedTable> for TableItem {
    fn from(t: &EvaluatedTable) -> Self {
        TableItem {
            columns: t
                .columns
                .iter()
                .map(|c| ColumnItem {
                    name: c.name.clone(),
                    unit: c.unit.map(|u| u.dim.to_string()),
                })
                .collect(),
            header_levels: t
                .header_levels
                .iter()
                .map(|level| {
                    level
                        .iter()
                        .map(|g| GroupItem {
                            label: g.label.clone(),
                            start: g.start,
                            end: g.end,
                        })
                        .collect()
                })
                .collect(),
            rows: t
                .rows
                .iter()
                .map(|row| row.iter().map(|c| c.map(|q| q.to_string())).collect())
                .collect(),
        }
    }
}

/// Convert a byte offset to a Unicode scalar offset (the frontend works in
/// characters, not bytes).
fn char_offset(source: &str, byte: usize) -> usize {
    source[..byte.min(source.len())].chars().count()
}

fn pills_to_items(source: &str) -> Vec<PillItem> {
    pills(source)
        .into_iter()
        .map(|p| PillItem {
            kind: pill_kind_str(p.kind),
            start: char_offset(source, p.start as usize),
            end: char_offset(source, p.end as usize),
        })
        .collect()
}

fn pill_kind_str(kind: PillKind) -> String {
    match kind {
        PillKind::Number => "number",
        PillKind::Variable => "variable",
        PillKind::Function => "function",
        PillKind::Unit => "unit",
        PillKind::CellRef => "cellref",
        PillKind::String => "string",
        PillKind::Operator => "operator",
        PillKind::Punct => "punct",
    }
    .to_string()
}

/// Read a document from disk.
#[tauri::command]
fn load_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| e.to_string())
}

/// Write a document to disk.
#[tauri::command]
fn store_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, content).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![compute, load_file, store_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
