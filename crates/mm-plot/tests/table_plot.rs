//! End-to-end test: plot a named generated table's columns.

use mm_eval::Evaluator;
use mm_parser::parse_document;
use mm_plot::sample;
use mm_table::{evaluate_generated, EvaluatedTable};

#[test]
fn table_backed_plot_uses_sweep_columns() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/table-plot.calc.md"
    );
    let text = std::fs::read_to_string(path).expect("fixture exists");
    let doc = parse_document(&text).expect("fixture parses");
    assert_eq!(doc.plots().count(), 1);
    assert_eq!(doc.generated_tables().count(), 1);

    let mut ev = Evaluator::new();
    for def in doc.definitions() {
        ev.eval_definition(def).expect("definition evaluates");
    }
    let tables: Vec<EvaluatedTable> = doc
        .generated_tables()
        .map(|t| evaluate_generated(t, &ev).expect("table evaluates"))
        .collect();
    let defs: Vec<_> = doc.definitions().cloned().collect();
    let data =
        sample(doc.plots().next().expect("plot"), &defs, &ev, &tables).expect("table plot samples");

    assert_eq!(data.x_axis.label, "H");
    assert_eq!(data.y_axis.label, "Q");
    assert_eq!(data.series.points.len(), 7); // H = 0, 0.5, ..., 3
    assert!((data.series.points[0].1).abs() < 1e-9);
    let expected = 0.385 * 12.5 * (2.0 * 9.81f64).sqrt() * 3.0f64.powf(1.5);
    let last = data.series.points[6].1;
    assert!((last - expected).abs() < 1e-3, "Q(3) = {last}");
}
