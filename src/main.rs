use std::env;
use std::process::ExitCode;

use abidec::decode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("usage: abidec <types> <hex-data>");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.len() != 2 {
        return Err("expected two arguments".to_string());
    }

    let values = decode::decode(&args[0], &args[1]).map_err(|error| error.to_string())?;
    Ok(values
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join("\n"))
}
