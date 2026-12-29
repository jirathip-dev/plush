use crate::ci_workflows::repo_root;
use crate::toml::{Value, find, read};
use std::error::Error;
use std::fs;

fn part(arg: &str) -> Option<String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./".contains(c);
    if arg.starts_with('-') || !arg.chars().all(plain) {
        return None;
    }
    Some(match arg.split_once('/') {
        Some((name, part)) => format!("crates/{name}/src/{part}"),
        None => format!("crates/{arg}/src/"),
    })
}

pub(crate) fn judged(gate: &str) -> Result<Vec<String>, String> {
    let gate = read(gate)?;
    let Some(Value::Text(run)) = find(&gate, &["run"]) else {
        return Ok(Vec::new());
    };
    Ok(parts(run))
}

fn parts(run: &str) -> Vec<String> {
    let Some(args) = run.strip_prefix("ci/mutants ") else {
        return Vec::new();
    };
    let mut parts = Vec::new();
    let mut args = args.split_whitespace();
    while let Some(arg) = args.next() {
        match (arg, part(arg)) {
            ("--unit", _) => {}
            ("--jobs", _) => drop(args.next()),
            (_, Some(part)) => parts.push(part),
            (_, None) => return Vec::new(),
        }
    }
    parts
}

#[test]
fn only_the_command_that_gatekeeper_runs_is_counted() -> Result<(), Box<dyn Error>> {
    let gate = fs::read_to_string(repo_root().join(".gatekeeper/gates/mutants-sewn.toml"))?;
    let (rest, run) = gate.split_at(gate.find("run = ").ok_or("no run")?);
    let (run, form) = (run.trim_end(), "run = \"ci/mutants plush-sewn/form\"");
    let of = |part: &str| format!("crates/plush-sewn/src/{part}");
    let all = ["form", "count", "stuff"].map(of);
    assert_eq!(judged(&gate)?, all);

    for quote in ["\"\"\"", "'''"] {
        for key in ["fix", "note", "\"run\""] {
            let hidden = format!("{key} = {quote}\n{run}\n{quote}\n");
            for told in [
                format!("{hidden}{form}\n"),
                format!("{form}\n{hidden}"),
                format!("{rest}{hidden}{form}\n"),
            ] {
                assert!(judged(&told).is_err(), "{told}");
            }
        }
    }
    for told in [
        format!("note = [\n'{run}',\n''\n]\n{form}"),
        format!("{form}\n[law]\n{run}"),
        format!("law = {{\n{run}\n}}\n{form}"),
        format!("# {run}\n{form} # {run}"),
        "\"run\" = 'ci/mutants plush-sewn/form'".to_owned(),
        "  run=\"\\u0063i/mutants plush-sewn/form\"".to_owned(),
    ] {
        assert_eq!(judged(&told)?, [of("form")], "{told}");
    }
    for told in [
        format!("[law]\n{run}"),
        format!("run = [\n{run}\n]").replace("run = \"", "\""),
        "run = true".to_owned(),
        String::new(),
    ] {
        assert_eq!(judged(&told)?, [""; 0], "{told}");
    }
    Ok(())
}
