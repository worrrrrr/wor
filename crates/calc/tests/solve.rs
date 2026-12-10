use calc::solve::{solve_linear, solve_numeric, variables_of};

#[test]
fn transcendental_equation_finds_both_roots() {
    let roots = solve_numeric("3^x = x^9", "x", 0.0, 30.0, 20_000).unwrap();
    assert!(roots.iter().any(|r| (r - 27.0).abs() < 1e-6), "{roots:?}");
    assert!(roots.iter().any(|r| (r - 1.15).abs() < 0.05), "{roots:?}");
}

#[test]
fn polynomial_roots_are_found() {
    let roots = solve_numeric("x^2 - 5x + 6 = 0", "x", 0.0, 5.0, 2000).unwrap();
    assert_eq!(roots.len(), 2, "{roots:?}");
    assert!((roots[0] - 2.0).abs() < 1e-6);
    assert!((roots[1] - 3.0).abs() < 1e-6);
}

#[test]
fn linear_system_solves_two_variables() {
    let vars = variables_of(&["2x + 3y = 13".into(), "x - y = 1".into()]).unwrap();
    assert_eq!(vars, vec!["x", "y"]);
    let solution = solve_linear(
        &["2x + 3y = 13".into(), "x - y = 1".into()],
        &vars,
    )
    .unwrap();
    assert!((solution[0] - 3.2).abs() < 1e-9, "{solution:?}");
    assert!((solution[1] - 2.2).abs() < 1e-9, "{solution:?}");
}

#[test]
fn non_linear_system_is_rejected() {
    let err = solve_linear(&["x^2 + y = 1".into(), "x - y = 0".into()], &["x".into(), "y".into()]);
    assert!(err.is_err());
}
