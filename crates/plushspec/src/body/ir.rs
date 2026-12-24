use super::BodyError;
use super::builtins::{Builtin, CHOICE, FUNCTIONS, INFIX, PREFIX, Takes, named};
use super::expr::Expr;
use super::typing::{BodyType, CHANNELS, require};
use std::collections::BTreeMap;

/// A register an operation reads, its type, and the first register its own steps wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arg {
    pub at: usize,
    pub ty: BodyType,
    pub(crate) first: usize,
}

/// One step of a formula: it reads registers and writes the next free one.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Number {
        text: String,
        value: f32,
    },
    Swizzle {
        of: usize,
        lanes: String,
    },
    Splat {
        of: usize,
        ty: BodyType,
    },
    Call {
        builtin: &'static Builtin,
        args: Vec<Arg>,
        ty: BodyType,
    },
}

/// A typed expression as flat steps over registers, the names in scope first.
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    pub ty: BodyType,
    ops: Vec<Op>,
    out: usize,
}

impl Formula {
    /// Runs every step over `regs`, which hold the names in scope, and gives the result; `regs` end as they began.
    pub fn run<T: Clone + Default>(
        &self,
        regs: &mut Vec<T>,
        mut step: impl FnMut(&Op, &[T]) -> T,
    ) -> T {
        let names = regs.len();
        for op in &self.ops {
            let value = step(op, regs);
            regs.push(value);
        }
        let out = regs.get(self.out).cloned().unwrap_or_default();
        regs.truncate(names);
        out
    }
}

pub(crate) fn lane(c: char) -> usize {
    "xyz".find(c).unwrap_or(0)
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Scope {
    names: BTreeMap<String, (usize, BodyType)>,
    len: usize,
}

impl Scope {
    pub(crate) fn of(names: impl IntoIterator<Item = (String, BodyType)>) -> Self {
        let mut scope = Self::default();
        for (name, ty) in names {
            scope.bind(&name, ty);
        }
        scope
    }

    pub(crate) fn bind(&mut self, name: &str, ty: BodyType) -> usize {
        let at = self.len;
        self.names.insert(name.to_string(), (at, ty));
        self.len += 1;
        at
    }

    pub(crate) fn compile(&self, expr: &Expr) -> Result<Formula, BodyError> {
        let mut steps = Steps {
            scope: self,
            ops: Vec::new(),
        };
        let Arg { at: out, ty, .. } = steps.expr(expr)?;
        let ops = steps.ops;
        Ok(Formula { ty, ops, out })
    }

    pub(crate) fn read(
        &self,
        source: &str,
        want: BodyType,
        what: &str,
    ) -> Result<Formula, BodyError> {
        let formula = self.compile(&Expr::parse(source)?)?;
        require(formula.ty, want, what)?;
        Ok(formula)
    }
}

struct Steps<'a> {
    scope: &'a Scope,
    ops: Vec<Op>,
}

impl Steps<'_> {
    fn next(&self) -> usize {
        self.scope.len + self.ops.len()
    }

    fn push(&mut self, op: Op, ty: BodyType, first: usize) -> Arg {
        let at = self.next();
        self.ops.push(op);
        Arg { at, ty, first }
    }

    fn expr(&mut self, expr: &Expr) -> Result<Arg, BodyError> {
        match expr {
            Expr::Number(n) => self.number(n),
            Expr::Name(n) => match self.scope.names.get(n) {
                Some((at, ty)) => Ok(self.name(*at, *ty)),
                None => Err(BodyError::UnknownName(n.clone())),
            },
            Expr::Swizzle(base, lanes) => self.swizzle(base, lanes),
            Expr::Unary(op, a) => self.call(&PREFIX, op, [a.as_ref()]),
            Expr::Binary(op, a, b) => self.call(&INFIX, op, [a.as_ref(), b]),
            Expr::Ternary(c, a, b) => self.call(&CHOICE, "?", [c.as_ref(), a, b]),
            Expr::Call(f, args) => self.call(&FUNCTIONS, f, args),
        }
    }

    fn name(&self, at: usize, ty: BodyType) -> Arg {
        let first = self.next();
        Arg { at, ty, first }
    }

    fn number(&mut self, text: &str) -> Result<Arg, BodyError> {
        let value = text
            .parse()
            .map_err(|_| BodyError::Syntax(format!("bad number `{text}`")))?;
        let text = text.to_string();
        Ok(self.push(Op::Number { text, value }, BodyType::Float, self.next()))
    }

    fn swizzle(&mut self, base: &Expr, lanes: &str) -> Result<Arg, BodyError> {
        let Arg { at: of, ty, first } = self.expr(base)?;
        if matches!(ty, BodyType::Bool | BodyType::Float) {
            return Err(BodyError::Type(format!("swizzle `.{lanes}` on a {ty:?}")));
        }
        if lanes.chars().any(|c| lane(c) >= ty.width()) {
            return Err(BodyError::Type(format!("`.{lanes}` reads past a {ty:?}")));
        }
        let ty = BodyType::vector(lanes.len());
        let lanes = lanes.to_string();
        Ok(self.push(Op::Swizzle { of, lanes }, ty, first))
    }

    fn splat(&mut self, from: Arg, ty: BodyType) -> Arg {
        if from.ty == ty {
            return from;
        }
        self.push(Op::Splat { of: from.at, ty }, ty, from.first)
    }

    fn call<'e>(
        &mut self,
        table: &'static [Builtin],
        name: &str,
        args: impl IntoIterator<Item = &'e Expr>,
    ) -> Result<Arg, BodyError> {
        let first = self.next();
        let mut args = args
            .into_iter()
            .map(|a| self.expr(a))
            .collect::<Result<Vec<_>, _>>()?;
        let builtin = named(table, name)?;
        let types: Vec<BodyType> = args.iter().map(|a| a.ty).collect();
        let ty = builtin.result(&types)?;
        if matches!(builtin.takes, Takes::Alike(_)) {
            args = args.into_iter().map(|a| self.splat(a, ty)).collect();
        }
        for channel in builtin.reads {
            args.push(self.channel(channel)?);
        }
        Ok(self.push(Op::Call { builtin, args, ty }, ty, first))
    }

    fn channel(&mut self, name: &str) -> Result<Arg, BodyError> {
        let known = CHANNELS.iter().find(|(n, _)| *n == name);
        let want = known.map_or(BodyType::Float, |(_, t)| *t);
        if let Some((at, ty)) = self.scope.names.get(name) {
            return Ok(self.name(*at, require(*ty, want, name)?));
        }
        let zero = self.number("0.0")?;
        Ok(self.splat(zero, want))
    }
}
