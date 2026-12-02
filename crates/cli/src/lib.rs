//! Command-line front end for WOR.
//!
//! This crate parses arguments, calls the owning library crates, and formats
//! their results. Calculation logic lives in `wor-calc`; nothing here should
//! duplicate it.

use std::collections::HashMap;
use std::fmt;

use wor_calc::{MathError, Root, differentiate, parse_expression, solve_equation};

pub mod tui;

/// Usage text shown by `wor-cli help` and on argument errors.
pub const USAGE: &str = "\
WOR command-line tools

Usage:
  wor-cli eval <expression> [name=value ...]
  wor-cli diff <expression> <variable>
  wor-cli solve <equation> <variable>
  wor-cli tui
  wor-cli help
  wor-cli --version

Examples:
  wor-cli eval \"2 + 3 * x^2\" x=2
  wor-cli diff \"x^3 + 2*x\" x
  wor-cli solve \"x^2 - 5*x + 6 = 0\" x

Quote expressions that contain spaces. Assignments such as `x=2` give a
variable a numeric value for `eval`. Constants `pi` and `e` are built in and
cannot be assigned.";

/// A parsed, still-unexecuted CLI invocation.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Evaluate an expression with optional `name=value` assignments.
    Eval {
        expression: String,
        variables: Vec<(String, f64)>,
    },
    /// Print the symbolic derivative of an expression.
    Diff {
        expression: String,
        variable: String,
    },
    /// Solve a polynomial equation for one variable.
    Solve { equation: String, variable: String },
    /// Print usage text.
    Help,
    /// Print the package version.
    Version,
}

/// Errors produced while parsing arguments or running a command.
#[derive(Debug)]
pub enum CliError {
    /// The invocation was malformed. The process should exit with status 2.
    Usage(String),
    /// A calculation failed. The process should exit with status 1.
    Math(MathError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}\n\n{USAGE}"),
            Self::Math(error) => write!(f, "error: {error}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<MathError> for CliError {
    fn from(error: MathError) -> Self {
        Self::Math(error)
    }
}

impl Command {
    /// Parse the arguments that follow the program name.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, CliError> {
        let mut args = args.into_iter();
        let Some(name) = args.next() else {
            return Ok(Self::Help);
        };

        match name.as_str() {
            "eval" => {
                let expression = args
                    .next()
                    .ok_or_else(|| Self::usage("eval needs an expression"))?;
                Ok(Self::Eval {
                    expression,
                    variables: parse_assignments(args)?,
                })
            }
            "diff" => {
                let expression = args
                    .next()
                    .ok_or_else(|| Self::usage("diff needs an expression"))?;
                let variable = args
                    .next()
                    .ok_or_else(|| Self::usage("diff needs a variable name"))?;
                reject_extra(args, "diff")?;
                validate_variable(&variable)?;
                Ok(Self::Diff {
                    expression,
                    variable,
                })
            }
            "solve" => {
                let equation = args
                    .next()
                    .ok_or_else(|| Self::usage("solve needs an equation"))?;
                let variable = args
                    .next()
                    .ok_or_else(|| Self::usage("solve needs a variable name"))?;
                reject_extra(args, "solve")?;
                validate_variable(&variable)?;
                Ok(Self::Solve { equation, variable })
            }
            "help" | "-h" | "--help" => {
                reject_extra(args, "help")?;
                Ok(Self::Help)
            }
            "--version" | "-V" => {
                reject_extra(args, "--version")?;
                Ok(Self::Version)
            }
            other => Err(Self::usage(format!("unknown command `{other}`"))),
        }
    }

    /// Run the command and return the text to print on stdout.
    pub fn run(self) -> Result<String, CliError> {
        match self {
            Self::Eval {
                expression,
                variables,
            } => {
                let expression = parse_expression(&expression)?;
                let values: HashMap<String, f64> = variables.into_iter().collect();
                Ok(format!("{}", expression.evaluate(&values)?))
            }
            Self::Diff {
                expression,
                variable,
            } => {
                let expression = parse_expression(&expression)?;
                Ok(format!("{}", differentiate(&expression, &variable)))
            }
            Self::Solve { equation, variable } => {
                let solution = solve_equation(&equation, &variable)?;
                Ok(format_solution(
                    &solution.variable,
                    solution.degree,
                    &solution.roots,
                ))
            }
            Self::Help => Ok(USAGE.to_string()),
            Self::Version => Ok(format!("wor-cli {}", env!("CARGO_PKG_VERSION"))),
        }
    }

    fn usage(message: impl Into<String>) -> CliError {
        CliError::Usage(message.into())
    }
}

/// Parse `name=value` assignments for `eval`.
fn parse_assignments(args: impl Iterator<Item = String>) -> Result<Vec<(String, f64)>, CliError> {
    let mut assignments = Vec::new();
    for argument in args {
        let Some((name, value)) = argument.split_once('=') else {
            return Err(CliError::Usage(format!(
                "expected `name=value`, found `{argument}`"
            )));
        };
        validate_variable(name)?;
        let value = value
            .parse::<f64>()
            .map_err(|_| CliError::Usage(format!("`{value}` is not a number (in `{argument}`)")))?;
        if !value.is_finite() {
            return Err(CliError::Usage(format!(
                "`{value}` is not a finite number (in `{argument}`)"
            )));
        }
        assignments.push((name.to_string(), value));
    }
    Ok(assignments)
}

/// Reject names the expression parser treats specially or cannot parse.
fn validate_variable(name: &str) -> Result<(), CliError> {
    if name.is_empty() {
        return Err(CliError::Usage("variable name must not be empty".into()));
    }
    if name == "pi" || name == "e" {
        return Err(CliError::Usage(format!(
            "`{name}` is a built-in constant, not a variable"
        )));
    }
    let valid = name
        .chars()
        .next()
        .is_some_and(|c| c.is_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    if !valid {
        return Err(CliError::Usage(format!(
            "`{name}` is not a valid variable name"
        )));
    }
    Ok(())
}

fn reject_extra(mut args: impl Iterator<Item = String>, command: &str) -> Result<(), CliError> {
    match args.next() {
        Some(extra) => Err(CliError::Usage(format!(
            "unexpected argument `{extra}` for `{command}`"
        ))),
        None => Ok(()),
    }
}

/// Format a polynomial solution for display.
fn format_solution(variable: &str, degree: usize, roots: &[Root]) -> String {
    let mut lines = vec![format!("{variable}: degree {degree}")];
    let mut roots: Vec<&Root> = roots.iter().collect();
    roots.sort_by(|a, b| {
        a.value
            .re
            .total_cmp(&b.value.re)
            .then_with(|| a.value.im.total_cmp(&b.value.im))
    });
    for (index, root) in roots.iter().enumerate() {
        lines.push(format!("root {}: {}", index + 1, format_root(root)));
    }
    lines.join("\n")
}

fn format_root(root: &Root) -> String {
    // Roots are numeric approximations; values this close to zero are noise.
    const SNAP: f64 = 1e-12;
    let re = if root.value.re.abs() < SNAP {
        0.0
    } else {
        root.value.re
    };
    let im = if root.value.im.abs() < SNAP {
        0.0
    } else {
        root.value.im
    };
    if im == 0.0 {
        return format_number(re);
    }
    if im < 0.0 {
        format!("{} - {}i", format_number(re), format_number(-im))
    } else {
        format!("{} + {}i", format_number(re), format_number(im))
    }
}

/// Round a value for display. Approximate roots print as `3`, not `3.0000000000000004`.
fn format_number(value: f64) -> String {
    if value != 0.0 && (value.abs() < 1e-4 || value.abs() >= 1e15) {
        return format!("{value}");
    }
    let formatted = format!("{value:.12}");
    if formatted.contains('.') {
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        formatted
    }
}

/// Parse and run the process arguments, skipping the program name.
pub fn run_from_env() -> Result<String, CliError> {
    Command::parse(std::env::args().skip(1))?.run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wor_calc::{Expr, evaluate};

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_eval_with_assignments() {
        let command = Command::parse(args(&["eval", "2*x", "x=4"])).unwrap();
        assert_eq!(
            command,
            Command::Eval {
                expression: "2*x".into(),
                variables: vec![("x".into(), 4.0)],
            }
        );
    }

    #[test]
    fn no_arguments_prints_help() {
        assert_eq!(Command::parse(args(&[])).unwrap(), Command::Help);
    }

    #[test]
    fn rejects_unknown_command() {
        let error = Command::parse(args(&["nope"])).unwrap_err();
        assert!(matches!(error, CliError::Usage(message) if message.contains("unknown command")));
    }

    #[test]
    fn rejects_missing_expression() {
        assert!(Command::parse(args(&["eval"])).is_err());
    }

    #[test]
    fn rejects_invalid_assignment() {
        assert!(Command::parse(args(&["eval", "x", "x="])).is_err());
        assert!(Command::parse(args(&["eval", "x", "x=abc"])).is_err());
        assert!(Command::parse(args(&["eval", "x", "x=nan"])).is_err());
        assert!(Command::parse(args(&["eval", "x", "pi=3"])).is_err());
        assert!(Command::parse(args(&["eval", "x", "1x=3"])).is_err());
    }

    #[test]
    fn rejects_extra_arguments() {
        assert!(Command::parse(args(&["diff", "x", "x", "extra"])).is_err());
    }

    #[test]
    fn evaluates_expression() {
        let output = Command::parse(args(&["eval", "2 + 3*x^2", "x=2"]))
            .unwrap()
            .run()
            .unwrap();
        assert_eq!(output, "14");
    }

    #[test]
    fn reports_unknown_variable() {
        let error = Command::parse(args(&["eval", "x + 1"]))
            .unwrap()
            .run()
            .unwrap_err();
        assert!(matches!(
            error,
            CliError::Math(MathError::UnknownVariable(name)) if name == "x"
        ));
    }

    #[test]
    fn differentiates_symbolically() {
        let output = Command::parse(args(&["diff", "x^3 + 2*x", "x"]))
            .unwrap()
            .run()
            .unwrap();
        assert_eq!(output, "3*x^2 + 2");
    }

    #[test]
    fn solves_quadratic_with_real_roots() {
        let output = Command::parse(args(&["solve", "x^2 - 5*x + 6 = 0", "x"]))
            .unwrap()
            .run()
            .unwrap();
        assert_eq!(output, "x: degree 2\nroot 1: 2\nroot 2: 3");
    }

    #[test]
    fn solves_quadratic_with_complex_roots() {
        let output = Command::parse(args(&["solve", "x^2 + 1 = 0", "x"]))
            .unwrap()
            .run()
            .unwrap();
        assert_eq!(output, "x: degree 2\nroot 1: 0 - 1i\nroot 2: 0 + 1i");
    }

    #[test]
    fn formats_version() {
        let output = Command::parse(args(&["--version"])).unwrap().run().unwrap();
        assert_eq!(output, format!("wor-cli {}", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn expression_display_is_reused_for_diff() {
        // Guards the calc `Display` contract the CLI depends on.
        let expression: Expr = parse_expression("(x + 1)/(x - 1)").unwrap();
        assert_eq!(expression.to_string(), "(x + 1)/(x - 1)");
        let _ = evaluate(&expression, "x", 2.0).unwrap();
    }
}
