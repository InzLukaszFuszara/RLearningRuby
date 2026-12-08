use rlearningruby::NeuralRubyApplication;
use std::{env, io, process::ExitCode};

const USAGE: &str =
    "Usage:\n  rlearningruby neuralruby-path\n  rlearningruby neuralruby -- [ARG ...]";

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
    let mut args = env::args_os().skip(1);
    match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--help" | "-h") if args.len() == 0 => println!("{USAGE}"),
        Some("neuralruby-path") if args.len() == 0 => {
            let application = NeuralRubyApplication::from_env()?;
            println!("{}", application.executable().display());
        }
        Some("neuralruby") if args.next().as_deref() == Some("--".as_ref()) => {
            let application = NeuralRubyApplication::from_env()?;
            let status = application.command().args(args).status()?;
            if !status.success() {
                eprintln!("rlearningruby: NeuralRuby exited with {status}");
                return Ok(status
                    .code()
                    .and_then(|code| u8::try_from(code).ok())
                    .map_or(ExitCode::FAILURE, ExitCode::from));
            }
        }
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
    }
    Ok(ExitCode::SUCCESS)
}
