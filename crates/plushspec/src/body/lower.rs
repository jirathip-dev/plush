use super::BodyError;
use super::calls::Op;
use super::expr::Expr;
use super::inputs::{BONE_SLOTS, posed_bones};
use super::program::{ARGUMENTS, POINT, Paint, Pick, Program, Slot, Step};
use super::resolve::{ResolvedBody, ResolvedPaint, ResolvedRule, SURFACE_FIELDS};
use super::sample::{FAR, Surface};
use super::typing::{BodyType, binary, function_result, require};
use super::value::Lanes;
use std::collections::BTreeMap;

type Scope = BTreeMap<String, (Slot, BodyType)>;

pub(crate) fn lower(
    body: &ResolvedBody,
    names: Vec<(String, BodyType)>,
    rigged: bool,
) -> Result<Program, BodyError> {
    let mut l = Lower::default();
    let mut scope: Scope = names
        .into_iter()
        .map(|(name, ty)| (name, (l.slot(None), ty)))
        .collect();
    let mut bones: BTreeMap<&str, [Slot; BONE_SLOTS]> = BTreeMap::new();
    for bone in posed_bones().filter(|_| rigged) {
        bones.insert(bone, std::array::from_fn(|_| l.slot(None)));
    }
    for space in &body.spaces {
        let here = match bones.get(space.bone.as_str()) {
            Some([x, y, z, offset]) => l.call(Op::Local, 3, &[POINT, *x, *y, *z, *offset]),
            None => POINT,
        };
        let scale = l.slot(Some([space.scale; 3]));
        let at = l.call(Op::Div, 3, &[here, scale]);
        scope.insert(space.name.clone(), (at, BodyType::Vec3));
    }
    for entry in &body.lets {
        let value = l.expr(&entry.expr, &scope)?;
        scope.insert(entry.name.clone(), value);
    }
    let far = l.slot(Some([FAR; 3]));
    let mut parts = Vec::new();
    for part in &body.parts {
        parts.push(match &part.when {
            None => l.float(&part.d, &scope)?,
            Some(when) => {
                let (when, _) = l.expr(when, &scope)?;
                let (then, d) = l.block(|l| l.float(&part.d, &scope))?;
                l.branch(when, [then, Vec::new()], [d, far])
            }
        });
    }
    let steps = std::mem::take(&mut l.steps);
    let paints = body
        .paints
        .iter()
        .map(|p| l.paint(p, scope.clone()))
        .collect::<Result<_, _>>()?;
    Ok(Program {
        slots: l.slots,
        steps,
        parts,
        paints,
    })
}

#[derive(Default)]
struct Lower {
    slots: Vec<Option<Lanes>>,
    steps: Vec<Step>,
}

impl Lower {
    fn slot(&mut self, value: Option<Lanes>) -> Slot {
        self.slots.push(value);
        self.slots.len() - 1
    }

    fn call(&mut self, op: Op, width: usize, args: &[Slot]) -> Slot {
        let to = self.slot(None);
        let first = args.first().copied().unwrap_or(POINT);
        let from = std::array::from_fn(|i| args.get(i).copied().unwrap_or(first));
        self.steps.push(Step::Do {
            op,
            width,
            to,
            from,
        });
        to
    }

    fn block<T>(
        &mut self,
        build: impl FnOnce(&mut Self) -> Result<T, BodyError>,
    ) -> Result<(Vec<Step>, T), BodyError> {
        let outer = std::mem::take(&mut self.steps);
        let out = build(self)?;
        Ok((std::mem::replace(&mut self.steps, outer), out))
    }

    fn branch(&mut self, when: Slot, [then, or]: [Vec<Step>; 2], [yes, no]: [Slot; 2]) -> Slot {
        let to = self.slot(None);
        self.steps.push(Step::If {
            when,
            then,
            or,
            picks: vec![Pick { to, yes, no }],
        });
        to
    }

    fn float(&mut self, expr: &Expr, scope: &Scope) -> Result<Slot, BodyError> {
        let (slot, ty) = self.expr(expr, scope)?;
        require(ty, BodyType::Float, "a distance")?;
        Ok(slot)
    }

    fn expr(&mut self, expr: &Expr, scope: &Scope) -> Result<(Slot, BodyType), BodyError> {
        if let Some(value) = expr.literal()? {
            let ty = BodyType::vector(value.width());
            return Ok((self.slot(Some(value.lanes())), ty));
        }
        match expr {
            Expr::Number(n) => Err(BodyError::Syntax(format!("bad number `{n}`"))),
            Expr::Name(n) => scope
                .get(n)
                .copied()
                .ok_or_else(|| BodyError::UnknownName(n.clone())),
            Expr::Swizzle(base, field) => {
                let (slot, _) = self.expr(base, scope)?;
                let lanes: Vec<_> = field
                    .chars()
                    .filter_map(|c| Some((slot, "xyz".find(c)?)))
                    .collect();
                Ok(self.gather(&lanes))
            }
            Expr::Unary(op, a) => {
                let (slot, ty) = self.expr(a, scope)?;
                let op = if op == "!" { Op::Not } else { Op::Neg };
                Ok((self.call(op, ty.width(), &[slot]), ty))
            }
            Expr::Binary(op, a, b) => self.binary(op, a, b, scope),
            Expr::Ternary(c, a, b) => {
                let (when, _) = self.expr(c, scope)?;
                let (then, (yes, ty)) = self.block(|l| l.expr(a, scope))?;
                let (or, (no, _)) = self.block(|l| l.expr(b, scope))?;
                Ok((self.branch(when, [then, or], [yes, no]), ty))
            }
            Expr::Call(f, args) => self.function(f, args, scope),
        }
    }

    fn binary(
        &mut self,
        op: &str,
        a: &Expr,
        b: &Expr,
        scope: &Scope,
    ) -> Result<(Slot, BodyType), BodyError> {
        let (x, tx) = self.expr(a, scope)?;
        if op == "&&" || op == "||" {
            let (steps, (y, _)) = self.block(|l| l.expr(b, scope))?;
            let out = if op == "&&" {
                self.branch(x, [steps, Vec::new()], [y, x])
            } else {
                self.branch(x, [Vec::new(), steps], [x, y])
            };
            return Ok((out, BodyType::Bool));
        }
        let (y, ty) = self.expr(b, scope)?;
        let kind = Op::operator(op)
            .ok_or_else(|| BodyError::Syntax(format!("unknown operator `{op}`")))?;
        let width = tx.width().max(ty.width());
        Ok((self.call(kind, width, &[x, y]), binary(op, tx, ty)?))
    }

    fn function(
        &mut self,
        f: &str,
        args: &[Expr],
        scope: &Scope,
    ) -> Result<(Slot, BodyType), BodyError> {
        let args = args
            .iter()
            .map(|a| self.expr(a, scope))
            .collect::<Result<Vec<_>, _>>()?;
        let types: Vec<BodyType> = args.iter().map(|(_, ty)| *ty).collect();
        let out = function_result(f, &types)?;
        if f == "vec2" || f == "vec3" {
            let lanes = args
                .iter()
                .flat_map(|(slot, ty)| (0..ty.width()).map(|lane| (*slot, lane)));
            return Ok(self.gather(&lanes.collect::<Vec<_>>()));
        }
        let op = Op::function(f).ok_or_else(|| BodyError::UnknownFunction(f.to_string()))?;
        let mut slots: Vec<Slot> = args.iter().map(|(slot, _)| *slot).collect();
        let hidden: &[(&str, BodyType)] = match f {
            "bead_eye" => &[("eye_kind", BodyType::Float), ("blink", BodyType::Float)],
            "eye_dir" => &[("look", BodyType::Vec2)],
            _ => &[],
        };
        for (name, want) in hidden {
            slots.push(match scope.get(*name) {
                Some((slot, ty)) => {
                    require(*ty, *want, name)?;
                    *slot
                }
                None => self.slot(Some(Lanes::default())),
            });
        }
        let width = types.iter().map(|t| t.width()).max().unwrap_or(1);
        Ok((self.call(op, width, &slots), out))
    }

    fn gather(&mut self, lanes: &[(Slot, usize)]) -> (Slot, BodyType) {
        let first = lanes.first().copied().unwrap_or((POINT, 0));
        let at = |i: usize| lanes.get(i).copied().unwrap_or(first);
        let from: [Slot; ARGUMENTS] = std::array::from_fn(|i| at(i).0);
        let op = Op::Gather(std::array::from_fn(|i| at(i).1));
        let ty = BodyType::vector(lanes.len());
        (self.call(op, ty.width(), &from), ty)
    }

    fn paint(&mut self, paint: &ResolvedPaint, mut scope: Scope) -> Result<Paint, BodyError> {
        for ((field, ty), value) in SURFACE_FIELDS.into_iter().zip(Surface::default().lanes()) {
            let slot = self.slot(Some(value));
            scope.insert(field.to_string(), (slot, ty));
        }
        let (steps, surface) = self.block(|l| {
            for entry in &paint.lets {
                let value = l.expr(&entry.expr, &scope)?;
                scope.insert(entry.name.clone(), value);
            }
            for rule in std::iter::once(&paint.base).chain(&paint.rules) {
                l.rule(rule, &mut scope)?;
            }
            SURFACE_FIELDS
                .iter()
                .map(|(field, want)| match scope.get(*field) {
                    Some((slot, ty)) => require(*ty, *want, field).map(|_| *slot),
                    None => Err(BodyError::UnknownName((*field).to_string())),
                })
                .collect()
        })?;
        Ok(Paint { steps, surface })
    }

    fn rule(&mut self, rule: &ResolvedRule, scope: &mut Scope) -> Result<(), BodyError> {
        let Some(when) = &rule.when else {
            return self.set(rule, scope);
        };
        let (when, _) = self.expr(when, scope)?;
        let mut held = scope.clone();
        let (then, ()) = self.block(|l| l.set(rule, &mut held))?;
        let mut picks = Vec::new();
        for (field, _) in &rule.sets {
            if let (Some((yes, _)), Some((no, _))) = (held.get(field), scope.get_mut(field)) {
                let to = self.slot(None);
                picks.push(Pick {
                    to,
                    yes: *yes,
                    no: std::mem::replace(no, to),
                });
            }
        }
        self.steps.push(Step::If {
            when,
            then,
            or: Vec::new(),
            picks,
        });
        Ok(())
    }

    fn set(&mut self, rule: &ResolvedRule, scope: &mut Scope) -> Result<(), BodyError> {
        for (field, expr) in &rule.sets {
            let value = self.expr(expr, scope)?;
            scope.insert(field.clone(), value);
        }
        Ok(())
    }
}
