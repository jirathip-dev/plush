use plushspec::convert::{self, Converted};
use plushspec::{PlushSpecError, Prop, SCENE_SCHEMA_VERSION, SUPPORTED_SCHEMA_VERSION};
use std::io::Write;
use std::process::ExitCode;
use std::{env, fs, io};

const USAGE: &str = "usage: plush-convert [--check] FILE.plush.json|FILE.outfit.json|FILE.scene.json|FILE.prop.json...";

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

type Step = fn(&str) -> Result<Converted, PlushSpecError>;

fn kind(file: &str) -> Result<(Step, u32), String> {
    if file.ends_with(".plush.json") {
        Ok((convert::plush, SUPPORTED_SCHEMA_VERSION))
    } else if file.ends_with(".outfit.json") {
        Ok((convert::outfit, SUPPORTED_SCHEMA_VERSION))
    } else if file.ends_with(".scene.json") {
        Ok((convert::scene, SCENE_SCHEMA_VERSION))
    } else if file.ends_with(".prop.json") {
        Ok((checked_prop, SUPPORTED_SCHEMA_VERSION))
    } else {
        Err("not a .plush.json, .outfit.json, .scene.json or .prop.json file".into())
    }
}

fn checked_prop(json: &str) -> Result<Converted, PlushSpecError> {
    Prop::read(json)?;
    Ok(Converted {
        json: String::new(),
        from: SUPPORTED_SCHEMA_VERSION,
    })
}

fn one(file: &str, check: bool) -> Result<(), String> {
    let (step, now) = kind(file)?;
    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let Converted { json, from } = step(&text).map_err(|e| e.to_string())?;
    if check || file.ends_with(".prop.json") {
        return if from == now {
            Ok(())
        } else {
            Err(format!("version {from}, not {now}"))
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
