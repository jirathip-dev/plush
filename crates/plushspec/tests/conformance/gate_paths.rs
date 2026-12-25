use crate::ci_workflows::repo_root;
use crate::doctests::rust_files;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

fn holds_a_property(line: &str) -> bool {
    let code = |before: &str| !before.contains('"') && !before.contains("//");
    line.split_once("proptest!").is_some_and(|(b, _)| code(b))
        || line
            .split_once("property_test")
            .is_some_and(|(b, _)| code(b) && b.trim_start().starts_with("#["))
}

fn missed_by_the_gate(files: &[(PathBuf, String)]) -> Vec<String> {
    let declared = |module: &str| {
        let wanted = format!("mod {module};");
        let mut lines = files.iter().flat_map(|(_, text)| text.lines());
        lines.any(|line| line.trim_start().starts_with(&wanted))
    };
    files
        .iter()
        .filter(|(_, text)| text.lines().any(holds_a_property))
        .filter(|(path, _)| {
            let stem = path.file_stem().and_then(|s| s.to_str());
            !stem.is_some_and(|s| s.starts_with("property_") && declared(s))
        })
        .map(|(path, _)| path.display().to_string())
        .collect()
}

#[test]
fn every_property_test_is_in_a_module_the_gate_runs() -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    for path in rust_files(&repo_root().join("crates"))? {
        let text = fs::read_to_string(&path)?;
        files.push((path, text));
    }
    assert!(files.iter().any(|(_, t)| t.lines().any(holds_a_property)));
    let missed = missed_by_the_gate(&files);
    assert!(
        missed.is_empty(),
        "`rust/proptest` runs only tests with `prop` in their path: move these into a `property_*` module\n{}",
        missed.join("\n")
    );
    Ok(())
}

#[test]
fn a_property_outside_a_property_module_is_seen() {
    let file = |path: &str, text: &str| (PathBuf::from(path), text.to_string());
    let files = [
        file("tests/all.rs", "mod property_walk;\nmod walk;"),
        file("tests/all/property_walk.rs", "proptest! {"),
        file("tests/all/walk.rs", "proptest::proptest! {"),
        file("tests/all/feet.rs", "#[proptest::property_test]"),
        file("tests/property_root.rs", "proptest! {"),
        file(
            "tests/all/plain.rs",
            "// proptest! in words\nlet x = \"proptest!\";",
        ),
    ];
    let wanted = [
        "tests/all/walk.rs",
        "tests/all/feet.rs",
        "tests/property_root.rs",
    ];
    assert_eq!(missed_by_the_gate(&files), wanted);
}

fn run_twice(files: &[(PathBuf, String)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in files {
        let mut test = false;
        for line in text.lines().map(str::trim_start) {
            let module = line.strip_prefix("mod ");
            let module = module.filter(|name| !name.starts_with("property_"));
            let name = module.or(line.strip_prefix("fn ").filter(|_| test));
            let name = name.and_then(|rest| rest.split(['(', ';', ' ']).next());
            if let Some(name) = name.filter(|name| name.contains("prop")) {
                found.push(format!("{}: {name}", path.display()));
            }
            test = line.starts_with("#[") && (test || line.starts_with("#[test]"));
        }
    }
    found
}

#[test]
fn no_sewn_test_runs_in_both_test_gates() -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    for path in rust_files(&repo_root().join("crates/plush-sewn"))? {
        let text = fs::read_to_string(&path)?;
        files.push((path, text));
    }
    assert!(files.iter().any(|(_, text)| text.contains("#[test]")));
    let twice = run_twice(&files);
    assert!(
        twice.is_empty(),
        "sewn tests bake whole toys, and `rust/proptest` runs each test with `prop` in its path again: rename these\n{}",
        twice.join("\n")
    );
    Ok(())
}

#[test]
fn a_test_that_would_run_twice_is_seen() {
    let text = "mod props;\nmod property_fit;\n#[test]\n#[ignore]\nfn a_prop_fits() {\n}\nfn prop() {}\n#[test]\nfn a_hat_fits() {}";
    let files = [(PathBuf::from("tests/all.rs"), text.to_string())];
    let wanted = ["tests/all.rs: props", "tests/all.rs: a_prop_fits"];
    assert_eq!(run_twice(&files), wanted);
}
