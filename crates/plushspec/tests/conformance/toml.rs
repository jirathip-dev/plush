use std::str::Chars;

pub(crate) type Entry = (Vec<String>, Value);

type Read<'a, T> = Result<(T, &'a str), String>;

#[derive(Debug, PartialEq)]
pub(crate) enum Value {
    Text(String),
    Bare(String),
    List(Vec<Value>),
    Table(Vec<Entry>),
}

impl Value {
    pub(crate) fn texts(&self) -> Vec<&str> {
        match self {
            Value::Text(text) => vec![text],
            Value::List(items) => items.iter().flat_map(Value::texts).collect(),
            Value::Bare(_) | Value::Table(_) => Vec::new(),
        }
    }
}

pub(crate) fn find<'a>(entries: &'a [Entry], path: &[&str]) -> Option<&'a Value> {
    let found = entries.iter().find(|(key, _)| key == path);
    found.map(|(_, value)| value)
}

pub(crate) fn read(text: &str) -> Result<Vec<Entry>, String> {
    let mut table = Vec::new();
    let mut entries = Vec::new();
    let mut rest = skip(text);
    while !rest.is_empty() {
        if let Some(header) = rest.strip_prefix('[') {
            let (many, header) = match header.strip_prefix('[') {
                Some(header) => ("]]", header),
                None => ("]", header),
            };
            let (path, after) = key(header)?;
            table = path;
            rest = after
                .strip_prefix(many)
                .ok_or_else(|| format!("no `{many}` before `{after}`"))?;
        } else {
            let (entry, after) = pair(rest)?;
            flatten(&table, entry, &mut entries);
            rest = after;
        }
        rest = rest.trim_start_matches([' ', '\t', '\r']);
        if !rest.is_empty() && !rest.starts_with(['\n', '#']) {
            return Err(format!("expected a new line before `{rest}`"));
        }
        rest = skip(rest);
    }
    Ok(entries)
}

fn flatten(table: &[String], (key, value): Entry, out: &mut Vec<Entry>) {
    let path = [table, &key].concat();
    match value {
        Value::Table(entries) => {
            for entry in entries {
                flatten(&path, entry, out);
            }
        }
        value => out.push((path, value)),
    }
}

fn skip(mut rest: &str) -> &str {
    loop {
        rest = rest.trim_start();
        let Some(comment) = rest.strip_prefix('#') else {
            return rest;
        };
        rest = comment.split_once('\n').map_or("", |(_, next)| next);
    }
}

fn pair(rest: &str) -> Read<'_, Entry> {
    let (key, after) = key(rest)?;
    let after = after
        .strip_prefix('=')
        .ok_or_else(|| format!("no `=` before `{after}`"))?;
    let (value, after) = value(after.trim_start())?;
    Ok(((key, value), after))
}

fn key(mut rest: &str) -> Read<'_, Vec<String>> {
    let mut parts = Vec::new();
    loop {
        rest = rest.trim_start();
        let (part, after) = if rest.starts_with(['"', '\'']) {
            text(rest)?
        } else {
            word(rest, "-_")?
        };
        parts.push(part);
        rest = after.trim_start();
        match rest.strip_prefix('.') {
            Some(next) => rest = next,
            None => return Ok((parts, rest)),
        }
    }
}

fn value(rest: &str) -> Read<'_, Value> {
    if let Some(rest) = rest.strip_prefix('[') {
        let (items, after) = items(rest, ']', value)?;
        return Ok((Value::List(items), after));
    }
    if let Some(rest) = rest.strip_prefix('{') {
        let (entries, after) = items(rest, '}', pair)?;
        return Ok((Value::Table(entries), after));
    }
    if rest.starts_with(['"', '\'']) {
        return text(rest).map(|(text, after)| (Value::Text(text), after));
    }
    word(rest, "-_+.:").map(|(word, after)| (Value::Bare(word), after))
}

fn items<'a, T>(
    mut rest: &'a str,
    close: char,
    read: impl Fn(&'a str) -> Read<'a, T>,
) -> Read<'a, Vec<T>> {
    let mut found = Vec::new();
    loop {
        rest = skip(rest);
        if let Some(after) = rest.strip_prefix(close) {
            return Ok((found, after));
        }
        let (item, after) = read(rest)?;
        found.push(item);
        rest = skip(after);
        match rest.strip_prefix(',') {
            Some(next) => rest = next,
            None if rest.starts_with(close) => {}
            None => return Err(format!("expected `,` or `{close}` before `{rest}`")),
        }
    }
}

fn word<'a>(rest: &'a str, signs: &str) -> Read<'a, String> {
    let after = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || signs.contains(c));
    match rest.strip_suffix(after) {
        Some(word) if !word.is_empty() => Ok((word.to_owned(), after)),
        _ => Err(format!("expected a word before `{rest}`")),
    }
}

fn text(from: &str) -> Read<'_, String> {
    if from.starts_with("\"\"\"") || from.starts_with("'''") {
        return Err(format!("a text of many lines is not read here: `{from}`"));
    }
    let mut chars = from.chars();
    let quote = chars.next();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            c if Some(c) == quote => return Ok((out, chars.as_str())),
            '\n' => break,
            '\\' if quote == Some('"') => out.push(escaped(&mut chars)?),
            c => out.push(c),
        }
    }
    Err(format!("no end of the text in `{from}`"))
}

fn escaped(chars: &mut Chars) -> Result<char, String> {
    let digits = match chars.next() {
        Some(c @ ('"' | '\\')) => return Ok(c),
        Some('n') => return Ok('\n'),
        Some('t') => return Ok('\t'),
        Some('u') => 4,
        Some('U') => 8,
        c => return Err(format!("no such escape: {c:?}")),
    };
    let code: String = chars.take(digits).collect();
    let read = u32::from_str_radix(&code, 16).ok().and_then(char::from_u32);
    read.ok_or_else(|| format!("no such letter: {code}"))
}

#[test]
fn every_spelling_of_a_setting_is_read_alike() {
    for text in [
        "[off]\n\"rust/mutants\" = \"why\"",
        "[ 'off' ] # a table\n\n  'rust/mutants'='why' # so",
        "off.\"rust/mutants\" = \"why\"",
        "off . 'rust\\u002fmutants' = \"why\"\noff.\"rust\\u002Fmutants\" = \"\\u0077hy\"",
        "off = { \"rust/mutants\" = 'why' }",
        "off = {\n  # so\n  \"rust/mutants\" = 'why',\n}",
        "[[off]]\r\n\"rust/mutants\" = \"why\"\r\n",
    ] {
        let read = read(text).unwrap_or_default();
        let found = find(&read, &["off", "rust/mutants"]);
        assert_eq!(found.map(Value::texts), Some(vec!["why"]), "{text}");
    }
}

#[test]
fn values_of_every_kind_are_read() -> Result<(), String> {
    let entries = read("a = -1.5\nb = [ 'x#', [\"y\"], # z\n true, ]\n[c]\nd = {}\ne = []")?;
    let bare = |text: &str| Value::Bare(text.to_owned());
    assert_eq!(find(&entries, &["a"]), Some(&bare("-1.5")));
    let b = find(&entries, &["b"]).ok_or("no b")?;
    assert_eq!(b.texts(), ["x#", "y"]);
    assert_eq!(find(&entries, &["c", "e"]), Some(&Value::List(Vec::new())));
    assert_eq!(entries.len(), 3);
    Ok(())
}

#[test]
fn what_is_not_understood_is_refused() {
    for text in [
        "a",
        "a = ",
        "a = 1 b = 2",
        "a = \"x",
        "a = \"x\ny\"",
        "a = \"\"\"x\"\"\"",
        "a = '''x'''",
        "a = \"\\q\"",
        "a = \"\\ud800\"",
        "a = [1 2]",
        "a = [1",
        "a = { b = 1",
        "[a",
        "[[a]",
        "[a] b = 1",
        "= 1",
        "a. = 1",
    ] {
        assert!(read(text).is_err(), "{text}");
    }
}
