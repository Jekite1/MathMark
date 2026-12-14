//! End-to-end test: parse the weir fixture and evaluate its table.

use mm_eval::Evaluator;
use mm_parser::parse_document;
use mm_table::evaluate;

#[test]
fn weir_table_computes_discharge_column() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/weir.calc.md");
    let text = std::fs::read_to_string(path).expect("fixture exists");
    let doc = parse_document(&text).expect("fixture parses");
    assert_eq!(doc.tables().count(), 1);

    let mut ev = Evaluator::new();
    for def in doc.definitions() {
        ev.eval_definition(def).expect("definition evaluates");
    }
    let result = evaluate(doc.tables().next().expect("table"), &ev).expect("table evaluates");

    assert_eq!(result.columns.len(), 3);
    assert_eq!(result.rows.len(), 3);

    // Q at H = 2.4 (last row, second column) ≈ 79.26 m^3/s.
    let q = result.rows[2][1].expect("Q computed");
    assert!((q.magnitude - 79.2569).abs() < 1e-3, "Q = {}", q.magnitude);
    assert_eq!(q.unit.dim.to_string(), "m^3/s");
}
