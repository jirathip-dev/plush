use crate::yaml_flow::{depth, quote, quoted, strip_comment};

#[derive(Debug, PartialEq)]
pub enum Node {
    Scalar(String),
    Map(Vec<(String, Node)>),
    Seq(Vec<Node>),
}

pub const EMPTY: &Node = &Node::Map(Vec::new());

impl Node {
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Node> {
        self.entries()
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    #[must_use]
    pub fn entries(&self) -> &[(String, Node)] {
        match self {
            Node::Map(entries) => entries,
            _ => &[],
        }
    }

    #[must_use]
    pub fn scalar(&self) -> Option<&str> {
        match self {
            Node::Scalar(text) => Some(text),
            _ => None,
        }
    }
}

struct Line {
    indent: usize,
    text: String,
}

pub fn parse(text: &str) -> Result<Node, String> {
    let mut parser = Parser {
        lines: logical_lines(text),
        pos: 0,
    };
    let node = parser.node()?;
    match parser.lines.get(parser.pos) {
        Some(line) => Err(format!("unexpected line `{}`", line.text)),
        None => Ok(node),
    }
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn logical_lines(text: &str) -> Vec<Line> {
    let raw: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut next = 0;
    while let Some(line) = raw.get(next) {
        next += 1;
        let body = strip_comment(line).trim();
        if body.is_empty() || body == "---" {
            continue;
        }
        let mut indent = indent(line);
        let mut body = body;
        while let Some(rest) = body.strip_prefix("- ").or((body == "-").then_some("")) {
            out.push(Line {
                indent,
                text: "-".to_string(),
            });
            let trimmed = rest.trim_start();
            indent += body.len() - trimmed.len();
            body = trimmed;
        }
        if body.is_empty() {
            continue;
        }
        let value = split_key(body).map_or(body, |(_, v)| v);
        let prefix = body.get(..body.len() - value.len()).unwrap_or_default();
        let mut text = body.to_string();
        if is_block_indicator(value) {
            let mut lines = Vec::new();
            while let Some(more) = raw
                .get(next)
                .filter(|l| l.trim().is_empty() || self::indent(l) > indent)
            {
                lines.push(more.trim());
                next += 1;
            }
            text = format!("{prefix}{}", quote(&lines.join("\n")));
        } else if value.starts_with(['{', '[']) {
            while depth(&text) > 0 {
                let Some(more) = raw.get(next) else { break };
                text = format!("{text} {}", strip_comment(more).trim());
                next += 1;
            }
        }
        out.push(Line { indent, text });
    }
    out
}

fn is_block_indicator(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(|c| c == '|' || c == '>')
        && chars.all(|c| c == '+' || c == '-' || c.is_ascii_digit())
}

fn split_key(text: &str) -> Option<(&str, &str)> {
    if text.starts_with(['{', '[']) {
        return None;
    }
    let start = if text.starts_with(['"', '\'']) {
        text.len() - quoted(text).ok()?.1.len()
    } else {
        0
    };
    let tail = text.get(start..)?;
    let (at, _) = tail.char_indices().find(|&(i, c)| {
        c == ':'
            && tail
                .get(i + 1..)
                .is_none_or(|r| r.is_empty() || r.starts_with(char::is_whitespace))
    })?;
    Some((
        text.get(..start + at)?.trim(),
        text.get(start + at + 1..)?.trim(),
    ))
}

fn key(raw: &str) -> Result<String, String> {
    if raw.starts_with(['"', '\'']) {
        let (key, rest) = quoted(raw)?;
        return if rest.trim().is_empty() {
            Ok(key)
        } else {
            Err(format!("bad key `{raw}`"))
        };
    }
    Ok(raw.to_string())
}

fn inline(text: &str) -> Result<Node, String> {
    if text.starts_with(['&', '*', '!', '|', '>', '%', '@', '`']) {
        return Err(format!("unsupported YAML `{text}`"));
    }
    if !text.starts_with(['{', '[', '"', '\'']) {
        return Ok(Node::Scalar(text.to_string()));
    }
    let (node, rest) = crate::yaml_flow::flow(text)?;
    if rest.trim().is_empty() {
        Ok(node)
    } else {
        Err(format!("trailing `{rest}` after `{text}`"))
    }
}

pub(crate) fn push_entry(
    entries: &mut Vec<(String, Node)>,
    key: String,
    node: Node,
) -> Result<(), String> {
    if entries.iter().any(|(k, _)| *k == key) {
        return Err(format!("duplicate key `{key}`"));
    }
    entries.push((key, node));
    Ok(())
}

struct Parser {
    lines: Vec<Line>,
    pos: usize,
}

impl Parser {
    fn peek(&self, pred: impl Fn(&Line) -> bool) -> Option<&Line> {
        self.lines.get(self.pos).filter(|l| pred(l))
    }

    fn node(&mut self) -> Result<Node, String> {
        let Some(line) = self.lines.get(self.pos) else {
            return Ok(Node::Scalar(String::new()));
        };
        let (indent, text) = (line.indent, line.text.clone());
        if text == "-" {
            return self.seq(indent);
        }
        if split_key(&text).is_some() {
            return self.map(indent);
        }
        self.pos += 1;
        self.leaf(&text, indent)
    }

    fn leaf(&self, text: &str, indent: usize) -> Result<Node, String> {
        if let Some(more) = self.peek(|l| l.indent > indent) {
            return Err(format!("unsupported multi-line value `{}`", more.text));
        }
        inline(text)
    }

    fn map(&mut self, indent: usize) -> Result<Node, String> {
        let mut entries = Vec::new();
        while let Some(line) = self.peek(|l| l.indent == indent && l.text != "-") {
            let text = line.text.clone();
            let (raw, value) = split_key(&text).ok_or_else(|| format!("no key in `{text}`"))?;
            self.pos += 1;
            let node = if !value.is_empty() {
                self.leaf(value, indent)?
            } else if self.peek(|l| l.indent > indent).is_some() {
                self.node()?
            } else if self.peek(|l| l.indent == indent && l.text == "-").is_some() {
                self.seq(indent)?
            } else {
                Node::Scalar(String::new())
            };
            push_entry(&mut entries, key(raw)?, node)?;
        }
        Ok(Node::Map(entries))
    }

    fn seq(&mut self, indent: usize) -> Result<Node, String> {
        let mut items = Vec::new();
        while self.peek(|l| l.indent == indent && l.text == "-").is_some() {
            self.pos += 1;
            items.push(if self.peek(|l| l.indent > indent).is_some() {
                self.node()?
            } else {
                Node::Scalar(String::new())
            });
        }
        Ok(Node::Seq(items))
    }
}
