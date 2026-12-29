use crate::doctests::rust_files;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

pub(crate) type Files = BTreeMap<String, String>;

const RUN_HERE: [&str; 2] = ["#[cfg(test)]", "#[cfg(not(target_family = \"wasm\"))]"];

pub(crate) fn crate_files(root: &Path) -> Result<Files, Box<dyn Error>> {
    let mut files = Files::new();
    for path in rust_files(&root.join("crates"))? {
        let name = path.strip_prefix(root)?.display().to_string();
        files.insert(name, fs::read_to_string(&path)?);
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

pub(super) fn code(text: &str) -> String {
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

pub(super) fn declared<'a>(text: &'a str, module: &str) -> Option<Vec<&'a str>> {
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

pub(super) fn conditions<'a>(files: &'a Files, path: &str) -> Option<Vec<&'a str>> {
    let (source, module) = path.strip_suffix(".rs")?.split_once("/tests/")?;
    let outer = files.get(&format!("{source}.rs"));
    let outer = outer.or_else(|| files.get(&format!("{source}/mod.rs")))?;
    let inner = files.get(&format!("{source}/tests.rs")).unwrap_or(outer);
    let own = declared(inner, module)?;
    Some([declared(outer, "tests")?, own].concat())
}

fn holds_a_property(text: &str) -> bool {
    let code = code(text);
    let mut depth = 0_usize;
    let mut random = false;
    let mut own = Vec::new();
    for line in code.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if line.starts_with("#![cfg") {
            return false;
        }
        if depth == 0 {
            let opens = ["proptest! {", "proptest::proptest! {"].contains(&line);
            random = opens && own.is_empty();
        }
        if random && depth == 1 && line.starts_with("fn ") && own == ["#[test]"] {
            return true;
        }
        if line.starts_with("#[") {
            own.push(line);
        } else {
            own.clear();
        }
        depth = (depth + line.matches('{').count()).saturating_sub(line.matches('}').count());
    }
    false
}

pub(crate) fn runs(files: &Files, path: &str) -> bool {
    let conditions = conditions(files, path);
    conditions.is_some_and(|own| own.iter().all(|own| RUN_HERE.contains(own)))
        && files.get(path).is_some_and(|text| holds_a_property(text))
}

#[test]
fn only_a_property_that_a_test_run_reaches_is_counted() {
    let whole = "proptest! {\n    #![proptest_config(config())]\n\n    #[test]\n    fn a(x in 0..1) {\n    }\n}";
    let lead = "fn b() {\n    let c = ['{', '\\'', '\"'];\n    /* { /* */ { */ f::<'_>(\"{ // \\\"\"); // {\n}\n";
    for text in [
        whole.to_owned(),
        format!("{lead}{whole}"),
        format!("proptest::{whole}"),
    ] {
        assert!(holds_a_property(&text), "{text}");
    }
    let test = "#[test]\nfn b() {\n}";
    for text in [
        String::new(),
        "proptest! {}".to_owned(),
        "proptest! {\n    #![proptest_config(config())]\n}".to_owned(),
        format!("proptest! {{}}\n{test}"),
        format!("proptest! {{\n}}\n{test}"),
        whole.replace("#[test]", ""),
        whole.replace("#[test]", "// #[test]"),
        whole.replace("#[test]", "#[test]\n    #[ignore]"),
        whole.replace("#[test]", "#[cfg(any())]\n    #[test]"),
        format!("#[cfg(any())]\n{whole}"),
        format!("#![cfg(any())]\n{whole}"),
        format!("/*\n{whole}\n*/"),
        format!("const X: &str = \"\n{}\n\";", whole.replace('"', "")),
    ] {
        assert!(!holds_a_property(&text), "{text}");
    }
}
