use std::process::ExitCode;

fn main() -> ExitCode {
    match wor_cli::run_from_env() {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            match error {
                wor_cli::CliError::Usage(_) => ExitCode::from(2),
                wor_cli::CliError::Math(_) => ExitCode::FAILURE,
            }
        }
    }
}
