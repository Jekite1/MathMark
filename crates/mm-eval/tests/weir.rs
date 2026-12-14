//! End-to-end test: parse the weir fixture and compute the discharge.

use mm_eval::Evaluator;
use mm_parser::parse_document;

#[test]
fn weir_fixture_computes_discharge() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/weir.calc.md");
    let text = std::fs::read_to_string(path).expect("fixture exists");
    let doc = parse_document(&text).expect("fixture parses");
    assert_eq!(doc.definitions().count(), 5);

    let mut ev = Evaluator::new();
    let mut q = None;
    for def in doc.definitions() {
        let value = ev.eval_definition(def).expect("definition evaluates");
        if def.name == "Q" {
            q = Some(value);
        }
    }
    let q = q.expect("Q is defined");

    // ~79.26 m^3/s (the "79.31" in idea.md is rounded off).
    assert!((q.magnitude - 79.2569).abs() < 1e-3, "Q = {}", q.magnitude);
    assert_eq!(q.unit.dim.to_string(), "m^3/s");
}
