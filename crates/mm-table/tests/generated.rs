//! End-to-end test: parse a generated `@table` and evaluate its sweep.

use mm_eval::Evaluator;
use mm_parser::parse_document;
use mm_table::{evaluate_generated, EvaluatedTable};

#[test]
fn generated_table_sweeps_discharge_and_velocity() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/sweep.calc.md");
    let text = std::fs::read_to_string(path).expect("fixture exists");
    let doc = parse_document(&text).expect("fixture parses");
    assert_eq!(doc.generated_tables().count(), 1);

    let mut ev = Evaluator::new();
    for def in doc.definitions() {
        ev.eval_definition(def).expect("definition evaluates");
    }
    let result: EvaluatedTable =
        evaluate_generated(doc.generated_tables().next().expect("generated table"), &ev)
            .expect("generated table evaluates");

    assert_eq!(result.columns.len(), 3); // H (sweep), Q, v
    assert_eq!(result.columns[0].name, "H");
    assert_eq!(result.rows.len(), 7); // H = 0, 0.5, ..., 3
                                      // Q(3) ≈ 79.26 m^3/s (column 1 after H).
    let q = result.rows[6][1].expect("Q computed");
    let expected = 0.385 * 12.5 * (2.0 * 9.81f64).sqrt() * 3.0f64.powf(1.5);
    assert!(
        (q.magnitude - expected).abs() < 1e-3,
        "Q(3) = {}",
        q.magnitude
    );
    assert_eq!(q.unit.dim.to_string(), "m^3/s");
}
