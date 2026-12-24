use super::builtins::{Builtin, Cpu};
use super::inputs::{BONE_SLOTS, posed_bones};
use super::ir::{Arg, Formula, Op, lane};
use super::program::{ARGUMENTS, Act, POINT, Paint, Pick, Program, Slot, Step};
use super::resolve::{ResolvedBody, ResolvedPaint, ResolvedRule, SURFACE_FIELDS};
use super::sample::{FAR, Surface};
use super::value::{Lanes, Value};
use std::collections::BTreeMap;

pub(crate) fn lower(body: &ResolvedBody, names: usize, rigged: bool) -> Program {
    let mut l = Lower::default();
    let mut regs: Vec<Reg> = (0..names).map(|_| l.slot(None).into()).collect();
    let mut bones: BTreeMap<&str, [Slot; BONE_SLOTS]> = BTreeMap::new();
    for bone in posed_bones().filter(|_| rigged) {
        bones.insert(bone, std::array::from_fn(|_| l.slot(None)));
    }
    for space in &body.spaces {
        let here = match bones.get(space.bone.as_str()) {
            Some([x, y, z, offset]) => l.act(Act::Local, 3, &[POINT, *x, *y, *z, *offset]),
            None => POINT,
        };
        let scale = l.slot(Some([space.scale; 3]));
        regs.push(l.act(Act::Shrink, 3, &[here, scale]).into());
    }
    for entry in &body.lets {
        let value = l.formula(&entry.formula, &mut regs);
        regs.push(value.into());
    }
    let far = l.slot(Some([FAR; 3]));
    let mut parts = Vec::new();
    for part in &body.parts {
        parts.push(match &part.when {
            None => l.formula(&part.d, &mut regs),
            Some(when) => {
                let when = l.formula(when, &mut regs);
                let (then, d) = l.block(|l| l.formula(&part.d, &mut regs));
                l.branch(when, [then, Vec::new()], [d, far])
            }
        });
    }
    let steps = std::mem::take(&mut l.steps);
    let paints = body.paints.iter().map(|p| l.paint(p, regs.clone()));
    let paints = paints.collect();
    Program {
        slots: l.slots,
        steps,
        parts,
        paints,
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Reg {
    slot: Slot,
    before: usize,
}

impl From<Slot> for Reg {
    fn from(slot: Slot) -> Self {
        Self { slot, before: 0 }
    }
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

    fn act(&mut self, act: Act, width: usize, args: &[Slot]) -> Slot {
        let to = self.slot(None);
        let first = args.first().copied().unwrap_or(POINT);
        let from = std::array::from_fn(|i| args.get(i).copied().unwrap_or(first));
        self.steps.push(Step::Do {
            act,
            width,
            to,
            from,
        });
        to
    }

    fn block<T>(&mut self, build: impl FnOnce(&mut Self) -> T) -> (Vec<Step>, T) {
        let outer = std::mem::take(&mut self.steps);
        let out = build(self);
        (std::mem::replace(&mut self.steps, outer), out)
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

    fn formula(&mut self, formula: &Formula, regs: &mut Vec<Reg>) -> Slot {
        let run = |op: &Op, regs: &[Reg]| {
            let before = self.steps.len();
            let slot = self.op(op, regs);
            Reg { slot, before }
        };
        formula.run(regs, run).slot
    }

    fn op(&mut self, op: &Op, regs: &[Reg]) -> Slot {
        let at = |i: usize| regs.get(i).map_or(POINT, |r| r.slot);
        match op {
            Op::Number { value, .. } => self.slot(Some([*value; 3])),
            Op::Swizzle { of, lanes } => {
                let lanes: Vec<_> = lanes.chars().map(|c| (at(*of), lane(c))).collect();
                self.gather(&lanes)
            }
            Op::Splat { of, .. } => at(*of),
            Op::Call { builtin, args, .. } => self.call(builtin, args, regs),
        }
    }

    fn call(&mut self, builtin: &'static Builtin, args: &[Arg], regs: &[Reg]) -> Slot {
        let slots: Vec<Slot> = args
            .iter()
            .map(|a| regs.get(a.at).map_or(POINT, |r| r.slot))
            .collect();
        match (&builtin.cpu, args, slots.as_slice()) {
            (Cpu::Gather, ..) => {
                let each = |(a, slot): (&Arg, &Slot)| {
                    let slot = *slot;
                    (0..a.ty.width()).map(move |lane| (slot, lane))
                };
                let lanes: Vec<_> = args.iter().zip(&slots).flat_map(each).collect();
                self.gather(&lanes)
            }
            (Cpu::Choose, [_, a, b], [when, yes, no]) => {
                let or = self.since(b, regs);
                let then = self.since(a, regs);
                self.branch(*when, [then, or], [*yes, *no])
            }
            (Cpu::And, [_, b], [x, y]) => {
                let then = self.since(b, regs);
                self.branch(*x, [then, Vec::new()], [*y, *x])
            }
            (Cpu::Or, [_, b], [x, y]) => {
                let or = self.since(b, regs);
                self.branch(*x, [Vec::new(), or], [*x, *y])
            }
            _ => {
                let width = args.iter().map(|a| a.ty.width()).max().unwrap_or(1);
                self.act(Act::Call(builtin), width, &slots)
            }
        }
    }

    fn since(&mut self, arg: &Arg, regs: &[Reg]) -> Vec<Step> {
        let end = self.steps.len();
        let start = regs.get(arg.first).map_or(end, |r| r.before.min(end));
        self.steps.split_off(start)
    }

    fn gather(&mut self, lanes: &[(Slot, usize)]) -> Slot {
        let known = |(slot, lane): &(Slot, usize)| {
            let value = self.slots.get(*slot).copied().flatten()?;
            value.get(*lane).copied()
        };
        let known: Option<Vec<f32>> = lanes.iter().map(known).collect();
        if let Some(Ok(value)) = known.map(|all| Value::from_components(&all)) {
            return self.slot(Some(value.lanes()));
        }
        let first = lanes.first().copied().unwrap_or((POINT, 0));
        let at = |i: usize| lanes.get(i).copied().unwrap_or(first);
        let from: [Slot; ARGUMENTS] = std::array::from_fn(|i| at(i).0);
        let act = Act::Gather(std::array::from_fn(|i| at(i).1));
        self.act(act, lanes.len(), &from)
    }

    fn paint(&mut self, paint: &ResolvedPaint, mut regs: Vec<Reg>) -> Paint {
        let fields = regs.len();
        for value in Surface::default().lanes() {
            regs.push(self.slot(Some(value)).into());
        }
        let (steps, ()) = self.block(|l| {
            for entry in &paint.lets {
                let value = l.formula(&entry.formula, &mut regs);
                regs.push(value.into());
            }
            for rule in std::iter::once(&paint.base).chain(&paint.rules) {
                l.rule(rule, &mut regs);
            }
        });
        let surface = regs.iter().skip(fields).take(SURFACE_FIELDS.len());
        Paint {
            steps,
            surface: surface.map(|r| r.slot).collect(),
        }
    }

    fn rule(&mut self, rule: &ResolvedRule, regs: &mut Vec<Reg>) {
        let Some(when) = &rule.when else {
            return self.set(rule, regs);
        };
        let when = self.formula(when, regs);
        let mut held = regs.clone();
        let (then, ()) = self.block(|l| l.set(rule, &mut held));
        let mut picks = Vec::new();
        for (field, _) in &rule.sets {
            if let (Some(yes), Some(no)) = (held.get(*field), regs.get_mut(*field)) {
                let to = self.slot(None);
                picks.push(Pick {
                    to,
                    yes: yes.slot,
                    no: std::mem::replace(&mut no.slot, to),
                });
            }
        }
        self.steps.push(Step::If {
            when,
            then,
            or: Vec::new(),
            picks,
        });
    }

    fn set(&mut self, rule: &ResolvedRule, regs: &mut Vec<Reg>) {
        for (field, formula) in &rule.sets {
            let value = self.formula(formula, regs);
            if let Some(reg) = regs.get_mut(*field) {
                reg.slot = value;
            }
        }
    }
}
