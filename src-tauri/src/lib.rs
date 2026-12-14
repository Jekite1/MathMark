//! MathMark Tauri backend: exposes the Rust core to the web frontend.

use std::collections::HashMap;

use serde::Serialize;
use tauri::Emitter;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};

use mm_ast::{Block, Definition, Expr};
use mm_eval::typeset::quantity_html;
use mm_eval::{Evaluator, definition_dependencies, definition_graph};
use mm_export::svg;
use mm_parser::{PillKind, parse_document, pills};
use mm_plot::sample;
use mm_table::{EvaluatedTable, evaluate, evaluate_generated};
use mm_units::Quantity;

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
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        text: String,
    },
    Definition {
        name: String,
        value: String,
        value_html: String,
        formula: Option<String>,
        substituted: Option<String>,
        deps: Vec<String>,
        start: usize,
        end: usize,
    },
    Table {
        table: TableItem,
    },
    Plot {
        svg: String,
    },
}

#[derive(Serialize)]
struct TableItem {
    columns: Vec<ColumnItem>,
    header_levels: Vec<Vec<GroupItem>>,
    rows: Vec<Vec<Option<String>>>,
    /// Per-cell typeset HTML (units with superscripts).
    rows_html: Vec<Vec<Option<String>>>,
    /// Per-cell formula spans in character offsets (None for literals/empty).
    spans: Vec<Vec<Option<(usize, usize)>>>,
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

    // Evaluate definitions in dependency order (reactive DAG).
    let defs: Vec<Definition> = doc.definitions().cloned().collect();
    let mut ev = Evaluator::new();
    let mut values: HashMap<String, Quantity> = HashMap::new();
    let order = match definition_graph(&defs) {
        Ok((_, order)) => order,
        Err(e) => {
            diagnostics.push(DiagnosticItem {
                message: e.to_string(),
                start: 0,
                end: 0,
            });
            (0..defs.len()).collect()
        }
    };
    for idx in order {
        let def = &defs[idx];
        match ev.eval_definition(def) {
            Ok(value) => {
                values.insert(def.name.clone(), value);
            }
            Err(e) => diagnostics.push(DiagnosticItem {
                message: format!("{}: {e}", def.name),
                start: 0,
                end: 0,
            }),
        }
    }

    // Pre-evaluate tables so table-backed plots can be defined in any order.
    let mut all_tables: Vec<EvaluatedTable> = Vec::new();
    let mut table_results: Vec<Option<Result<EvaluatedTable, String>>> =
        vec![None; doc.blocks.len()];
    for (i, block) in doc.blocks.iter().enumerate() {
        let result = match block {
            Block::Table(t) => Some(evaluate(t, &ev).map_err(|e| format!("table: {e}"))),
            Block::GeneratedTable(t) => {
                Some(evaluate_generated(t, &ev).map_err(|e| format!("table: {e}")))
            }
            _ => None,
        };
        if let Some(result) = result {
            if let Ok(et) = &result {
                all_tables.push(et.clone());
            }
            table_results[i] = Some(result);
        }
    }

    // Build ordered blocks for the sheet view.
    let mut blocks = Vec::new();
    for (block_index, block) in doc.blocks.iter().enumerate() {
        match block {
            Block::Heading { level, text } => blocks.push(BlockItem::Heading {
                level: *level,
                text: text.clone(),
            }),
            Block::Paragraph(text) => blocks.push(BlockItem::Paragraph { text: text.clone() }),
            Block::Definition(def) => {
                if let Some(q) = values.get(&def.name) {
                    let (formula, substituted) = match &def.value {
                        Expr::Quantity { .. } => (None, None),
                        _ => (
                            Some(ev.render_html(&def.value, false)),
                            Some(ev.render_html(&def.value, true)),
                        ),
                    };
                    let deps: Vec<String> = definition_dependencies(def)
                        .into_iter()
                        .filter(|d| values.contains_key(d))
                        .collect();
                    blocks.push(BlockItem::Definition {
                        name: def.name.clone(),
                        value: q.to_string(),
                        value_html: quantity_html(q),
                        formula,
                        substituted,
                        deps,
                        start: char_offset(&source, def.span.start as usize),
                        end: char_offset(&source, def.span.end as usize),
                    });
                }
            }
            Block::Table(_) | Block::GeneratedTable(_) => {
                if let Some(Some(result)) = table_results.get(block_index) {
                    match result {
                        Ok(et) => blocks.push(BlockItem::Table {
                            table: TableItem::from_evaluated(et, &source),
                        }),
                        Err(message) => diagnostics.push(DiagnosticItem {
                            message: message.clone(),
                            start: 0,
                            end: 0,
                        }),
                    }
                }
            }
            Block::Plot(spec) => match sample(spec, &defs, &ev, &all_tables) {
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

impl TableItem {
    fn from_evaluated(t: &EvaluatedTable, source: &str) -> Self {
        TableItem {
            columns: t
                .columns
                .iter()
                .map(|c| ColumnItem {
                    name: c.name.clone(),
                    unit: c.unit.map(|u| u.to_string()),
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
            rows_html: t
                .rows
                .iter()
                .map(|row| row.iter().map(|c| c.map(|q| quantity_html(&q))).collect())
                .collect(),
            spans: t
                .spans
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|span| {
                            span.map(|(start, end)| {
                                (
                                    char_offset(source, start as usize),
                                    char_offset(source, end as usize),
                                )
                            })
                        })
                        .collect()
                })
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
        .setup(|app| {
            let open = MenuItem::with_id(app, "open", "Open…", true, Some("CmdOrCtrl+O"))?;
            let save = MenuItem::with_id(app, "save", "Save", true, Some("CmdOrCtrl+S"))?;
            let settings =
                MenuItem::with_id(app, "settings", "Settings…", true, Some("CmdOrCtrl+,"))?;
            let file = Submenu::with_items(
                app,
                "File",
                true,
                &[
                    &open,
                    &save,
                    &PredefinedMenuItem::separator(app)?,
                    &settings,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::quit(app, None)?,
                ],
            )?;
            let edit = Submenu::with_items(
                app,
                "Edit",
                true,
                &[
                    &PredefinedMenuItem::undo(app, None)?,
                    &PredefinedMenuItem::redo(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::cut(app, None)?,
                    &PredefinedMenuItem::copy(app, None)?,
                    &PredefinedMenuItem::paste(app, None)?,
                    &PredefinedMenuItem::select_all(app, None)?,
                ],
            )?;
            let window = Submenu::with_items(
                app,
                "Window",
                true,
                &[
                    &PredefinedMenuItem::minimize(app, None)?,
                    &PredefinedMenuItem::maximize(app, None)?,
                    &PredefinedMenuItem::fullscreen(app, None)?,
                ],
            )?;
            let menu = Menu::with_items(app, &[&file, &edit, &window])?;
            app.set_menu(menu)?;
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().0.as_str() {
            "open" => {
                let _ = app.emit("menu-open", ());
            }
            "save" => {
                let _ = app.emit("menu-save", ());
            }
            "settings" => {
                let _ = app.emit("menu-settings", ());
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![compute, load_file, store_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
