use std::env;
use std::process::ExitCode;

use bitfield::{decode, parse_fields, parse_value, render};

const USAGE: &str = "usage: bitfield <value> --fields a,b,c [--set-only]";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("{message}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<u8, String> {
    let mut value: Option<String> = None;
    let mut fields: Option<String> = None;
    let mut set_only = false;
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "--set-only" => set_only = true,
            "--fields" => {
                index += 1;
                let spec = args
                    .get(index)
                    .ok_or_else(|| "--fields needs a value".to_string())?;
                fields = Some(spec.clone());
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(0);
            }
            other if other.starts_with("--fields=") => {
                fields = Some(other["--fields=".len()..].to_string());
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}"));
            }
            other => {
                if value.is_some() {
                    return Err("provide exactly one value".to_string());
                }
                value = Some(other.to_string());
            }
        }
        index += 1;
    }

    let raw_value = value.ok_or_else(|| "missing value".to_string())?;
    let raw_fields = fields.ok_or_else(|| "missing --fields".to_string())?;
    let value = parse_value(&raw_value).map_err(|error| error.to_string())?;
    let names = parse_fields(&raw_fields).map_err(|error| error.to_string())?;
    let decoded = decode(value, &names);
    let output = render(&decoded, set_only);

    if output.is_empty() {
        println!("no fields set");
    } else {
        print!("{output}");
    }
    Ok(0)
}
