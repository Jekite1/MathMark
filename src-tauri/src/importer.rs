//! Import external documents (TXT, Markdown, CSV, DOCX, XLSX, PDF) into
//! MathMark's `.calc.md` source format.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::{BytesRef, Event};
use zip::ZipArchive;

/// Convert a file on disk into MathMark markdown.
pub fn import_to_markdown(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    let name = p
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported")
        .to_string();
    match ext.as_str() {
        "calc" | "md" | "markdown" => {
            std::fs::read_to_string(p).map_err(|e| format!("read failed: {e}"))
        }
        "txt" | "log" => import_text(p),
        "csv" => import_csv(p, &name),
        "docx" => import_docx(p),
        "xlsx" => import_xlsx(p),
        "pdf" => import_pdf(p),
        other => Err(format!("Unsupported import format: .{other}")),
    }
}

fn import_text(path: &Path) -> Result<String, String> {
    let raw = std::fs::read(path).map_err(|e| format!("read failed: {e}"))?;
    let text = String::from_utf8_lossy(&raw);
    let mut out = String::new();
    for line in text.replace("\r\n", "\n").replace('\r', "\n").lines() {
        let trimmed = line.trim_end();
        if trimmed.trim().is_empty() {
            out.push('\n');
        } else {
            out.push_str(trimmed);
            out.push('\n');
            out.push('\n');
        }
    }
    Ok(out.trim_end().to_string() + "\n")
}

fn import_csv(path: &Path, name: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read failed: {e}"))?;
    let rows: Vec<Vec<String>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.split(',')
                .map(|c| c.trim().trim_matches('"').to_string())
                .collect()
        })
        .collect();
    if rows.is_empty() {
        return Ok(format!("# {name}\n"));
    }
    Ok(format!("# {name}\n\n{}", markdown_table(&rows)))
}

fn markdown_table(rows: &[Vec<String>]) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let cell = |row: &Vec<String>, i: usize| -> String {
        row.get(i)
            .cloned()
            .unwrap_or_default()
            .replace('|', "\\|")
            .replace('\n', " ")
            .trim()
            .to_string()
    };
    let mut out = String::new();
    out.push('|');
    for i in 0..cols {
        out.push(' ');
        out.push_str(&cell(&rows[0], i));
        out.push_str(" |");
    }
    out.push('\n');
    out.push('|');
    for _ in 0..cols {
        out.push_str(" :--- |");
    }
    out.push('\n');
    for row in &rows[1..] {
        out.push('|');
        for i in 0..cols {
            out.push(' ');
            out.push_str(&cell(row, i));
            out.push_str(" |");
        }
        out.push('\n');
    }
    out
}

fn read_zip_entry(zip: &mut ZipArchive<File>, name: &str) -> Result<String, String> {
    let mut file = zip
        .by_name(name)
        .map_err(|e| format!("missing {name} in archive: {e}"))?;
    let mut xml = String::new();
    file.read_to_string(&mut xml)
        .map_err(|e| format!("read {name} failed: {e}"))?;
    Ok(xml)
}

fn local(e: &quick_xml::events::BytesStart<'_>) -> String {
    e.local_name().as_ref().to_string()
}

fn local_end(e: &quick_xml::events::BytesEnd<'_>) -> String {
    e.local_name().as_ref().to_string()
}

fn push_ref(out: &mut String, r: &BytesRef<'_>) {
    if let Ok(Some(c)) = r.resolve_char_ref() {
        out.push(c);
        return;
    }
    let name = r.as_ref();
    match name {
        "amp" => out.push('&'),
        "lt" => out.push('<'),
        "gt" => out.push('>'),
        "quot" => out.push('"'),
        "apos" => out.push('\''),
        "nbsp" => out.push(' '),
        _ => {}
    }
}

/// Extract paragraphs and simple tables from a Word document.
fn import_docx(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("open failed: {e}"))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("not a valid DOCX: {e}"))?;
    let xml = read_zip_entry(&mut zip, "word/document.xml")?;

    let mut reader = Reader::from_str(&xml);
    let mut out = String::new();
    let mut para = String::new();
    let mut in_text = false;

    // Table state: a stack so nested tables do not corrupt the outer one.
    let mut table_depth = 0usize;
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut current_cell = String::new();
    let mut in_cell = false;

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => match local(&e).as_str() {
                "t" => in_text = true,
                "tab" if in_text => para.push(' '),
                "tbl" => {
                    table_depth += 1;
                    if table_depth == 1 {
                        rows.clear();
                    }
                }
                "tr" if table_depth == 1 => current_row.clear(),
                "tc" if table_depth == 1 => {
                    current_cell.clear();
                    in_cell = true;
                }
                "p" if table_depth == 0 && !para.is_empty() => {
                    finish_paragraph(&mut out, &mut para);
                }
                _ => {}
            },
            Ok(Event::Empty(e)) => match local(&e).as_str() {
                "tab" if in_text => {
                    if in_cell {
                        current_cell.push(' ');
                    } else {
                        para.push(' ');
                    }
                }
                "br" | "cr" => {
                    if in_cell {
                        current_cell.push(' ');
                    } else {
                        para.push(' ');
                    }
                }
                "p" if table_depth == 0 && !para.is_empty() => {
                    finish_paragraph(&mut out, &mut para);
                }
                _ => {}
            },
            Ok(Event::End(e)) => match local_end(&e).as_str() {
                "t" => in_text = false,
                "p" => {
                    if table_depth == 0 {
                        finish_paragraph(&mut out, &mut para);
                    } else if in_cell && !current_cell.is_empty() {
                        current_cell.push(' ');
                    }
                }
                "tc" if table_depth == 1 => {
                    current_row.push(current_cell.trim().to_string());
                    current_cell.clear();
                    in_cell = false;
                }
                "tr" if table_depth == 1 => {
                    if !current_row.is_empty() {
                        rows.push(std::mem::take(&mut current_row));
                    }
                }
                "tbl" => {
                    if table_depth == 1 && !rows.is_empty() {
                        out.push_str(&markdown_table(&rows));
                        out.push('\n');
                        rows.clear();
                    }
                    table_depth = table_depth.saturating_sub(1);
                }
                _ => {}
            },
            Ok(Event::Text(e)) if in_text => {
                let s = e.xml10_content();
                if in_cell {
                    current_cell.push_str(&s);
                } else {
                    para.push_str(&s);
                }
            }
            Ok(Event::GeneralRef(r)) if in_text => {
                // Keep entity references only when they are actual text.
                let s = {
                    let mut buf = String::new();
                    push_ref(&mut buf, &r);
                    buf
                };
                if in_cell {
                    current_cell.push_str(&s);
                } else {
                    para.push_str(&s);
                }
            }
            Err(e) => return Err(format!("invalid DOCX XML: {e}")),
            _ => {}
        }
    }
    finish_paragraph(&mut out, &mut para);
    if out.trim().is_empty() {
        return Err("No text found in DOCX".to_string());
    }
    Ok(out.trim_end().to_string() + "\n")
}

fn finish_paragraph(out: &mut String, para: &mut String) {
    let t = para.trim();
    if !t.is_empty() {
        out.push_str(t);
        out.push_str("\n\n");
    }
    para.clear();
}

/// Extract worksheets from an XLSX workbook as markdown tables.
fn import_xlsx(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("open failed: {e}"))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("not a valid XLSX: {e}"))?;

    // Shared strings table.
    let shared = match read_zip_entry(&mut zip, "xl/sharedStrings.xml") {
        Ok(xml) => parse_shared_strings(&xml)?,
        Err(_) => Vec::new(),
    };

    // Collect worksheets and sheet names.
    let sheets: Vec<String> = (1..)
        .map(|i| format!("xl/worksheets/sheet{i}.xml"))
        .take_while(|name| zip.by_name(name).is_ok())
        .collect();
    if sheets.is_empty() {
        return Err("No worksheets found in XLSX".to_string());
    }
    let names = read_zip_entry(&mut zip, "xl/workbook.xml")
        .map(|xml| parse_sheet_names(&xml))
        .unwrap_or_default();

    let mut out = String::new();
    for (idx, sheet) in sheets.iter().enumerate() {
        let xml = read_zip_entry(&mut zip, sheet)?;
        let rows = parse_sheet(&xml, &shared)?;
        if rows.is_empty() {
            continue;
        }
        let title = names
            .get(idx)
            .cloned()
            .unwrap_or_else(|| format!("Sheet {}", idx + 1));
        out.push_str(&format!("## {title}\n\n{}\n", markdown_table(&rows)));
    }
    if out.trim().is_empty() {
        return Err("No data found in XLSX".to_string());
    }
    Ok(out.trim_end().to_string() + "\n")
}

fn parse_shared_strings(xml: &str) -> Result<Vec<String>, String> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_si = false;
    let mut in_t = false;
    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => match local(&e).as_str() {
                "si" => {
                    current.clear();
                    in_si = true;
                }
                "t" if in_si => in_t = true,
                _ => {}
            },
            Ok(Event::End(e)) => match local_end(&e).as_str() {
                "si" => {
                    if in_si {
                        out.push(std::mem::take(&mut current));
                        in_si = false;
                    }
                }
                "t" => in_t = false,
                _ => {}
            },
            Ok(Event::Empty(e)) if local(&e).as_str() == "t" && in_si => {}
            Ok(Event::Text(e)) if in_t => current.push_str(&e.xml10_content()),
            Ok(Event::GeneralRef(r)) if in_t => push_ref(&mut current, &r),
            Err(e) => return Err(format!("invalid sharedStrings.xml: {e}")),
            _ => {}
        }
    }
    Ok(out)
}

fn parse_sheet_names(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    let mut names = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if local(&e) == "sheet" => {
                for attr in e.attributes().flatten() {
                    if attr.key.local_name().as_ref() == "name" {
                        names.push(attr.value.to_string());
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    names
}

fn col_index(cell_ref: &str) -> usize {
    let mut idx = 0usize;
    for ch in cell_ref.chars() {
        if ch.is_ascii_alphabetic() {
            idx = idx * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
        } else {
            break;
        }
    }
    idx.saturating_sub(1)
}

fn parse_sheet(xml: &str, shared: &[String]) -> Result<Vec<Vec<String>>, String> {
    let mut reader = Reader::from_str(xml);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<(usize, String)> = Vec::new();
    let mut in_row = false;
    let mut in_cell = false;
    let mut in_v = false;
    let mut in_is = false;
    let mut cell_col = 0usize;
    let mut cell_kind = String::new();
    let mut value = String::new();
    let mut inline = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => match local(&e).as_str() {
                "row" => {
                    in_row = true;
                    row.clear();
                }
                "c" if in_row => {
                    in_cell = true;
                    value.clear();
                    inline.clear();
                    cell_kind.clear();
                    cell_col = 0;
                    for attr in e.attributes().flatten() {
                        match attr.key.local_name().as_ref() {
                            "r" => {
                                cell_col = col_index(attr.value.as_ref());
                            }
                            "t" => {
                                cell_kind = attr.value.to_string();
                            }
                            _ => {}
                        }
                    }
                }
                "v" if in_cell => in_v = true,
                "is" if in_cell => in_is = true,
                "t" if in_is => {}
                _ => {}
            },
            Ok(Event::End(e)) => match local_end(&e).as_str() {
                "row" => {
                    if in_row {
                        let width = row.iter().map(|(c, _)| c + 1).max().unwrap_or(0);
                        let mut full = vec![String::new(); width];
                        for (c, v) in row.drain(..) {
                            if c < full.len() {
                                full[c] = v.trim().to_string();
                            }
                        }
                        if full.iter().any(|v| !v.is_empty()) {
                            rows.push(full);
                        }
                        in_row = false;
                    }
                }
                "c" => {
                    if in_cell {
                        let text = if cell_kind == "s" {
                            value
                                .trim()
                                .parse::<usize>()
                                .ok()
                                .and_then(|i| shared.get(i).cloned())
                                .unwrap_or_default()
                        } else if cell_kind == "inlineStr" {
                            inline.clone()
                        } else {
                            value.clone()
                        };
                        row.push((cell_col, text));
                        in_cell = false;
                    }
                }
                "v" => in_v = false,
                "is" => in_is = false,
                _ => {}
            },
            Ok(Event::Empty(e)) if in_cell && local(&e) == "c" => {
                let _ = e;
            }
            Ok(Event::Text(e)) => {
                if in_v {
                    value.push_str(&e.xml10_content());
                } else if in_is {
                    inline.push_str(&e.xml10_content());
                }
            }
            Ok(Event::GeneralRef(r)) => {
                if in_v {
                    push_ref(&mut value, &r);
                } else if in_is {
                    push_ref(&mut inline, &r);
                }
            }
            Err(e) => return Err(format!("invalid worksheet XML: {e}")),
            _ => {}
        }
    }
    // Normalise row widths to the widest row.
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    for r in &mut rows {
        r.resize(width, String::new());
    }
    Ok(rows)
}

/// Extract text from a PDF and turn it into readable paragraphs.
fn import_pdf(path: &Path) -> Result<String, String> {
    let text = pdf_extract::extract_text(path).map_err(|e| format!("PDF import failed: {e}"))?;
    let mut out = String::new();
    let mut para = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            if !para.is_empty() {
                out.push_str(&para);
                out.push_str("\n\n");
                para.clear();
            }
        } else {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(t);
        }
    }
    if !para.is_empty() {
        out.push_str(&para);
        out.push_str("\n\n");
    }
    if out.trim().is_empty() {
        return Err("No extractable text found in PDF (it may be a scanned image)".to_string());
    }
    Ok(out.trim_end().to_string() + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_table_escapes_pipes_and_pads_rows() {
        let rows = vec![
            vec!["H".to_string(), "Q".to_string()],
            vec!["1".to_string()],
            vec!["a|b".to_string(), "2".to_string()],
        ];
        let md = markdown_table(&rows);
        assert!(md.contains("| H | Q |"));
        assert!(md.contains("| 1 |  |"));
        assert!(md.contains("a\\|b"));
    }

    #[test]
    fn column_letters_map_to_indices() {
        assert_eq!(col_index("A1"), 0);
        assert_eq!(col_index("C5"), 2);
        assert_eq!(col_index("AA1"), 26);
    }
}
