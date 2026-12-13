use std::io::IsTerminal;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let interactive = args.first().is_some_and(|argument| argument == "tui")
        || (args.is_empty() && std::io::stdout().is_terminal());

    if interactive {
        return match wor_cli::tui::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }

    match wor_cli::Command::parse(args).and_then(|command| command.run()) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            match error {
                wor_cli::CliError::Usage(_) => ExitCode::from(2),
                wor_cli::CliError::Math(_) | wor_cli::CliError::Agent(_) => ExitCode::FAILURE,
            }
        }
    }
}
