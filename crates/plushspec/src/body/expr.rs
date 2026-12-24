use super::BodyError;
use super::value::Value;

/// One expression of the body language (BODY.md §3); numbers keep their source text.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(String),
    Name(String),
    Call(String, Vec<Expr>),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Swizzle(Box<Expr>, String),
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(String),
    Ident(String),
    Symbol(&'static str),
}

const SYMBOLS: [&str; 19] = [
    "&&", "||", "<=", ">=", "==", "!=", "+", "-", "*", "/", "<", ">", "!", "?", ":", "(", ")", ",",
    ".",
];

const LEVELS: [&[&str]; 6] = [
    &["||"],
    &["&&"],
    &["==", "!="],
    &["<", "<=", ">", ">="],
    &["+", "-"],
    &["*", "/"],
];

impl Expr {
    /// Parses `source`, or returns `BodyError::Syntax`.
    pub fn parse(source: &str) -> Result<Self, BodyError> {
        let tokens = lex(source)?;
        let mut p = Parser {
            tokens,
            at: 0,
            source,
        };
        let expr = p.ternary()?;
        if p.at != p.tokens.len() {
            return Err(p.fail("unexpected text after the expression"));
        }
        Ok(expr)
    }

    pub(crate) fn literal(&self) -> Result<Option<Value>, BodyError> {
        match self {
            Self::Number(n) => Ok(n.parse().ok().map(Value::F)),
            Self::Call(f, args) if f == "vec2" || f == "vec3" => {
                let values: Result<Option<Vec<Value>>, _> =
                    args.iter().map(Self::literal).collect();
                let Some(values) = values? else {
                    return Ok(None);
                };
                let all: Vec<f32> = values.iter().flat_map(|v| v.components()).collect();
                Value::from_components(&all).map(Some)
            }
            _ => Ok(None),
        }
    }
}

fn lex(source: &str) -> Result<Vec<Token>, BodyError> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        let next_digit = chars.get(i + 1).is_some_and(char::is_ascii_digit);
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && next_digit) {
            let (lexeme, j) = number(&chars, i);
            out.push(Token::Number(lexeme));
            i = j;
        } else if c.is_alphabetic() || c == '_' {
            let mut j = i;
            while chars
                .get(j)
                .is_some_and(|d| d.is_alphanumeric() || *d == '_')
            {
                j += 1;
            }
            out.push(Token::Ident(
                chars.get(i..j).unwrap_or_default().iter().collect(),
            ));
            i = j;
        } else if let Some(s) = SYMBOLS.iter().find(|s| starts_with(&chars, i, s)) {
            out.push(Token::Symbol(s));
            i += s.len();
        } else {
            return Err(BodyError::Syntax(format!("unexpected `{c}` at {i}")));
        }
    }
    Ok(out)
}

fn starts_with(chars: &[char], at: usize, s: &str) -> bool {
    s.chars()
        .enumerate()
        .all(|(k, c)| chars.get(at + k) == Some(&c))
}

fn number(chars: &[char], start: usize) -> (String, usize) {
    let mut j = start;
    while chars
        .get(j)
        .is_some_and(|c| c.is_ascii_digit() || *c == '.')
    {
        j += 1;
    }
    if chars.get(j).is_some_and(|c| *c == 'e' || *c == 'E') {
        let mut k = j + 1;
        if chars.get(k).is_some_and(|c| *c == '-' || *c == '+') {
            k += 1;
        }
        if chars.get(k).is_some_and(char::is_ascii_digit) {
            j = k;
            while chars.get(j).is_some_and(char::is_ascii_digit) {
                j += 1;
            }
        }
    }
    (chars.get(start..j).unwrap_or_default().iter().collect(), j)
}

struct Parser<'a> {
    tokens: Vec<Token>,
    at: usize,
    source: &'a str,
}

impl Parser<'_> {
    fn ternary(&mut self) -> Result<Expr, BodyError> {
        let cond = self.binary(0)?;
        if !self.take("?") {
            return Ok(cond);
        }
        let a = self.ternary()?;
        if !self.take(":") {
            return Err(self.fail("expected `:`"));
        }
        let b = self.ternary()?;
        Ok(Expr::Ternary(Box::new(cond), Box::new(a), Box::new(b)))
    }

    fn binary(&mut self, level: usize) -> Result<Expr, BodyError> {
        let Some(ops) = LEVELS.get(level) else {
            return self.unary();
        };
        let mut lhs = self.binary(level + 1)?;
        while let Some(op) = ops.iter().find(|op| self.peek(op)) {
            self.at += 1;
            let rhs = self.binary(level + 1)?;
            lhs = Expr::Binary((*op).to_string(), Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr, BodyError> {
        for op in ["-", "!"] {
            if self.take(op) {
                return Ok(Expr::Unary(op.to_string(), Box::new(self.unary()?)));
            }
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, BodyError> {
        let mut expr = self.primary()?;
        while self.take(".") {
            let Some(Token::Ident(field)) = self.next() else {
                return Err(self.fail("expected a swizzle after `.`"));
            };
            let ok = (1..=3).contains(&field.len()) && field.chars().all(|c| "xyz".contains(c));
            if !ok {
                return Err(self.fail(&format!("`.{field}` is not a swizzle")));
            }
            expr = Expr::Swizzle(Box::new(expr), field);
        }
        Ok(expr)
    }

    fn primary(&mut self) -> Result<Expr, BodyError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(Expr::Number(n)),
            Some(Token::Ident(name)) => {
                if name == "palette" && self.take(".") {
                    let Some(Token::Ident(key)) = self.next() else {
                        return Err(self.fail("expected a palette key"));
                    };
                    return Ok(Expr::Name(format!("palette.{key}")));
                }
                if !self.take("(") {
                    return Ok(Expr::Name(name));
                }
                Ok(Expr::Call(name, self.arguments()?))
            }
            Some(Token::Symbol("(")) => {
                let inner = self.ternary()?;
                if !self.take(")") {
                    return Err(self.fail("expected `)`"));
                }
                Ok(inner)
            }
            _ => Err(self.fail("expected a number, a name or `(`")),
        }
    }

    fn arguments(&mut self) -> Result<Vec<Expr>, BodyError> {
        let mut args = Vec::new();
        if self.take(")") {
            return Ok(args);
        }
        loop {
            args.push(self.ternary()?);
            if !self.take(",") {
                break;
            }
        }
        if !self.take(")") {
            return Err(self.fail("expected `)` after the arguments"));
        }
        Ok(args)
    }

    fn peek(&self, symbol: &str) -> bool {
        matches!(self.tokens.get(self.at), Some(Token::Symbol(s)) if *s == symbol)
    }

    fn take(&mut self, symbol: &str) -> bool {
        let hit = self.peek(symbol);
        if hit {
            self.at += 1;
        }
        hit
    }

    fn next(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.at).cloned();
        if t.is_some() {
            self.at += 1;
        }
        t
    }

    fn fail(&self, why: &str) -> BodyError {
        BodyError::Syntax(format!("{why} in `{}`", self.source))
    }
}
