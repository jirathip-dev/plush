use loom_physics::{Hold, Kind, Part, Piece, PieceId, Shape, World};
use loom_render::{Mat4, Vec3, Vertex};
use plush_sewn::Sewn;
use plushspec::{PlushRigPose, SoftFrame, SoftLate, SoftMotion};

use super::pressed::SECONDS;
use super::{idle, plain};
use crate::toys;

const STEPS: u8 = 8;
const SPRING: f32 = 1.5;

type Loose = (&'static str, fn(&SoftLate) -> [f32; 4]);

struct Swing {
    root: PieceId,
    hung: PieceId,
    bob: Vec3,
}

fn pull(world: &mut World, swing: &Swing, frame: Mat4) {
    let to = frame.transform_point3(swing.bob);
    let from = world.piece(swing.hung);
    let from = from.map_or(to, |hung| hung.matrix().transform_point3(swing.bob));
    world.press(swing.hung, (to - from) * SPRING, from);
}

fn hang(world: &mut World, frame: Mat4, along: Vec3) -> Swing {
    let (_, turn, at) = frame.to_scale_rotation_translation();
    let root = Piece::new(Kind::Moved, [Shape::Ball { radius: 0.01 }]).placed(at, turn);
    let middle = along * 0.12;
    let bob = Part {
        at: middle,
        density: 80.0,
        ..Part::from(Shape::Ball { radius: 0.03 })
    };
    let mut hung = Piece::new(Kind::Free, [bob]);
    hung.spin_drag = 12.0;
    hung.drag = 12.0;
    let [root, hung] = [root, hung.placed(at, turn)].map(|piece| world.add(piece));
    let hold = Hold::Ball {
        swing: 1.2,
        twist: 0.3,
        stiffness: 0.0,
    };
    let along = frame.transform_vector3(along);
    let joint = world.join([root, hung], at, along, hold);
    assert!(joint.is_some());
    let bob = middle;
    Swing { root, hung, bob }
}

fn swung(toy: &Sewn, frames: u16, pose: impl Fn(f32) -> PlushRigPose) -> SoftMotion {
    let mut world = World::default();
    world.gravity = Vec3::ZERO;
    let start = toy.loose(&pose(0.0), &plain());
    let ways = [Vec3::Y, Vec3::Y, Vec3::NEG_Z];
    let own = [start.ear_l, start.ear_r, start.tail].into_iter().zip(ways);
    let swings: Vec<Swing> = own
        .map(|(frame, along)| hang(&mut world, frame, along))
        .collect();
    let mut steps = 0.0;
    let mut told = Vec::new();
    for _ in 0..frames {
        let mut loose = start;
        for _ in 0..STEPS {
            steps += 1.0;
            let dt = SECONDS / f32::from(STEPS);
            loose = toy.loose(&pose(steps * dt), &plain());
            for (swing, frame) in swings.iter().zip([loose.ear_l, loose.ear_r, loose.tail]) {
                let (_, turn, at) = frame.to_scale_rotation_translation();
                world.carry(swing.root, at, turn, dt);
                pull(&mut world, swing, frame);
            }
            world.step(dt, &|_| -100.0);
        }
        let mut now = swings
            .iter()
            .filter_map(|swing| Some(world.piece(swing.hung)?.matrix()));
        let now = [(); 3].map(|()| now.next().unwrap_or_default());
        told.push(SoftFrame {
            late: loose.late(now),
            ..SoftFrame::default()
        });
    }
    SoftMotion {
        schema_version: 1,
        id: "swung".into(),
        seconds: SECONDS,
        grain: 0.1,
        frames: told,
    }
}

fn angle([.., w]: [f32; 4]) -> f32 {
    2.0 * w.abs().min(1.0).acos()
}

fn turned(seconds: f32) -> PlushRigPose {
    let to = (seconds * 5.0).min(1.0) * 50.0;
    PlushRigPose { view: to, ..idle() }
}

#[test]
fn ears_and_tail_follow_late_and_come_to_rest() {
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        let motion = swung(&toy, 96, turned);
        let read = motion
            .to_json()
            .map(|json| SoftMotion::from_json_str(&json));
        assert!(matches!(read, Ok(Ok(read)) if read == motion), "{name}");
        let parts: [Loose; 3] = [
            ("left ear", |late| late.ear_l),
            ("right ear", |late| late.ear_r),
            ("tail", |late| late.tail),
        ];
        for (part, own) in parts {
            let all: Vec<f32> = motion.frames.iter().map(|f| angle(own(&f.late))).collect();
            let most = all.iter().take(8).copied().fold(0.0, f32::max);
            assert!(most > 0.12, "{name}: the {part} is never late: {most}");
            let last = all.last().copied().unwrap_or(f32::MAX);
            assert!(
                last < most * 0.2,
                "{name}: the {part} stays {last} of {most} late"
            );
        }
    }
}

#[test]
fn a_toy_that_stands_still_has_nothing_late() {
    let toy = Sewn::new(&toys::all().remove(1).1);
    for frame in swung(&toy, 24, |_| idle()).frames {
        for late in [frame.late.ear_l, frame.late.ear_r, frame.late.tail] {
            assert!(angle(late) < 2e-3, "{late:?}");
        }
    }
}

#[test]
fn what_no_simulation_has_turned_is_not_late_and_changes_no_bit_of_a_pose() {
    let bits = |all: &[Mat4]| -> Vec<_> {
        let own = all.iter().map(|own| own.to_cols_array().map(f32::to_bits));
        own.collect()
    };
    let turns = [-170.0, -13.0, 0.0, 1.0, 17.0, 90.0, 180.0];
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        let follower = toy.follower(&swung(&toy, 0, |_| idle()), true);
        let poses = turns.into_iter().flat_map(|view| {
            let own = move |lean: f32| PlushRigPose {
                view,
                lean,
                roll: 17.0 - lean,
                tail: lean + 3.0,
                head: [lean * 0.5, view * 0.2, 5.0],
                ..idle()
            };
            [0.0, 13.0, -21.0].map(own)
        });
        let told = PlushRigPose {
            view: 1.0,
            lean: 13.0,
            roll: 17.0,
            tail: 16.0,
            ..PlushRigPose::default()
        };
        for pose in poses.chain([told]) {
            let own = toy.loose(&pose, &plain());
            let all = [own.ear_l, own.ear_r, own.tail];
            let held = all.map(|own| {
                let (_, turn, at) = own.to_scale_rotation_translation();
                Mat4::from_rotation_translation(turn, at + Vec3::ONE)
            });
            for now in [all, held] {
                let late = own.late(now);
                assert_eq!(late, SoftLate::default(), "{name}: {pose:?}");
                let frame = SoftFrame {
                    late,
                    ..SoftFrame::default()
                };
                let bent = follower.bent(&toy, &frame, &pose, &plain());
                let want = toy.palette(&pose, &plain());
                assert_eq!(bits(&bent.palette), bits(&want), "{name}: {pose:?}");
            }
            let little = all.map(|own| own * Mat4::from_rotation_x(1e-3));
            let late = own.late(little);
            for late in [late.ear_l, late.ear_r, late.tail] {
                let [x, ..] = late;
                assert!((x - 5e-4).abs() < 1e-6, "{name}: {late:?}");
            }
        }
    }
}

#[test]
fn a_late_ear_turns_about_its_root_and_takes_nothing_else_along() {
    let quarter = [0.0, 0.0, 0.5_f32.sqrt(), 0.5_f32.sqrt()];
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        let loose = toy.loose(&idle(), &plain());
        let motion = SoftMotion {
            schema_version: 1,
            id: "late".into(),
            seconds: SECONDS,
            grain: 0.1,
            frames: Vec::new(),
        };
        let follower = toy.follower(&motion, true);
        let posed = |late: SoftLate| {
            let frame = SoftFrame {
                late,
                ..SoftFrame::default()
            };
            let bent = follower.bent(&toy, &frame, &idle(), &plain());
            follower.vertices(&toy, &bent)
        };
        let still = SoftLate::default();
        let calm = posed(still);
        let left = SoftLate {
            ear_l: quarter,
            ..still
        };
        let tail = SoftLate {
            tail: quarter,
            ..still
        };
        for (late, root, joint) in [(left, loose.ear_l, 4), (tail, loose.tail, 3)] {
            let root = root.w_axis.truncate();
            let skins = toy.meshes(true).iter().flat_map(|mesh| &mesh.skins);
            let (mut whole, mut moved) = (0, 0);
            for ((was, is), skin) in calm.iter().zip(&posed(late)).zip(skins) {
                let at = |own: &Vertex| Vec3::from(own.at);
                let went = at(was).distance(at(is));
                let rigid = skin.weights.first() == Some(&1.0);
                if rigid && skin.joints.first() == Some(&joint) {
                    let [was, is] = [was, is].map(|own| at(own).distance(root));
                    assert!((was - is).abs() < 1e-4, "{name}: {was} to {is}");
                    whole += 1;
                }
                let head = skin.joints.first() == Some(&1) || skin.joints.first() == Some(&0);
                if rigid && head {
                    assert!(went <= 0.0, "{name}: {went}");
                }
                moved += usize::from(went > 1e-3);
            }
            assert!(whole == 0 || moved > 0, "{name}: nothing turned");
        }
    }
}
