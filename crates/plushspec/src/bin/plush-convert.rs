use plushspec::SUPPORTED_SCHEMA_VERSION;
use plushspec::convert::{self, Converted};
use std::io::Write;
use std::process::ExitCode;
use std::{env, fs, io};

const USAGE: &str = "usage: plush-convert [--check] FILE.plush.json|FILE.outfit.json...";

fn main() -> ExitCode {
    let mut files: Vec<String> = env::args().skip(1).collect();
    let check = files.first().is_some_and(|a| a == "--check");
    if check {
        files.remove(0);
    }
    if files.is_empty() || files.iter().any(|f| f.starts_with('-')) {
        say(USAGE);
        return ExitCode::from(2);
    }
    let mut failed = false;
    for file in &files {
        if let Err(why) = one(file, check) {
            say(&format!("{file}: {why}"));
            failed = true;
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn one(file: &str, check: bool) -> Result<(), String> {
    let kind = if file.ends_with(".plush.json") {
        convert::plush
    } else if file.ends_with(".outfit.json") {
        convert::outfit
    } else {
        return Err("not a .plush.json or .outfit.json file".into());
    };
    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let Converted { json, from } = kind(&text).map_err(|e| e.to_string())?;
    if check {
        return if from == SUPPORTED_SCHEMA_VERSION {
            Ok(())
        } else {
            Err(format!("version {from}, not {SUPPORTED_SCHEMA_VERSION}"))
        };
    }
    let json = format!("{json}\n");
    if json != text {
        fs::write(file, json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn say(line: &str) {
    writeln!(io::stderr(), "{line}").ok();
}
