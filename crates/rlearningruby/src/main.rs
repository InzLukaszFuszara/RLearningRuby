use std::{env, io, process::Command, process::ExitCode};

const USAGE: &str = "Usage: rlearningruby [compatibility|benchmark]\n\
    Use the installed Ruby and the neural_ruby and rlearning_ruby gems.\n\
    Set RLEARNINGRUBY_RUBY to select a different Ruby executable.";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("rlearningruby: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<ExitCode> {
    let mut args = env::args();
    let argument = args.nth(1);
    let command = match argument.as_deref() {
        Some("--help" | "-h") if args.len() == 0 => {
            println!("{USAGE}");
            return Ok(ExitCode::SUCCESS);
        }
        Some(command @ ("compatibility" | "benchmark")) if args.len() == 0 => command,
        None => "compatibility",
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
    };
    let ruby = env::var_os("RLEARNINGRUBY_RUBY").unwrap_or_else(|| "ruby".into());
    let status = Command::new(&ruby)
        .args([
            "-rrlearning_ruby/diagnostics",
            "-e",
            "exit RLearningRuby::Diagnostics.run(ARGV.fetch(0))",
            "--",
            command,
        ])
        .status()
        .map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("could not start {}: {error}", ruby.to_string_lossy()),
            )
        })?;
    Ok(status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .map_or(ExitCode::FAILURE, ExitCode::from))
}
