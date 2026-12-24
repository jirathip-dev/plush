use crate::ci_toolchain::packages;
use crate::ci_workflows::repo_root;
use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

fn may_hold_a_doctest(line: &str) -> bool {
    let line = line.trim_start();
    if let Some(doc) = line.strip_prefix("///").or(line.strip_prefix("//!")) {
        let indented = doc.starts_with("    ") || doc.trim_start_matches(' ').starts_with('\t');
        return doc.contains("```") || doc.contains("~~~") || indented && !doc.trim().is_empty();
    }
    let bare: String = line.split_whitespace().collect();
    !line.starts_with("//")
        && (line.starts_with("/**") || line.starts_with("/*!") || bare.contains("doc="))
}

pub(crate) fn rust_files(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(rust_files(&path)?);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    Ok(found)
}

fn doctests_under(dir: &Path, found: &mut Vec<String>) -> Result<(), Box<dyn Error>> {
    for path in rust_files(dir)? {
        for (at, line) in fs::read_to_string(&path)?.lines().enumerate() {
            if may_hold_a_doctest(line) {
                found.push(format!("{}:{}: {line}", path.display(), at + 1));
            }
        }
    }
    Ok(())
}

fn library_without_doctests(target: &Value) -> Option<&Path> {
    let kinds = target.get("kind")?.as_array()?;
    let library = kinds
        .iter()
        .any(|k| k.as_str().is_some_and(|k| k.ends_with("lib")));
    let off = !target.get("doctest")?.as_bool()?;
    let root = Path::new(target.get("src_path")?.as_str()?);
    (library && off).then_some(root.parent()?)
}

#[test]
fn a_library_that_skips_doctests_holds_none() -> Result<(), Box<dyn Error>> {
    let mut found = Vec::new();
    for package in packages(&repo_root().join("Cargo.toml"))? {
        let targets = package.get("targets").and_then(Value::as_array);
        for target in targets.ok_or("no targets")? {
            if let Some(src) = library_without_doctests(target) {
                doctests_under(src, &mut found)?;
            }
        }
    }
    assert!(
        found.is_empty(),
        "cargo would never run these: remove `doctest = false` from the crate's Cargo.toml\n{}",
        found.join("\n")
    );
    Ok(())
}

#[test]
fn every_spelling_of_a_doctest_is_seen() {
    for line in [
        "/// ```",
        "    //! ```no_run",
        "/// ~~~",
        "/// - item ```",
        "///     let x = 1;",
        "///\tlet x = 1;",
        "/** a block",
        "/*! a block",
        "#![doc = include_str!(\"../README.md\")]",
        "#[cfg_attr(docsrs, doc=\"text\")]",
    ] {
        assert!(may_hold_a_doctest(line), "{line}");
    }
    for line in [
        "/// Plain words with `code`.",
        "///",
        "// a note: doc = none",
        "#[doc(hidden)]",
        "let x = 1;",
    ] {
        assert!(!may_hold_a_doctest(line), "{line}");
    }
}
