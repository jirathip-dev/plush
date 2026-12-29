use crate::toml::{Entry, Value, find};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const CONFIG: &str = ".gatekeeper/config.toml";

pub(crate) type Gate = (PathBuf, String);

pub(crate) fn gate_files(root: &Path) -> Result<Vec<Gate>, Box<dyn Error>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root.join(".gatekeeper/gates"))? {
        let path = entry?.path();
        let text = fs::read_to_string(&path)?;
        files.push((path, text));
    }
    Ok(files)
}

fn on(config: &[Entry], gate: &str) -> bool {
    !config
        .iter()
        .any(|(key, _)| key.starts_with(&["off".to_owned(), gate.to_owned()]))
}

fn name(path: &Path) -> Option<&str> {
    let toml = path.extension().is_some_and(|kind| kind == "toml");
    path.file_stem()?.to_str().filter(|_| toml)
}

pub(crate) fn active<'a>(config: &[Entry], files: &'a [Gate]) -> Vec<&'a Gate> {
    let on = |name: &str| on(config, &format!("local/{name}"));
    let active = |(path, _): &&Gate| name(path).is_some_and(on);
    files.iter().filter(active).collect()
}

pub(crate) fn rust_globs<'a>(config: &'a [Entry], files: &[Gate], gate: &str) -> Vec<&'a str> {
    let packs = find(config, &["packs"]).map(Value::texts);
    let replaced = files.iter().any(|(path, _)| name(path) == Some(gate));
    let used = packs.unwrap_or_default().contains(&"rust");
    if replaced || !used || !on(config, &format!("rust/{gate}")) {
        return Vec::new();
    }
    let globs = find(config, &["rust", gate, "paths"]).map(Value::texts);
    globs.unwrap_or_default()
}
