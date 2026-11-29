mod cli;
mod terminal;

use std::process::ExitCode;

fn main() -> ExitCode {
    match cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("chaotica-tui: {error}");
            ExitCode::FAILURE
        }
    }
}
