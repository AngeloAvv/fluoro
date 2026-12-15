//! The elevated one-shot helper (ADR 0002): launched by the app through UAC at Flash time with
//! a random token and a pipe name, it accepts one authenticated connection, performs one
//! Flash, reports over the pipe and exits. Windows only.

#[cfg(windows)]
fn main() {
    use fluoro_core::{serve_named_pipe, HelperArguments, HelperOutcome};

    let Some(arguments) = HelperArguments::parse(std::env::args().skip(1)) else {
        eprintln!("fluoro_helper: started without the arguments the app gives it");
        std::process::exit(2);
    };
    match serve_named_pipe(&arguments) {
        Ok(HelperOutcome::Flashed) => {}
        Ok(outcome) => {
            eprintln!("fluoro_helper: nothing to do ({outcome:?})");
            std::process::exit(3);
        }
        Err(error) => {
            eprintln!("fluoro_helper: cannot serve the pipe: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("fluoro_helper: only needed on Windows");
    std::process::exit(1);
}
