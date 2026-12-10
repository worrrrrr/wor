use wor_model::calc::{eval, find_call, format_number, numbers_equal, resolve};

#[test]
fn calculator_handles_decimals_precedence_and_parentheses() {
    assert_eq!(format_number(eval("9.8 - 9.11").unwrap()), "0.69");
    assert_eq!(format_number(eval("2 + 3 * 4").unwrap()), "14");
    assert_eq!(format_number(eval("(2 + 3) * 4").unwrap()), "20");
    assert_eq!(format_number(eval("-2 * -3").unwrap()), "6");
    assert_eq!(format_number(eval("10 / 4").unwrap()), "2.5");
    assert!(eval("1 / 0").is_err());
    assert!(eval("2 +").is_err());
    assert!(eval("abc").is_err());
}

#[test]
fn tool_calls_resolve_without_a_model() {
    let text = "ตอบ: [[calc:9.8-9.11]]";
    assert_eq!(find_call(text), Some("9.8-9.11"));
    assert_eq!(resolve(text).unwrap().unwrap(), "0.69");
    assert!(resolve("no call here").is_none());
    assert!(resolve("[[calc:1/0]]").unwrap().is_err());
}

#[test]
fn numeric_comparison_uses_tolerance_not_string_equality() {
    assert!(numbers_equal("7", "7.0"));
    assert!(numbers_equal("-0.31", "-0.3100000000000005"));
    assert!(!numbers_equal("7", "70"));
}
