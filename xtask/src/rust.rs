use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

pub type Files = BTreeMap<String, String>;

pub fn rust_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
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

pub fn crate_files(root: &Path) -> io::Result<Files> {
    let mut files = Files::new();
    for path in rust_files(&root.join("crates"))? {
        let name = path.strip_prefix(root).unwrap_or(&path);
        files.insert(name.display().to_string(), fs::read_to_string(&path)?);
    }
    Ok(files)
}

fn comment(rest: &str) -> usize {
    let mut depth = 0_usize;
    for (at, _) in rest.char_indices() {
        let (before, after) = rest.split_at(at);
        if after.starts_with("/*") && !before.ends_with("*/*") {
            depth += 1;
        } else if before.len() > 2 && before.ends_with("*/") {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return at;
            }
        }
    }
    rest.len()
}

fn quoted(rest: &str, quote: char) -> usize {
    let mut escaped = false;
    for (at, c) in rest.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == quote => return at + 1,
            _ => {}
        }
    }
    rest.len()
}

fn words(rest: &str) -> usize {
    let mut next = rest.chars().skip(1);
    let letter = next.next() == Some('\\') || next.next() == Some('\'');
    match rest.chars().next() {
        Some('/') if rest.starts_with("//") => rest.find('\n').unwrap_or(rest.len()),
        Some('/') if rest.starts_with("/*") => comment(rest),
        Some('"') => quoted(rest, '"'),
        Some('\'') if letter => quoted(rest, '\''),
        _ => 0,
    }
}

#[must_use]
pub fn code(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let words = words(rest);
        let (own, after) = rest.split_at(words.max(c.len_utf8()));
        out.extend(own.chars().filter(|c| words == 0 || *c == '\n'));
        rest = after;
    }
    out
}

pub fn declared<'a>(text: &'a str, module: &str) -> Option<Vec<&'a str>> {
    let code = code(text);
    let mut own = Vec::new();
    for (whole, line) in text.lines().zip(code.lines().map(str::trim)) {
        let shown = ["pub(crate) ", "pub(super) ", "pub "];
        let item = shown.iter().find_map(|word| line.strip_prefix(word));
        let item = item.unwrap_or(line).strip_prefix("mod ");
        let rest = item.and_then(|item| item.strip_prefix(module));
        if rest.is_some_and(|rest| rest.starts_with([';', ' '])) {
            return Some(own);
        }
        if line.starts_with("#[") {
            own.push(whole.trim());
        } else if !line.is_empty() {
            own.clear();
        }
    }
    None
}

#[must_use]
pub fn conditions<'a>(files: &'a Files, path: &str) -> Option<Vec<&'a str>> {
    let (source, module) = path.strip_suffix(".rs")?.split_once("/tests/")?;
    let outer = files.get(&format!("{source}.rs"));
    let outer = outer.or_else(|| files.get(&format!("{source}/mod.rs")));
    let outer = outer.or_else(|| files.get(&format!("{source}/lib.rs")))?;
    let inner = files.get(&format!("{source}/tests.rs")).unwrap_or(outer);
    let own = declared(inner, module)?;
    Some([declared(outer, "tests")?, own].concat())
}
