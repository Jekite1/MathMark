//! MathMark Tauri backend: exposes the Rust core to the web frontend.

use mm_eval::Evaluator;
use mm_parser::parse_document;

/// Evaluate a `.calc.md` document and return the computed definitions as text.
#[tauri::command]
fn eval_document(source: String) -> Result<String, String> {
    let doc = parse_document(&source).map_err(|e| e.to_string())?;
    let mut ev = Evaluator::new();
    let mut out = String::new();
    for def in &doc.definitions {
        let value = ev.eval_definition(def).map_err(|e| e.to_string())?;
        out.push_str(&format!("{} = {}\n", def.name, value));
    }
    Ok(out)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![eval_document])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
