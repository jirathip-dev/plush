#![cfg(target_family = "wasm")]

use std::process::ExitCode;
use std::sync::{Mutex, PoisonError};

use plush_sewn::{Baking, Sewn};

use crate::{Case, cases, report};

enum Turn {
    Step(Case, Box<Baking>),
    Whole(Case, Box<Sewn>),
    Say(Vec<bool>),
    End,
}

struct Turns {
    left: Vec<Case>,
    now: Turn,
}

static TURNS: Mutex<Option<Turns>> = Mutex::new(None);

/// Takes one turn and answers with one bit. `bake.mjs` says what each turn is.
pub fn take() -> ExitCode {
    let mut turns = TURNS.lock().unwrap_or_else(PoisonError::into_inner);
    let turns = turns.get_or_insert_with(|| {
        let mut left = cases();
        left.reverse();
        let now = begin(&mut left);
        Turns { left, now }
    });
    ExitCode::from(u8::from(turns.take()))
}

fn begin(left: &mut Vec<Case>) -> Turn {
    left.pop().map_or(Turn::End, |case| {
        let baking = Baking::new(&case.pattern, &case.outfit);
        Turn::Step(case, Box::new(baking))
    })
}

impl Turns {
    fn take(&mut self) -> bool {
        let (now, said) = match std::mem::replace(&mut self.now, Turn::End) {
            Turn::Step(case, mut baking) => {
                if baking.step() {
                    (Turn::Step(case, baking), true)
                } else {
                    (Turn::Whole(case, Box::new(baking.finish())), false)
                }
            }
            Turn::Whole(case, stepped) => {
                let whole = Sewn::dressed(&case.pattern, &case.outfit);
                let same = |near| whole.meshes(near) == stepped.meshes(near);
                assert!(same(true) && same(false), "steps bake another toy");
                (
                    Turn::Say(bits(&report(&case.name, &whole).unwrap_or_default())),
                    false,
                )
            }
            Turn::Say(mut bits) => {
                let bit = bits.pop().unwrap_or_default();
                let more = !bits.is_empty();
                let now = if more {
                    Turn::Say(bits)
                } else {
                    begin(&mut self.left)
                };
                (now, bit)
            }
            Turn::End => (Turn::End, false),
        };
        self.now = now;
        said
    }
}

fn bits(line: &str) -> Vec<bool> {
    let bytes = line.bytes().chain(*b"\n");
    let mut bits: Vec<bool> = bytes
        .flat_map(|byte| (0..8).map(move |i| byte >> i & 1 == 1))
        .collect();
    bits.reverse();
    bits
}
