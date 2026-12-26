use spreadsheet_formulas::{evaluate, DataContext, Parser, Value};

fn run(formula: &str, cells: &[(&str, Value)]) -> Result<Value, String> {
    let mut ctx = DataContext::new();
    for (name, value) in cells {
        let c = spreadsheet_formulas::cellref::CellRef::parse(name).unwrap();
        ctx.insert((c.row, c.col), value.clone());
    }
    evaluate(&Parser::parse_formula(formula)?, &ctx)
}

fn num(formula: &str, cells: &[(&str, Value)]) -> f64 {
    match run(formula, cells) {
        Ok(Value::Number(n)) => n,
        other => panic!("{formula}: {other:?}"),
    }
}

use Value::Number as N;

#[test]
fn column_ranges_read_every_row() {
    let cells = [
        ("B1", N(1.0)),
        ("B2", N(2.0)),
        ("B9", N(4.0)),
        ("C3", N(8.0)),
    ];
    assert_eq!(num("=SUM(B:B)", &cells), 7.0);
    assert_eq!(num("=SUM(B:C)", &cells), 15.0);
}

#[test]
fn a_huge_range_only_visits_stored_cells() {
    assert_eq!(num("=SUM(A1:ZZZ999999999)", &[("C5", N(3.0))]), 3.0);
}

#[test]
fn malformed_references_are_errors() {
    for bad in [
        "=SUM(A:)",
        "=SUM($:A)",
        "=AAAAAAAAAAAAAAAAAAAAAAAA1",
        "=SUM(AAAAAAAAAAAAAAAAAAAAAAAA:B)",
    ] {
        assert!(run(bad, &[]).is_err(), "{bad}");
    }
}

#[test]
fn if_only_evaluates_the_branch_it_takes() {
    assert_eq!(num("=IF(A1=0,0,1/A1)", &[]), 0.0);
    assert_eq!(num("=IF(1,5,1/0)", &[]), 5.0);
}

#[test]
fn operators_and_numbers() {
    assert_eq!(num("=2^3^2", &[]), 64.0); // left to right, as in Excel
    assert_eq!(run("=1<>2", &[]), Ok(Value::Boolean(true)));
    assert_eq!(num("=1e3+2.5E-1", &[]), 1000.25);
    assert_eq!(num("=LOG(100)", &[]), 2.0);
    assert!((num("=LN(100)", &[]) - 100f64.ln()).abs() < 1e-12);
}

#[test]
fn non_finite_results_are_errors() {
    for bad in ["=10^400", "=(0-8)^0.5", "=SUM(A1:A2)", "=A1+1"] {
        assert!(run(bad, &[("A1", N(f64::NAN))]).is_err(), "{bad}");
    }
}

#[test]
fn an_error_cell_inside_a_range_is_not_skipped() {
    let cells = [("A1", N(1.0)), ("A2", Value::Error("boom".into()))];
    assert!(run("=SUM(A1:A2)", &cells).is_err());
}

#[test]
fn correlate_pairs_by_position() {
    let gappy = [
        ("A1", N(1.0)),
        ("A2", N(2.0)),
        ("A3", N(3.0)),
        ("B2", N(1.0)),
        ("B3", N(2.0)),
        ("B4", N(3.0)),
    ];
    assert!(run("=CORRELATE(A1:A4,B1:B4)", &gappy).is_err());
    let flat = [
        ("A1", N(0.1)),
        ("A2", N(0.1)),
        ("A3", N(0.1)),
        ("B1", N(1.0)),
        ("B2", N(2.0)),
        ("B3", N(4.0)),
    ];
    assert!(run("=CORRELATE(A1:A3,B1:B3)", &flat).is_err());
}

#[test]
fn many_distinct_values_do_not_overflow() {
    let names: Vec<String> = (1..=70).map(|i| format!("A{i}")).collect();
    let cells: Vec<(&str, Value)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), N(i as f64)))
        .collect();
    assert_eq!(num("=EXHAUSTIVE(A1:A70)", &cells), 1_000_000.0);
}

#[test]
fn large_values_stay_distinct() {
    assert_eq!(
        num("=SPECIES(10000000000000000, 20000000000000000)", &[]),
        2.0
    );
}

#[test]
fn evolve_refuses_absurd_generation_counts() {
    assert!(run("=EVOLVE(A1:A1, 1000000000000000000)", &[("A1", N(1.0))]).is_err());
}

#[test]
fn deep_formulas_are_errors_not_crashes() {
    let nested = format!("={}1{}", "(".repeat(100_000), ")".repeat(100_000));
    assert!(run(&nested, &[]).is_err());
    let minus = format!("={}1", "-".repeat(100_000));
    assert!(run(&minus, &[]).is_err());
    let flat = format!("=1{}", "+1".repeat(100_000));
    assert!(run(&flat, &[]).is_err());
    // Formulas at the limits still work.
    let nested = format!("={}1{}", "(".repeat(64), ")".repeat(64));
    assert_eq!(num(&nested, &[]), 1.0);
    let flat = format!("=1{}", "+1".repeat(511));
    assert_eq!(num(&flat, &[]), 512.0);
}
