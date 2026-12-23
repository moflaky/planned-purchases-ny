//! The daily job: fetch, normalize, sort, check and write.

use std::process::ExitCode;

fn main() -> ExitCode {
    // Fail loudly, so a scheduled run cannot look successful while doing nothing.
    eprintln!("pipeline: not implemented yet");
    ExitCode::FAILURE
}
