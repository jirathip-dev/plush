use super::calls::Op;
use super::value::{Lanes, truth};

pub(crate) type Slot = usize;

pub(crate) const POINT: Slot = 0;

pub(crate) const ARGUMENTS: usize = 6;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    Do {
        op: Op,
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
            op: Op::COPY,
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
                op,
                width,
                to,
                from,
            } => {
                if from.iter().all(|s| known(slots, *s).is_some()) {
                    let value = op.run(*width, |i| {
                        let slot = from.get(i).copied().unwrap_or(POINT);
                        known(slots, slot).unwrap_or_default()
                    });
                    learn(slots, *to, value);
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
