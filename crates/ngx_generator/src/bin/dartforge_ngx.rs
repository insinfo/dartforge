//! The generator as a program of its own. See [`dartforge_ngx_generator::command`].

use std::process::ExitCode;

fn main() -> ExitCode {
    dartforge_ngx_generator::stack::on_deep_stack(run)
}

fn run() -> ExitCode {
    match dartforge_ngx_generator::command::run(std::env::args_os().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
