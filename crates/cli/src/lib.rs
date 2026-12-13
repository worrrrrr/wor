//! Command-line front end for WOR.
//!
//! This crate parses arguments, calls the owning library crates, and formats
//! their results. Calculation logic lives in `wor-calc`; nothing here should
//! duplicate it.

use std::collections::HashMap;
use std::fmt;

use wor_agent::{Agent, AgentError, Config, OpenAiTransport, ToolSet};
use wor_calc::{MathError, Root, differentiate, parse_expression, solve_equation};

pub mod tui;

/// Usage text shown by `wor-cli help` and on argument errors.
pub const USAGE: &str = "\
WOR command-line tools

Usage:
  wor-cli eval <expression> [name=value ...]
  wor-cli diff <expression> <variable>
  wor-cli solve <equation> <variable>
  wor-cli agent ask <prompt> [--model <name>] [--base-url <url>] [--max-steps <n>]
  wor-cli tui
  wor-cli help
  wor-cli --version

Examples:
  wor-cli eval \"2 + 3 * x^2\" x=2
  wor-cli diff \"x^3 + 2*x\" x
  wor-cli solve \"x^2 - 5*x + 6 = 0\" x
  wor-cli agent ask \"what is in README.md?\"

Quote expressions that contain spaces. Assignments such as `x=2` give a
variable a numeric value for `eval`. Constants `pi` and `e` are built in and
cannot be assigned.

`agent ask` calls an OpenAI-compatible endpoint using WOR_API_KEY,
WOR_BASE_URL (default https://api.deepseek.com/v1), and WOR_MODEL (default
deepseek-flash), with read-only tools confined to the current directory.";

/// System prompt used by `agent ask`.
pub const AGENT_SYSTEM_PROMPT: &str = "\
You are wor, a local assistant. Use the provided read-only tools when you need
facts from the workspace: read files and list directories instead of guessing.
You cannot write files, run commands, or reach the network. Keep answers short
and say plainly when something is unknown.";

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
    /// Run one agent loop and print the final answer.
    Agent {
        prompt: String,
        model: Option<String>,
        base_url: Option<String>,
        max_steps: Option<usize>,
    },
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
    /// The agent run failed. The process should exit with status 1.
    Agent(AgentError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}\n\n{USAGE}"),
            Self::Math(error) => write!(f, "error: {error}"),
            Self::Agent(error) => write!(f, "error: {error}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<MathError> for CliError {
    fn from(error: MathError) -> Self {
        Self::Math(error)
    }
}

impl From<AgentError> for CliError {
    fn from(error: AgentError) -> Self {
        Self::Agent(error)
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
            "agent" => parse_agent(args),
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
            Self::Agent {
                prompt,
                model,
                base_url,
                max_steps,
            } => {
                let config = Config::from_env()?.with_overrides(model, base_url, max_steps)?;
                let transport = OpenAiTransport::new(&config);
                let tools = ToolSet::builtin(
                    std::env::current_dir()
                        .map_err(|error| AgentError::Input(error.to_string()))?,
                );
                let agent = Agent::new(&transport, &tools, &config.model, config.max_steps)?;
                let outcome = wor_agent::block_on(agent.run(AGENT_SYSTEM_PROMPT, &prompt))??;
                if !outcome.step_limit_hit {
                    return Ok(outcome.text);
                }
                let mut output = outcome.text;
                if !output.is_empty() {
                    output.push('\n');
                }
                output.push_str(&format!(
                    "[step limit reached after {} model calls]",
                    config.max_steps
                ));
                Ok(output)
            }
            Self::Help => Ok(USAGE.to_string()),
            Self::Version => Ok(format!("wor-cli {}", env!("CARGO_PKG_VERSION"))),
        }
    }

    fn usage(message: impl Into<String>) -> CliError {
        CliError::Usage(message.into())
    }
}

/// Parse `agent ask <prompt>` with optional overrides.
fn parse_agent(mut args: impl Iterator<Item = String>) -> Result<Command, CliError> {
    match args.next().as_deref() {
        Some("ask") => {}
        Some(other) => {
            return Err(CliError::Usage(format!(
                "unknown agent command `{other}`; try `agent ask <prompt>`"
            )));
        }
        None => {
            return Err(CliError::Usage(
                "agent needs a subcommand; try `agent ask <prompt>`".into(),
            ));
        }
    }

    let mut prompt = None;
    let mut model = None;
    let mut base_url = None;
    let mut max_steps = None;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--model" => model = Some(flag_value(&mut args, "--model")?),
            "--base-url" => base_url = Some(flag_value(&mut args, "--base-url")?),
            "--max-steps" => {
                let value = flag_value(&mut args, "--max-steps")?;
                let steps = value
                    .parse::<usize>()
                    .map_err(|_| CliError::Usage(format!("`{value}` is not a step count")))?;
                if steps == 0 {
                    return Err(CliError::Usage("--max-steps must be at least 1".into()));
                }
                max_steps = Some(steps);
            }
            flag if flag.starts_with("--") => {
                return Err(CliError::Usage(format!(
                    "unknown option `{flag}` for `agent ask`"
                )));
            }
            _ => {
                if prompt.replace(argument).is_some() {
                    return Err(CliError::Usage(
                        "agent ask takes one prompt; quote it as a single argument".into(),
                    ));
                }
            }
        }
    }

    Ok(Command::Agent {
        prompt: prompt.ok_or_else(|| CliError::Usage("agent ask needs a prompt".into()))?,
        model,
        base_url,
        max_steps,
    })
}

fn flag_value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, CliError> {
    args.next()
        .ok_or_else(|| CliError::Usage(format!("{flag} needs a value")))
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
    fn parses_agent_ask_with_overrides() {
        let command = Command::parse(args(&[
            "agent",
            "ask",
            "what is in README?",
            "--model",
            "deepseek-flash",
            "--base-url",
            "http://127.0.0.1:11434/v1",
            "--max-steps",
            "3",
        ]))
        .unwrap();
        assert_eq!(
            command,
            Command::Agent {
                prompt: "what is in README?".into(),
                model: Some("deepseek-flash".into()),
                base_url: Some("http://127.0.0.1:11434/v1".into()),
                max_steps: Some(3),
            }
        );
    }

    #[test]
    fn agent_ask_defaults_come_from_the_agent_crate() {
        let command = Command::parse(args(&["agent", "ask", "hi"])).unwrap();
        assert_eq!(
            command,
            Command::Agent {
                prompt: "hi".into(),
                model: None,
                base_url: None,
                max_steps: None,
            }
        );
    }

    #[test]
    fn rejects_bad_agent_invocations() {
        for argv in [
            vec!["agent"],
            vec!["agent", "run", "hi"],
            vec!["agent", "ask"],
            vec!["agent", "ask", "hi", "extra"],
            vec!["agent", "ask", "hi", "--max-steps", "0"],
            vec!["agent", "ask", "hi", "--max-steps", "many"],
            vec!["agent", "ask", "hi", "--model"],
            vec!["agent", "ask", "hi", "--wat"],
        ] {
            assert!(
                Command::parse(args(&argv)).is_err(),
                "expected a usage error for {argv:?}"
            );
        }
    }

    #[test]
    fn expression_display_is_reused_for_diff() {
        // Guards the calc `Display` contract the CLI depends on.
        let expression: Expr = parse_expression("(x + 1)/(x - 1)").unwrap();
        assert_eq!(expression.to_string(), "(x + 1)/(x - 1)");
        let _ = evaluate(&expression, "x", 2.0).unwrap();
    }
}
