use loom_render::Vec3;
use plush_loom::{Activity, BodyShape, Expression, FootedWalker, Look, Reaction, SurfaceQuery};
use plushspec::PlushRigPose;

use crate::{Result, figure};

const STEPS: u8 = 200;

#[derive(Clone, Copy, Debug)]
struct Run {
    rise: f32,
    dt: f32,
    from: u8,
    to: [f32; 2],
}

type Far = fn(&Seen, &Seen) -> f32;

struct Seen {
    hips: f32,
    feet: [Vec3; 2],
    low: f32,
}

impl Run {
    fn poses(self, shape: &BodyShape) -> Result<Vec<PlushRigPose>> {
        let mut gait = figure()?.gait;
        (gait.stride_length, gait.step_height, gait.pace) = (0.30, 0.14, 1.4);
        let ground = SurfaceQuery::new(|_, z: f32| (self.rise * (z / 0.3).floor(), [0.0; 2]));
        let mut walker = FootedWalker::new(&shape.rig, gait, [0.0, 0.1], 0.0);
        let frames = (1..=90).map(|frame| {
            let towards = match frame {
                _ if frame < self.from => [0.0, 2.0],
                ..=54 => self.to,
                _ => [1.0, 1.0],
            };
            let (act, look) = (Activity::Walk, Expression::Neutral);
            walker.step(self.dt, Some(towards), act, look, &ground).pose
        });
        Ok(frames.collect())
    }
}

fn seen(shape: &BodyShape, pose: &PlushRigPose) -> Seen {
    let shoes = shape.rig.skeleton(pose, 0.0, 0.0).shoe;
    let parts = shape.articulate(pose, &Look::default()).parts;
    let low = parts.iter().map(|part| {
        let reach = part.local.transpose().transform_vector3(Vec3::Y) * part.size * 0.5;
        part.local.w_axis.y - reach.length()
    });
    Seen {
        hips: pose.y,
        feet: shoes.map(|shoe| Vec3::from(shoe.origin)),
        low: low.fold(f32::INFINITY, f32::min),
    }
}

fn hop(a: &Seen, b: &Seen) -> f32 {
    (a.hips - b.hips).abs()
}

fn whip(a: &Seen, b: &Seen) -> f32 {
    let ([al, ar], [bl, br]) = (a.feet, b.feet);
    al.distance(bl).max(ar.distance(br))
}

fn snap(at: impl Fn(f32) -> Seen, far: Far, ends: [f32; 2]) -> f32 {
    let [mut from, mut to] = ends;
    let (mut a, mut b) = (at(from), at(to));
    for _ in 0..10 {
        let half = f32::midpoint(from, to);
        let now = at(half);
        if far(&a, &now) > far(&now, &b) {
            (to, b) = (half, now);
        } else {
            (from, a) = (half, now);
        }
    }
    far(&a, &b)
}

fn moves_smoothly(shape: &BodyShape, base: &PlushRigPose, told: &str) {
    let floor = seen(shape, base).low.min(0.0) - 2e-3;
    let part = |step: u8| f32::from(step) / f32::from(STEPS);
    for reaction in Reaction::ALL {
        let at = |t: f32| seen(shape, &reaction.sample(shape, base, t));
        let (mut was, mut last) = (at(0.0), [0.0; 2]);
        for step in 1..=STEPS {
            let (now, t) = (at(part(step)), part(step));
            let told = format!("{told}, {reaction:?} at {t}");
            assert!(now.low >= floor, "{told}: {} is under {floor}", now.low);
            let moved = [hop(&now, &was), whip(&now, &was)];
            let kinds: [(&str, Far, f32); 2] = [("the hips", hop, 0.02), ("a foot", whip, 0.03)];
            for (((name, far, most), by), before) in kinds.into_iter().zip(moved).zip(last) {
                assert!(by < most, "{told}: {name} jumps by {by}");
                if by > 2e-3 + 1.3 * before {
                    let snap = snap(at, far, [part(step - 1), t]);
                    assert!(snap < 1e-3, "{told}: {name} snaps by {snap}");
                }
            }
            (was, last) = (now, moved);
        }
    }
}

#[test]
fn bug_184_no_reaction_jumps_from_the_turns_that_made_the_hips_or_a_foot_jump() -> Result {
    let shape = BodyShape::standard();
    let turns = [
        (0.08, 0.020, 26, [-1.2, -1.0], 51),
        (0.0, 0.025, 26, [1.552_206_5, -0.155_740_23], 64),
        (0.04, 0.0167, 26, [-0.641_228_1, 1.422_120_5], 84),
        (0.0, 0.025, 26, [-1.0, -1.0], 81),
        (0.0, 0.025, 26, [-1.0, -1.0], 74),
        (0.08, 0.0167, 29, [0.155_740_13, 1.552_206_5], 71),
        (0.08, 0.0167, 29, [-1.552_206_5, 0.155_74], 48),
        (0.0, 0.025, 29, [1.266_380_2, -0.910_978_14], 45),
        (0.08, 0.025, 26, [-1.0, -1.0], 78),
        (-0.05, 0.0167, 29, [-1.552_206_5, 0.155_74], 82),
        (0.0, 0.025, 22, [-1.552_206_5, 0.155_74], 52),
        (0.04, 0.033, 22, [-0.641_228_1, 1.422_120_5], 34),
        (0.08, 0.033, 22, [-0.1557, -1.5522], 75),
        (0.10, 0.020, 26, [1.2664, -0.9110], 65),
    ];
    for (rise, dt, from, to, frame) in turns {
        let run = Run { rise, dt, from, to };
        let poses = run.poses(&shape)?;
        let base = poses.get(frame - 1).ok_or("no such frame")?;
        moves_smoothly(&shape, base, &format!("{run:?}, frame {frame}"));
    }
    Ok(())
}
