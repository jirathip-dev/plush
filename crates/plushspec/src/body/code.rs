use super::program::{POINT, Slot, Step};
use super::value::{Lanes, truth};
use std::cell::Cell;

thread_local! {
    static SCRATCH: Cell<Vec<Lanes>> = const { Cell::new(Vec::new()) };
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Code {
    known: Vec<Lanes>,
    size: usize,
    steps: Vec<Step>,
    results: Vec<Slot>,
}

impl Code {
    pub(crate) fn new(steps: &[Step], slots: &[Option<Lanes>], results: &[Slot]) -> Self {
        let mut needed = vec![false; slots.len()];
        for slot in results {
            mark(&mut needed, *slot);
        }
        let mut steps = needed_steps(steps, &mut needed);
        let mut seats = vec![POINT; slots.len()];
        let mut known = vec![Lanes::default()];
        let live = |(slot, on): (Slot, &bool)| (*on && slot != POINT).then_some(slot);
        let live: Vec<Slot> = needed.iter().enumerate().filter_map(live).collect();
        let value = |slot: Slot| slots.get(slot).copied().flatten();
        for (slot, v) in live.iter().filter_map(|s| value(*s).map(|v| (*s, v))) {
            put(&mut seats, slot, known.len());
            known.push(v);
        }
        let mut size = known.len();
        for slot in live.iter().filter(|s| value(**s).is_none()) {
            put(&mut seats, *slot, size);
            size += 1;
        }
        reseat(&mut steps, &seats);
        Self {
            known,
            size,
            steps,
            results: results.iter().map(|s| get(&seats, *s)).collect(),
        }
    }

    pub(crate) fn fold<T>(&self, p: Lanes, start: T, each: impl Fn(T, Lanes) -> T) -> T {
        let mut slots = SCRATCH.take();
        slots.clear();
        slots.extend_from_slice(&self.known);
        slots.resize(self.size, Lanes::default());
        put(&mut slots, POINT, p);
        run(&self.steps, &mut slots);
        let results = self.results.iter().map(|s| get(&slots, *s));
        let out = results.fold(start, each);
        SCRATCH.set(slots);
        out
    }
}

fn run(steps: &[Step], slots: &mut [Lanes]) {
    for step in steps {
        match step {
            Step::Do {
                op,
                width,
                to,
                from,
            } => {
                let value = op.run(*width, |i| get(slots, get(from, i)));
                put(slots, *to, value);
            }
            Step::If {
                when,
                then,
                or,
                picks,
            } => {
                let yes = truth(get(slots, *when));
                run(if yes { then } else { or }, slots);
                for pick in picks {
                    let value = get(slots, pick.from(yes));
                    put(slots, pick.to, value);
                }
            }
        }
    }
}

fn needed_steps(steps: &[Step], needed: &mut [bool]) -> Vec<Step> {
    let mut kept = Vec::new();
    for step in steps.iter().rev() {
        match step {
            Step::Do { to, from, .. } => {
                if get(needed, *to) {
                    for slot in from {
                        mark(needed, *slot);
                    }
                    kept.push(step.clone());
                }
            }
            Step::If {
                when,
                then,
                or,
                picks,
            } => {
                let picks: Vec<_> = picks
                    .iter()
                    .filter(|p| get(needed, p.to))
                    .copied()
                    .collect();
                if picks.is_empty() {
                    continue;
                }
                for pick in &picks {
                    mark(needed, pick.yes);
                    mark(needed, pick.no);
                }
                mark(needed, *when);
                kept.push(Step::If {
                    when: *when,
                    then: needed_steps(then, needed),
                    or: needed_steps(or, needed),
                    picks,
                });
            }
        }
    }
    kept.reverse();
    kept
}

fn reseat(steps: &mut [Step], seats: &[Slot]) {
    let seat = |slot: &mut Slot| *slot = get(seats, *slot);
    for step in steps {
        match step {
            Step::Do { to, from, .. } => {
                seat(to);
                from.iter_mut().for_each(seat);
            }
            Step::If {
                when,
                then,
                or,
                picks,
            } => {
                seat(when);
                for pick in picks {
                    seat(&mut pick.to);
                    seat(&mut pick.yes);
                    seat(&mut pick.no);
                }
                reseat(then, seats);
                reseat(or, seats);
            }
        }
    }
}

fn mark(needed: &mut [bool], slot: Slot) {
    put(needed, slot, true);
}

fn get<T: Copy + Default>(all: &[T], at: usize) -> T {
    all.get(at).copied().unwrap_or_default()
}

fn put<T>(all: &mut [T], at: usize, value: T) {
    if let Some(slot) = all.get_mut(at) {
        *slot = value;
    }
}
