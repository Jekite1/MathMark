//! MathMark Tauri backend: exposes the Rust core to the web frontend.

mod importer;

use std::collections::HashMap;

use serde::Serialize;
use tauri::Emitter;
use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};

use mm_ast::{Block, Definition, Expr};
use mm_eval::typeset::{quantity_latex, unit_latex_expr};
use mm_eval::{Evaluator, definition_dependencies, definition_graph};
use mm_export::svg;
use mm_parser::{PillKind, parse_document_lenient, pills};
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
        align: String,
        start: usize,
        end: usize,
    },
    Paragraph {
        text: String,
        align: String,
        start: usize,
        end: usize,
    },
    Definition {
        name: String,
        value: String,
        value_latex: String,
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
    layout: String,
    align: String,
    /// Character offsets of the table's source lines.
    start: usize,
    end: usize,
    columns: Vec<ColumnItem>,
    header_levels: Vec<Vec<GroupItem>>,
    rows: Vec<Vec<Option<String>>>,
    /// Per-cell LaTeX (rendered with KaTeX in the UI).
    rows_latex: Vec<Vec<Option<String>>>,
    /// Per-cell editable spans in character offsets (None for empty cells).
    spans: Vec<Vec<Option<CellSpanItem>>>,
}

#[derive(Serialize)]
struct CellSpanItem {
    start: usize,
    end: usize,
    formula: bool,
}

#[derive(Serialize)]
struct ColumnItem {
    name: String,
    unit: Option<String>,
    unit_latex: Option<String>,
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

    // Lenient parse: a single broken line yields a diagnostic instead of
    // blanking the whole sheet.
    let (doc, parse_errors) = parse_document_lenient(&source);
    for e in parse_errors {
        diagnostics.push(DiagnosticItem {
            message: e.message,
            start: char_offset(&source, e.span.start as usize),
            end: char_offset(&source, e.span.end as usize),
        });
    }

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
            Block::Heading {
                level,
                text,
                span,
                align,
            } => blocks.push(BlockItem::Heading {
                level: *level,
                text: text.clone(),
                align: align.as_str().to_string(),
                start: char_offset(&source, span.start as usize),
                end: char_offset(&source, span.end as usize),
            }),
            Block::Paragraph { text, span, align } => blocks.push(BlockItem::Paragraph {
                text: text.clone(),
                align: align.as_str().to_string(),
                start: char_offset(&source, span.start as usize),
                end: char_offset(&source, span.end as usize),
            }),
            Block::Definition(def) => {
                if let Some(q) = values.get(&def.name) {
                    let (formula, substituted) = match &def.value {
                        Expr::Quantity { .. } => (None, None),
                        _ => (
                            Some(ev.render_latex(&def.value, false)),
                            Some(ev.render_latex(&def.value, true)),
                        ),
                    };
                    let deps: Vec<String> = definition_dependencies(def)
                        .into_iter()
                        .filter(|d| values.contains_key(d))
                        .collect();
                    blocks.push(BlockItem::Definition {
                        name: def.name.clone(),
                        value: q.to_string(),
                        value_latex: quantity_latex(q),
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
                        Ok(et) => {
                            let (style, span) = match block {
                                Block::Table(t) => (t.style, Some(t.span)),
                                _ => (Default::default(), None),
                            };
                            blocks.push(BlockItem::Table {
                                table: TableItem::from_evaluated(et, &source, style, span),
                            });
                        }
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
    fn from_evaluated(
        t: &EvaluatedTable,
        source: &str,
        style: mm_ast::TableStyle,
        span: Option<mm_util::Span>,
    ) -> Self {
        TableItem {
            layout: style.layout.as_str().to_string(),
            align: style.align.as_str().to_string(),
            start: span
                .map(|s| char_offset(source, s.start as usize))
                .unwrap_or(0),
            end: span
                .map(|s| char_offset(source, s.end as usize))
                .unwrap_or(0),
            columns: t
                .columns
                .iter()
                .map(|c| ColumnItem {
                    name: c.name.clone(),
                    unit: c.unit.map(|u| u.to_string()),
                    unit_latex: c.unit.map(|u| unit_latex_expr(&u)),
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
            rows_latex: t
                .rows
                .iter()
                .map(|row| row.iter().map(|c| c.map(|q| quantity_latex(&q))).collect())
                .collect(),
            spans: t
                .spans
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|span| {
                            span.map(|s| CellSpanItem {
                                start: char_offset(source, s.start as usize),
                                end: char_offset(source, s.end as usize),
                                formula: s.formula,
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

/// A filesystem entry for the sidebar file viewer.
#[derive(Serialize)]
struct DirEntry {
    name: String,
    path: String,
    is_dir: bool,
}

/// List installed font family names (macOS CoreText).
#[cfg(target_os = "macos")]
#[tauri::command]
fn list_fonts() -> Vec<String> {
    let names = core_text::font_manager::copy_available_font_family_names();
    let mut out: Vec<String> = (0..names.len())
        .filter_map(|i| names.get(i))
        .map(|s| s.to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
fn list_fonts() -> Vec<String> {
    Vec::new()
}

/// List a directory for the sidebar file viewer.
#[tauri::command]
fn list_dir(path: String) -> Result<Vec<DirEntry>, String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&path).map_err(|e| e.to_string())? {
        let Ok(entry) = entry else { continue };
        let p = entry.path();
        out.push(DirEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: p.to_string_lossy().into_owned(),
            is_dir: p.is_dir(),
        });
    }
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(out)
}

/// Match the native window (titlebar) theme and background to the selected
/// color scheme. `bg` is a `#rrggbb` color from the active theme.
#[tauri::command]
fn set_window_theme(
    window: tauri::WebviewWindow,
    dark: bool,
    bg: Option<String>,
) -> Result<(), String> {
    window
        .set_theme(Some(if dark {
            tauri::Theme::Dark
        } else {
            tauri::Theme::Light
        }))
        .map_err(|e| e.to_string())?;
    if let Some(hex) = bg
        && let Some((r, g, b)) = parse_hex_color(&hex)
    {
        let _ = window.set_background_color(Some(tauri::window::Color(r, g, b, 255)));
    }
    Ok(())
}

fn parse_hex_color(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.trim().strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some((r, g, b))
}

/// Import an external document (TXT, CSV, DOCX, XLSX, PDF) as calc.md text.
#[tauri::command]
fn import_file(path: String) -> Result<String, String> {
    importer::import_to_markdown(&path)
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
            let is_macos = cfg!(target_os = "macos");
            let open = MenuItem::with_id(app, "open", "Open…", true, Some("CmdOrCtrl+O"))?;
            let save = MenuItem::with_id(app, "save", "Save", true, Some("CmdOrCtrl+S"))?;
            let import = MenuItem::with_id(
                app,
                "import",
                "Import into Document…",
                true,
                Some("CmdOrCtrl+Shift+I"),
            )?;
            let settings =
                MenuItem::with_id(app, "settings", "Settings…", true, Some("CmdOrCtrl+,"))?;

            // macOS keeps Open/Save in File and About/Settings/Quit in the app menu.
            let file = if is_macos {
                Submenu::with_items(
                    app,
                    "File",
                    true,
                    &[
                        &open,
                        &import,
                        &save,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::close_window(app, None)?,
                    ],
                )?
            } else {
                Submenu::with_items(
                    app,
                    "File",
                    true,
                    &[
                        &open,
                        &import,
                        &save,
                        &PredefinedMenuItem::separator(app)?,
                        &settings,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::quit(app, None)?,
                    ],
                )?
            };

            let app_menu = if is_macos {
                Some(Submenu::with_items(
                    app,
                    "MathMark",
                    true,
                    &[
                        &PredefinedMenuItem::about(app, None, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &settings,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::services(app, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::hide(app, None)?,
                        &PredefinedMenuItem::hide_others(app, None)?,
                        &PredefinedMenuItem::show_all(app, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::quit(app, None)?,
                    ],
                )?)
            } else {
                None
            };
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
                    &PredefinedMenuItem::separator(app)?,
                    &MenuItem::with_id(
                        app,
                        "find",
                        "Find in Document…",
                        true,
                        Some("CmdOrCtrl+F"),
                    )?,
                ],
            )?;
            let view_source =
                MenuItem::with_id(app, "view-source", "Source", true, Some("CmdOrCtrl+1"))?;
            let view_split =
                MenuItem::with_id(app, "view-split", "Split", true, Some("CmdOrCtrl+2"))?;
            let view_sheet =
                MenuItem::with_id(app, "view-sheet", "Sheet", true, Some("CmdOrCtrl+3"))?;
            let font_inc = MenuItem::with_id(
                app,
                "font-inc",
                "Increase Output Text",
                true,
                Some("CmdOrCtrl+="),
            )?;
            let font_dec = MenuItem::with_id(
                app,
                "font-dec",
                "Decrease Output Text",
                true,
                Some("CmdOrCtrl+-"),
            )?;
            let font_reset = MenuItem::with_id(
                app,
                "font-reset",
                "Reset Output Text Size",
                true,
                None::<&str>,
            )?;
            let theme_toggle = MenuItem::with_id(
                app,
                "theme-toggle",
                "Toggle Light / Dark Theme",
                true,
                None::<&str>,
            )?;
            let view = Submenu::with_items(
                app,
                "View",
                true,
                &[
                    &view_source,
                    &view_split,
                    &view_sheet,
                    &PredefinedMenuItem::separator(app)?,
                    &font_inc,
                    &font_dec,
                    &font_reset,
                    &PredefinedMenuItem::separator(app)?,
                    &theme_toggle,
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
            let mut menu_items: Vec<&dyn IsMenuItem<tauri::Wry>> = Vec::new();
            if let Some(app_menu) = &app_menu {
                menu_items.push(app_menu);
            }
            menu_items.push(&file);
            menu_items.push(&edit);
            menu_items.push(&view);
            menu_items.push(&window);
            let menu = Menu::with_items(app, &menu_items)?;
            app.set_menu(menu)?;
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().0.as_str() {
            "open" => {
                let _ = app.emit("menu-open", ());
            }
            "import" => {
                let _ = app.emit("menu-import", ());
            }
            "save" => {
                let _ = app.emit("menu-save", ());
            }
            "settings" => {
                let _ = app.emit("menu-settings", ());
            }
            "find" => {
                let _ = app.emit("menu-find", ());
            }
            "view-source" => {
                let _ = app.emit("menu-mode-source", ());
            }
            "view-split" => {
                let _ = app.emit("menu-mode-split", ());
            }
            "view-sheet" => {
                let _ = app.emit("menu-mode-sheet", ());
            }
            "font-inc" => {
                let _ = app.emit("menu-font-increase", ());
            }
            "font-dec" => {
                let _ = app.emit("menu-font-decrease", ());
            }
            "font-reset" => {
                let _ = app.emit("menu-font-reset", ());
            }
            "theme-toggle" => {
                let _ = app.emit("menu-theme-toggle", ());
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            compute,
            load_file,
            store_file,
            list_fonts,
            list_dir,
            set_window_theme,
            import_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_installed_system_fonts() {
        #[cfg(target_os = "macos")]
        {
            let fonts = list_fonts();
            assert!(
                fonts.len() > 5,
                "expected system fonts, got {}",
                fonts.len()
            );
            assert!(fonts.iter().any(|f| !f.is_empty()));
        }
    }

    #[test]
    fn parses_hex_theme_colors() {
        assert_eq!(parse_hex_color("#1e1e2e"), Some((30, 30, 46)));
        assert_eq!(parse_hex_color("1e1e2e"), None);
        assert_eq!(parse_hex_color("#fff"), None);
    }
}
