use super::builtins::{Builtin, Cpu};
use super::math::{V2, add};
use super::value::{Lanes, truth, zip};
use crate::rig::mat_vec;

pub(crate) type Slot = usize;

pub(crate) const POINT: Slot = 0;

pub(crate) const ARGUMENTS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Act {
    Gather([usize; 3]),
    Local,
    Shrink,
    Call(&'static Builtin),
}

#[derive(Clone, Copy)]
pub(crate) struct Args<'a> {
    pub(crate) slots: &'a [Lanes],
    pub(crate) from: &'a [Slot; ARGUMENTS],
}

impl Args<'_> {
    pub(crate) fn v(self, i: usize) -> Lanes {
        let slot = self.from.get(i).and_then(|s| self.slots.get(*s));
        slot.copied().unwrap_or_default()
    }

    pub(crate) fn f(self, i: usize) -> f32 {
        self.v(i)[0]
    }

    pub(crate) fn flat(self, i: usize) -> V2 {
        let v = self.v(i);
        [v[0], v[1]]
    }
}

impl Act {
    pub(crate) fn run(self, width: usize, a: Args) -> Lanes {
        let lane = |i: usize, at: usize| a.v(i).get(at).copied().unwrap_or_default();
        match self {
            Self::Gather([x, y, z]) => [lane(0, x), lane(1, y), lane(2, z)],
            Self::Local => add(mat_vec(&[a.v(1), a.v(2), a.v(3)], a.v(0)), a.v(4)),
            Self::Shrink => zip(width, [a.v(0), a.v(1)], |x, y| x / y),
            Self::Call(builtin) => match builtin.cpu {
                Cpu::Run(run) => run(width, a),
                Cpu::Gather | Cpu::And | Cpu::Or | Cpu::Choose => a.v(0),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    Do {
        act: Act,
        width: usize,
        to: Slot,
        from: [Slot; ARGUMENTS],
    },
    If {
        when: Slot,
        then: Vec<Step>,
        or: Vec<Step>,
        picks: Vec<Pick>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pick {
    pub(crate) to: Slot,
    pub(crate) yes: Slot,
    pub(crate) no: Slot,
}

impl Pick {
    pub(crate) fn from(self, yes: bool) -> Slot {
        if yes { self.yes } else { self.no }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Paint {
    pub(crate) steps: Vec<Step>,
    pub(crate) surface: Vec<Slot>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Program {
    pub(crate) slots: Vec<Option<Lanes>>,
    pub(crate) steps: Vec<Step>,
    pub(crate) parts: Vec<Slot>,
    pub(crate) paints: Vec<Paint>,
}

impl Step {
    fn copy(to: Slot, from: Slot) -> Self {
        Self::Do {
            act: Act::Gather([0, 1, 2]),
            width: 3,
            to,
            from: [from; ARGUMENTS],
        }
    }
}

pub(crate) fn fold(steps: &[Step], slots: &mut [Option<Lanes>]) -> Vec<Step> {
    let mut left = Vec::new();
    for step in steps {
        match step {
            Step::Do {
                act,
                width,
                to,
                from,
            } => {
                let values = from.map(|s| known(slots, s));
                if values.iter().all(Option::is_some) {
                    let args = Args {
                        slots: &values.map(Option::unwrap_or_default),
                        from: &std::array::from_fn(|i| i),
                    };
                    learn(slots, *to, act.run(*width, args));
                } else {
                    left.push(step.clone());
                }
            }
            Step::If {
                when,
                then,
                or,
                picks,
            } => match known(slots, *when).map(truth) {
                Some(yes) => {
                    left.extend(fold(if yes { then } else { or }, slots));
                    for pick in picks {
                        let from = pick.from(yes);
                        match known(slots, from) {
                            Some(value) => learn(slots, pick.to, value),
                            None => left.push(Step::copy(pick.to, from)),
                        }
                    }
                }
                None => left.push(Step::If {
                    when: *when,
                    then: fold(then, slots),
                    or: fold(or, slots),
                    picks: picks.clone(),
                }),
            },
        }
    }
    left
}

fn known(slots: &[Option<Lanes>], slot: Slot) -> Option<Lanes> {
    slots.get(slot).copied().flatten()
}

fn learn(slots: &mut [Option<Lanes>], slot: Slot, value: Lanes) {
    if let Some(s) = slots.get_mut(slot) {
        *s = Some(value);
    }
}
