use crate::yaml::{Node, push_entry};

pub(crate) fn flow(s: &str) -> Result<(Node, &str), String> {
    let s = s.trim_start();
    if let Some(rest) = s.strip_prefix('{') {
        return mapping(rest);
    }
    if let Some(rest) = s.strip_prefix('[') {
        return sequence(rest);
    }
    let (text, rest) = scalar(s, false)?;
    Ok((Node::Scalar(text), rest))
}

fn mapping(mut rest: &str) -> Result<(Node, &str), String> {
    let mut entries = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix('}') {
            return Ok((Node::Map(entries), after));
        }
        let (key, after) = scalar(rest, true)?;
        let after = after.trim_start();
        let after = after
            .strip_prefix(':')
            .ok_or_else(|| format!("no `:` after flow key `{key}`"))?;
        let (value, after) = flow(after)?;
        push_entry(&mut entries, key, value)?;
        rest = separator(after, '}')?;
    }
}

fn sequence(mut rest: &str) -> Result<(Node, &str), String> {
    let mut items = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix(']') {
            return Ok((Node::Seq(items), after));
        }
        let (item, after) = flow(rest)?;
        items.push(item);
        rest = separator(after, ']')?;
    }
}

fn separator(rest: &str, close: char) -> Result<&str, String> {
    let rest = rest.trim_start();
    if let Some(after) = rest.strip_prefix(',') {
        Ok(after)
    } else if rest.starts_with(close) {
        Ok(rest)
    } else {
        Err(format!("expected `,` or `{close}` before `{rest}`"))
    }
}

fn scalar(s: &str, is_key: bool) -> Result<(String, &str), String> {
    if s.starts_with(['"', '\'']) {
        return quoted(s);
    }
    if s.is_empty() {
        return Err("unclosed flow collection".to_string());
    }
    let end = s
        .char_indices()
        .find(|&(i, c)| {
            matches!(c, ',' | '}' | ']' | '{' | '[')
                || (is_key
                    && c == ':'
                    && s.get(i + 1..)
                        .is_none_or(|r| r.is_empty() || r.starts_with([' ', ',', '}', ']'])))
        })
        .map_or(s.len(), |(i, _)| i);
    let text = s.get(..end).unwrap_or_default().trim();
    Ok((text.to_string(), s.get(end..).unwrap_or_default()))
}

pub(crate) fn strip_comment(line: &str) -> &str {
    let mut quote = None;
    let mut prev = ' ';
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match quote {
            Some(q)
                if (q == '"' && c == '\\')
                    || (q == '\'' && c == q && chars.peek().is_some_and(|&(_, n)| n == q)) =>
            {
                chars.next();
            }
            Some(q) if c == q => quote = None,
            None if c == '#' && prev.is_whitespace() => return line.get(..i).unwrap_or(line),
            None if matches!(c, '"' | '\'') && (prev.is_whitespace() || "[{,:".contains(prev)) => {
                quote = Some(c);
            }
            _ => {}
        }
        prev = c;
    }
    line
}

pub(crate) fn quote(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

pub(crate) fn depth(text: &str) -> i64 {
    let mut quote = None;
    let mut depth = 0;
    for c in text.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '{' | '[') => depth += 1,
            (None, '}' | ']') => depth -= 1,
            _ => {}
        }
    }
    depth
}

pub(crate) fn quoted(s: &str) -> Result<(String, &str), String> {
    let mut chars = s.char_indices();
    let q = chars
        .next()
        .map(|(_, c)| c)
        .filter(|c| matches!(c, '"' | '\''));
    let q = q.ok_or_else(|| format!("`{s}` is not quoted"))?;
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        if c == q {
            let rest = s.get(i + 1..).unwrap_or_default();
            if q == '\'' && rest.starts_with('\'') {
                chars.next();
                out.push('\'');
                continue;
            }
            return Ok((out, rest));
        }
        if q == '"' && c == '\\' {
            match chars.next() {
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),
                Some((_, e)) => out.push(e),
                None => break,
            }
        } else {
            out.push(c);
        }
    }
    Err(format!("unterminated quote in `{s}`"))
}
