//! End-to-end test: parse the weir fixture and sample its plot.

use mm_eval::Evaluator;
use mm_parser::parse_document;
use mm_plot::sample;

#[test]
fn weir_plot_samples_discharge_curve() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/weir.calc.md");
    let text = std::fs::read_to_string(path).expect("fixture exists");
    let doc = parse_document(&text).expect("fixture parses");
    assert_eq!(doc.plots().count(), 1);

    let mut ev = Evaluator::new();
    for def in doc.definitions() {
        ev.eval_definition(def).expect("definition evaluates");
    }
    let defs: Vec<_> = doc.definitions().cloned().collect();
    let data = sample(doc.plots().next().expect("plot"), &defs, &ev, &[]).expect("plot samples");

    let n = data.series.points.len();
    assert!(n > 2);
    assert!((data.series.points[0].1).abs() < 1e-9); // Q(0) = 0
    let expected = 0.385 * 12.5 * (2.0 * 9.81f64).sqrt() * 3.0f64.powf(1.5);
    let last = data.series.points[n - 1].1;
    assert!((last - expected).abs() < 1e-3, "Q(3) = {last}");
}
