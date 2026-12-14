//! End-to-end test: grouped generated-table columns produce a multi-level header.

use mm_eval::Evaluator;
use mm_parser::parse_document;
use mm_table::evaluate_generated;

#[test]
fn grouped_columns_produce_multi_level_header() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/hierarchical.calc.md"
    );
    let text = std::fs::read_to_string(path).expect("fixture exists");
    let doc = parse_document(&text).expect("fixture parses");
    assert_eq!(doc.generated_tables().count(), 1);

    let mut ev = Evaluator::new();
    for def in doc.definitions() {
        ev.eval_definition(def).expect("definition evaluates");
    }
    let result = evaluate_generated(doc.generated_tables().next().expect("generated table"), &ev)
        .expect("evaluates");

    // 3 leaf columns (Q, v, A), 4 rows (H = 0, 1, 2, 3).
    assert_eq!(result.columns.len(), 3);
    assert_eq!(result.rows.len(), 4);
    // One header level: "Hydraulics" [0,2), "Geometry" [2,3).
    assert_eq!(result.header_levels.len(), 1);
    let level = &result.header_levels[0];
    assert_eq!(level[0].label, "Hydraulics");
    assert_eq!((level[0].start, level[0].end), (0, 2));
    assert_eq!(level[1].label, "Geometry");
    assert_eq!((level[1].start, level[1].end), (2, 3));
}
