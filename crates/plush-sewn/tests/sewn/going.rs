use plush_sewn::Pattern;
use plush_sewn::toy::{Going, Moves, Stride};
use plushspec::PlushRigPose;

use super::idle;
use crate::toys;

const RATES: [f32; 4] = [24.0, 30.0, 60.0, 144.0];

struct Path {
    stride: Stride,
    going: Going,
    moves: Moves,
    rate: f32,
}

impl Path {
    fn of(pattern: &Pattern, rate: f32) -> Self {
        Self {
            stride: Stride::of(pattern),
            going: Going::default(),
            moves: Moves::default(),
            rate,
        }
    }

    fn goes(&mut self, to: Moves) -> PlushRigPose {
        let time = self.moves.time + 1.0 / self.rate;
        let gone = self.moves.gone + to.gone / self.rate;
        self.moves = Moves { time, gone, ..to };
        self.going.step(&self.stride, &self.moves, 1.0 / self.rate);
        self.going.pose(&self.stride, &idle(), &self.moves)
    }
}

fn moves(gone: f32, air: Option<f32>, swims: bool) -> Moves {
    let (time, pace) = (0.0, gone.abs());
    Moves {
        time,
        gone,
        pace,
        air,
        swims,
    }
}

fn on_foot(gone: f32) -> Moves {
    moves(gone, None, false)
}

fn swims(gone: f32) -> Moves {
    moves(gone, None, true)
}

fn flies(climb: f32) -> Moves {
    moves(1.0, Some(climb), false)
}

fn down(pattern: &Pattern, pose: &PlushRigPose) -> [bool; 2] {
    let [now, low] = [pose, &idle()].map(|pose| pattern.rig.skeleton(pose, 0.0, 0.0).shoe);
    let near = 0.004 * Stride::of(pattern).step;
    let [left, right] = [now[0], now[1]].map(|shoe| shoe.origin[1] - near);
    [left < low[0].origin[1], right < low[1].origin[1]]
}

#[test]
fn a_foot_comes_down_with_its_shoe_once_a_step_at_any_pace_and_either_way() {
    let steady = (4..=32_u8).map(|n| [f32::from(n) * 0.12; 2]);
    let changing = [[0.8, 5.0], [5.0, 0.8], [1.6, 2.6], [2.15, 0.5]];
    let paces: Vec<_> = steady.chain(changing).collect();
    for (name, pattern) in toys::all() {
        for (n, pace) in (0_u16..).zip(paces.iter().flat_map(|pace| [*pace, pace.map(|by| -by)])) {
            let mut path = Path::of(&pattern, 120.0);
            let (mut last, mut falls) = (None, 0_u16);
            for i in 0..480 {
                let pace = if i > 120 + n % 60 { pace[1] } else { pace[0] };
                let now = down(&pattern, &path.goes(on_foot(pace)));
                if path.going.lands() {
                    assert!(now.contains(&true), "{name} {pace} {i}");
                    let gone = path.moves.gone;
                    let far = |last: f32| (gone - last).abs() - pace.abs() / path.rate;
                    let step = last.map_or(path.stride.step, far) / path.stride.step;
                    assert!(
                        step > 0.45 && step < if i > 240 { 1.9 } else { 2.5 },
                        "{name} {pace} {i}: {step} of a step"
                    );
                    (last, falls) = (Some(gone), falls + 1);
                }
            }
            assert!(falls > 2, "{name} {pace:?}: {falls}");
        }
    }
}

#[test]
fn a_way_is_the_same_at_any_frame_rate_and_never_lands_in_the_air_or_snaps_upright() {
    let paces = [1.0, 4.0, 1.0, 4.0, 1.0, 4.0, 2.2, 3.0, -1.0, -4.0].map(on_foot);
    let exits = [swims(2.0), swims(0.0), flies(4.5), flies(0.0), flies(-4.5)];
    let ends = [2.0, 1.0, 4.0, 0.0, -1.5, -4.0].map(on_foot);
    let exits = exits.map(|exit| ends.map(|end| [exit, end]));
    let long = [&[swims(2.0); 9][..], &[swims(0.0)], &paces].concat();
    let way = [&paces[..], &exits.concat().concat(), &long].concat();
    for (name, pattern) in toys::all() {
        let ways = RATES.map(|rate| {
            let (mut path, mut clear, mut lean) =
                (Path::of(&pattern, rate), [false; 2], idle().lean);
            let seconds = way.iter().enumerate().map(|(n, to)| {
                let (from, mut arm, mut falls) = (path.moves, 0.0, 0_u16);
                for i in (0..u8::MAX).map(f32::from).take_while(|i| *i < rate) {
                    path.moves.time = from.time + i / rate;
                    path.moves.gone = from.gone + to.gone * i / rate;
                    let pose = path.goes(*to);
                    let jump = (pose.lean - lean).abs() * rate;
                    assert!(jump < 680.0, "{name} at {rate}, {n}: {jump} a second");
                    let [left, right] = down(&pattern, &pose);
                    if path.going.lands() {
                        let met = clear[0] && left || clear[1] && right;
                        assert!(met, "{name} at {rate}, {n}: {i}");
                        (clear, falls) = ([false; 2], falls + 1);
                    }
                    clear = [clear[0] || !left, clear[1] || !right];
                    (arm, lean) = (pose.arm_l[0], pose.lean);
                }
                let told = (falls > 0, lean > idle().lean + 16.0);
                let paddles = to.swims && to.pace > 0.0;
                assert_eq!(told, (to.air.is_none() && !to.swims, paddles), "{name} {n}");
                (arm, falls)
            });
            seconds.collect::<Vec<_>>()
        });
        let pairs = ways.iter().flat_map(|own| ways[0].iter().zip(own));
        for (n, (slow, own)) in pairs.enumerate() {
            let same = (slow.0 - own.0).abs() < 0.2 && slow.1.abs_diff(own.1) < 2;
            assert!(same, "{name} {n}: {slow:?} {own:?}");
        }
    }
}

#[test]
fn a_jump_after_a_fall_is_the_jump_of_a_fresh_toy() {
    for (name, pattern) in toys::all() {
        for (rate, fall) in RATES.iter().flat_map(|rate| [(*rate, -4.5), (*rate, 4.5)]) {
            let [mut path, mut fresh] = [rate; 2].map(|rate| Path::of(&pattern, rate));
            for _ in 0..3 {
                (0..60).for_each(|_| drop(path.goes(flies(fall))));
                (0..720).for_each(|_| drop(path.goes(on_foot(0.0))));
                fresh.going = Going::default();
                for n in 0..30 {
                    let [jump, new] = [&mut path, &mut fresh].map(|path| path.goes(flies(4.5)));
                    let gap = (jump.lean - new.lean).abs() + (jump.tail - new.tail).abs();
                    assert!(gap < 0.05, "{name} at {rate} after {fall}, {n}: {gap}");
                }
            }
        }
    }
}

#[test]
fn a_toy_that_stands_keeps_its_pose_and_each_way_to_move_changes_it() {
    let (_, pattern) = toys::all().remove(0);
    let base = idle();
    let after = |way: Moves| {
        let mut path = Path::of(&pattern, 60.0);
        let pose = (0..121).fold(idle(), |_, _| path.goes(way));
        (pose, path.going.strides() > 0.99)
    };
    assert_eq!(after(on_foot(0.0)), (base.clone(), false));
    let ways = [on_foot(1.0), on_foot(4.0), flies(3.0), swims(1.0)].map(after);
    for (n, (pose, _)) in ways.iter().enumerate() {
        assert_ne!(*pose, base, "{n}");
        assert!(ways.iter().skip(n + 1).all(|way| way.0 != *pose), "{n}");
    }
    assert_eq!(ways.map(|(_, on_foot)| on_foot), [true, true, false, false]);
}
