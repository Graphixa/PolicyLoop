use std::{env, fs, process::ExitCode};
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 {
        return Err("Usage: policyloop-format TITLE MARKDOWN_BODY_FILE".into());
    }
    let body = fs::read_to_string(&args[2])?;
    let doc = policyloop_format::parse(&args[1], &body)?;
    println!("{}", serde_json::to_string_pretty(&doc)?);
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
