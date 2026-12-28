use loom_render::{Mat4, Vec3};
use plush_sewn::toy::seated;
use plush_sewn::{Finished, When};
use plushspec::PlushRigPose;

use super::idle;
use super::meets::{Actor, HELD, HOLDS, TOGETHER, gaps, rough};

const JUMP: f32 = 0.006;
const SWING: f32 = 2.0;

#[test]
fn what_is_out_of_reach_is_neared_as_far_as_the_joints_go() {
    for name in ["shaggy", "robot"] {
        let actor = Actor::named(name);
        let base = rough(-60.0, 10.0);
        let from = actor.drawn("right palm", &base, Mat4::IDENTITY);
        let to = from + Vec3::new(0.1, 0.35, 0.6) * actor.toy.height();
        let done = actor.finished(&base, &[actor.contact("right palm").meets(to, HOLDS)], HELD);
        let off =
            |pose: &PlushRigPose| actor.drawn("right palm", pose, Mat4::IDENTITY).distance(to);
        let gap = gaps(&done);
        assert!((off(&done.pose) - gap).abs() < 1e-5, "{name} tells {gap}");
        assert!(gap > 0.1 && gap < off(&base) - 0.1, "{name}: {gap}");
        for by in [-1.0, 1.0_f32] {
            let mut tries = [(); 3].map(|()| done.pose.clone());
            tries[0].arm_r[0] += by;
            tries[1].arm_r[1] += by;
            tries[2].elbow_r = (tries[2].elbow_r + by).max(0.0);
            for near in tries {
                assert!(off(&near) > gap - TOGETHER, "{name} could come nearer");
            }
        }
        let pose = &done.pose;
        assert!(pose.lean <= 45.0 + 1e-3 && pose.roll.abs() <= 20.0 + 1e-3);
        assert!((0.0..=140.0).contains(&pose.elbow_r) && pose.arm_r[0] >= -180.0);
        let bones = |pose| {
            let own = actor.pattern.rig.skeleton(pose, 0.0, 0.0);
            let at = [
                own.arm[1],
                own.fore[1],
                own.leg[0],
                own.shin[0],
                own.shoe[0],
            ];
            let [arm, fore, leg, shin, shoe] = at.map(|own| Vec3::from(own.origin));
            let paw = Vec3::from(own.paw[1]);
            [
                arm.distance(fore),
                fore.distance(paw),
                leg.distance(shin),
                shin.distance(shoe),
            ]
        };
        for (was, now) in bones(&base).into_iter().zip(bones(pose)) {
            assert!(
                (was - now).abs() < 1e-5,
                "{name} stretches from {was} to {now}"
            );
        }
    }
}

#[test]
fn arm_body_and_legs_share_a_low_reach_and_nothing_else_moves() {
    let actor = Actor::named("velvet");
    let base = rough(-40.0, 0.0);
    let from = actor.drawn("right palm", &base, Mat4::IDENTITY);
    let to = from + Vec3::new(0.0, -0.10, 0.10) * actor.toy.height();
    let done = actor
        .finished(&base, &[actor.contact("right palm").meets(to, HOLDS)], HELD)
        .pose;
    assert_ne!(done.arm_r, base.arm_r);
    assert!(done.lean > base.lean + 1.0, "the body does not help");
    assert!(done.y < base.y && done.knee_l > base.knee_l, "nor the legs");
    let own = |pose: &PlushRigPose| {
        let told = (
            pose.arm_l,
            pose.elbow_l,
            pose.head,
            pose.tail,
            pose.view,
            pose.splay,
        );
        (told, pose.label.clone(), pose.eyes.clone())
    };
    assert_eq!(own(&done), own(&base));
    let feet = |pose| actor.pattern.rig.skeleton(pose, 0.0, 0.0).shoe;
    for (was, now) in feet(&base).into_iter().zip(feet(&done)) {
        let slid = Vec3::from(was.origin).distance(Vec3::from(now.origin));
        assert!(slid < TOGETHER, "a foot slides {slid}");
    }
    let nose = actor.drawn("nose", &base, Mat4::IDENTITY) + Vec3::new(0.05, -0.02, 0.04);
    let done = actor
        .finished(&base, &[actor.contact("nose").meets(nose, HOLDS)], HELD)
        .pose;
    assert!(
        done.head[0] < base.head[0] - 1.0 && done.lean > base.lean,
        "the head does it alone"
    );
}

#[test]
fn a_moment_has_one_pose_whatever_was_asked_before_and_never_jumps() {
    let actor = Actor::named("knitted");
    let sits = seated(&actor.pattern.shape(), &idle(), 0.3);
    for base in [idle(), sits] {
        let names = ["left palm", "nose"];
        let from = names.map(|own| actor.drawn(own, &base, Mat4::IDENTITY));
        let ask = |seconds: f32| {
            let by = Vec3::new(0.02 * seconds.sin(), -0.03, 0.05);
            let whens = [HOLDS, When::new(1.3, 0.4, 0.6)];
            let all = names.into_iter().zip(from).zip(whens);
            let all = all.map(|((own, at), when)| actor.contact(own).meets(at + by, when));
            actor.finished(&base, &all.collect::<Vec<_>>(), seconds)
        };
        let film: Vec<Finished> = (0..=60_u8).map(|i| ask(f32::from(i) / 24.0)).collect();
        for i in (0..=60_u8).rev().step_by(7) {
            let live = ask(f32::from(i) / 24.0);
            assert_eq!(film.get(usize::from(i)), Some(&live), "frame {i}");
        }
        let ends = |seconds: f32| {
            let own = actor.pattern.rig.skeleton(&ask(seconds).pose, 0.0, 0.0);
            let [left, right] = own.paw;
            [
                left,
                right,
                own.head.origin,
                own.shin[0].origin,
                own.shoe[1].origin,
            ]
            .map(Vec3::from)
        };
        let mut was = ends(0.0);
        for step in 1..=600_u16 {
            let seconds = f32::from(step) / 240.0;
            let now = ends(seconds);
            let far = was.iter().zip(&now).map(|(a, b)| a.distance(*b));
            let far = far.fold(0.0, f32::max);
            assert!(far < JUMP, "it jumps {far} at {seconds}");
            was = now;
        }
    }
}

#[test]
fn two_places_that_a_pose_brings_together_are_both_met() {
    let goals = [
        ("velvet", "nose", [-15.0, -10.0, 10.0, -10.0]),
        ("velvet", "nose", [8.0, -10.0, 10.0, -20.0]),
        ("velvet", "nose", [15.0, 18.0, 10.0, 30.0]),
        ("velvet", "left ear", [-18.0, -18.0, 10.0, -20.0]),
        ("shaggy", "nose", [-18.0, -18.0, 30.0, -20.0]),
        ("shaggy", "right palm", [8.0, 18.0, 30.0, 30.0]),
    ];
    std::thread::scope(|scope| {
        for (toy, other, own) in goals {
            scope.spawn(move || {
                let actor = Actor::named(toy);
                let base = rough(-40.0, 0.0);
                let mut there = base.clone();
                [there.lean, there.roll, there.tail, there.head[1]] = own;
                let asked = ["tail tip", other].map(|name| {
                    let to = actor.drawn(name, &there, Mat4::IDENTITY);
                    actor.contact(name).meets(to, HOLDS)
                });
                let done = actor.finished(&base, &asked, HELD);
                assert!(gaps(&done) < TOGETHER, "{toy} {own:?}: {}", gaps(&done));
                let trunk = |pose: &PlushRigPose| {
                    let [nod, turn, tilt] = pose.head;
                    [pose.lean, pose.roll, nod, turn, tilt, pose.tail]
                };
                let mut was = trunk(&base);
                for step in 0..=60_u8 {
                    let seconds = 0.5 + f32::from(step) / 120.0;
                    let now = trunk(&actor.finished(&base, &asked, seconds).pose);
                    let far = was.iter().zip(&now).map(|(a, b)| (a - b).abs());
                    let far = far.fold(0.0, f32::max);
                    assert!(far < SWING, "{toy} {own:?} swings {far} at {seconds}");
                    was = now;
                }
            });
        }
    });
}
