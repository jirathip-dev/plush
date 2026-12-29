use crate::ci_workflows::repo_root;
use crate::toml::{Entry, Value, read};
use std::error::Error;
use std::fs;

const PROOFS: [&str; 2] = [
    "crates/plushspec/src/proofs/**",
    "crates/plushspec/src/**/proofs.rs",
];

const NO_DEVICE: [&str; 1] =
    [r"sewn/src/stuff/palette\.rs.*(replace Fabrics::(of|set)|replace upload)"];

fn allowed() -> Vec<Entry> {
    let text = |text: &str| Value::Text(text.to_owned());
    let list = |items: &[&str]| Value::List(items.iter().copied().map(text).collect());
    let at = |key: &str, value: Value| (vec![key.to_owned()], value);
    vec![
        at("test_tool", text("nextest")),
        at("exclude_globs", list(&PROOFS)),
        at("exclude_re", list(&NO_DEVICE)),
    ]
}

#[test]
fn nothing_but_proofs_and_the_device_is_kept_from_the_mutant_gates() -> Result<(), Box<dyn Error>> {
    let config = fs::read_to_string(repo_root().join(".cargo/mutants.toml"))?;
    let why = "any other setting here can hide mutants from every gate";
    assert_eq!(read(&config)?, allowed(), "{why}");
    Ok(())
}

#[test]
fn an_exclusion_is_seen_however_toml_spells_it() -> Result<(), Box<dyn Error>> {
    let config = fs::read_to_string(repo_root().join(".cargo/mutants.toml"))?;
    let file = "crates/plush-sewn/src/form/solid.rs";
    let first = "exclude_globs = [";
    assert!(config.contains(first), "{config}");
    let added = [
        format!("'{file}'"),
        format!("\"{file}\""),
        format!("# why\n  '{file}'"),
        format!("\"\"\"{file}\"\"\""),
        format!("'''{file}'''"),
        file.replace("crates", "\"\\u0063rates") + "\"",
    ];
    for item in added {
        let changed = config.replace(first, &format!("{first}{item}, "));
        assert_ne!(read(&changed), Ok(allowed()), "{item}");
    }
    for line in [
        format!("examine_globs = ['{file}']"),
        format!("\"exclude_globs\" = ['{file}']"),
        "skip_calls_defaults = true".to_owned(),
        format!("[more]\nexclude_re = ['{file}']"),
    ] {
        let changed = format!("{config}\n{line}\n");
        assert_ne!(read(&changed), Ok(allowed()), "{line}");
    }
    let commented = config.replace(first, &format!("# '{file}'\n{first}"));
    assert_eq!(read(&commented)?, allowed());
    Ok(())
}
