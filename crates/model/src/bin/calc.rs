use anyhow::Result;
use clap::Parser;

/// Evaluate an arithmetic expression exactly as the tool-call resolver does.
#[derive(Parser, Debug)]
#[command(
    name = "calc",
    version,
    about = "Safe arithmetic evaluator used by [[calc:...]]"
)]
struct Args {
    /// Expression, e.g. "9.8 - 9.11"
    expression: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let value = wor_model::calc::eval(&args.expression)?;
    println!("{}", wor_model::calc::format_number(value));
    Ok(())
}
