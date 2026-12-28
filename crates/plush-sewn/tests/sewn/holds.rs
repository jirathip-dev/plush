use loom_render::{Mat4, Vec2, Vec3};
use plush_sewn::pattern::Bone;
use plush_sewn::{Outfit, Probe};
use plushspec::PlushRigPose;

use super::meets::{Actor, HELD, HOLDS, TOGETHER, gaps, rough};
use crate::toys;

const STILL: f32 = 0.002;
const STEP: f32 = 0.008;
const PALMS: [&str; 2] = ["left palm", "right palm"];

fn held(actor: &Actor, names: &[&str], there: &PlushRigPose) -> PlushRigPose {
    let asked = names.iter().map(|name| {
        let to = actor.drawn(name, there, Mat4::IDENTITY);
        actor.contact(name).meets(to, HOLDS)
    });
    let asked: Vec<_> = asked.collect();
    let done = actor.finished(&rough(-40.0, 0.0), &asked, HELD);
    let gap = gaps(&done);
    assert!(gap < TOGETHER, "{names:?} are {gap} off for {there:?}");
    done.pose
}

fn apart(actor: &Actor, one: &PlushRigPose, other: &PlushRigPose) -> f32 {
    let ends = |pose: &PlushRigPose| {
        let own = actor.pattern.rig.skeleton(pose, 0.0, 0.0);
        let [left, right] = own.paw;
        let [knee, foot] = [own.shin[0].origin, own.shoe[1].origin];
        [left, right, knee, foot, own.head.origin, [0.0, pose.y, 0.0]].map(Vec3::from)
    };
    let all = ends(one).into_iter().zip(ends(other));
    all.map(|(a, b)| a.distance(b)).fold(0.0, f32::max)
}

fn tailed([lean, roll, tail]: [f32; 3]) -> PlushRigPose {
    PlushRigPose {
        lean,
        roll,
        tail,
        ..rough(-40.0, 0.0)
    }
}

#[test]
fn a_place_on_the_torso_by_a_hip_leaves_both_soles_where_they_are() {
    let mut all = toys::all().into_iter();
    let velvet = all.find(|(name, _)| *name == "velvet");
    let (_, pattern) = velvet.unwrap_or_else(|| unreachable!("no velvet"));
    let seam = Vec3::from(pattern.shape().rig.hip_joint) - Vec3::from(pattern.rig.hips);
    let mut marks = Vec::new();
    for (names, way) in [
        (["low ahead", "ahead", "high ahead"], Vec3::Z),
        (["low behind", "behind", "high behind"], Vec3::NEG_Z),
    ] {
        for (name, up) in names.into_iter().zip([0.05, 0.07, 0.1]) {
            marks.push((name, Probe::new(Bone::Hips, seam + Vec3::Y * up, way)));
        }
    }
    marks.push((
        "side",
        Probe::new(Bone::Hips, seam + Vec3::Y * 0.1, Vec3::X),
    ));
    let actor = Actor::new(pattern, &Outfit::default(), &marks);
    let base = rough(-40.0, 0.0);
    for (name, _) in &marks {
        for own in [[8.0, -6.0, 0.0], [15.0, 10.0, 0.0], [-10.0, 5.0, 0.0]] {
            let to = actor.drawn(name, &tailed(own), Mat4::IDENTITY);
            let asked = [actor.contact(name).meets(to, HOLDS)];
            for seconds in [0.75, HELD] {
                let done = actor.finished(&base, &asked, seconds);
                let told = format!("{name}, {own:?} at {seconds}");
                assert!(seconds < HELD || gaps(&done) < TOGETHER, "{told}");
                for sole in ["left sole", "right sole"] {
                    let at = |pose| actor.drawn(sole, pose, Mat4::IDENTITY);
                    let slid = at(&base).distance(at(&done.pose));
                    assert!(slid < TOGETHER, "{told}: {sole} slides {slid}");
                }
            }
        }
    }
}

#[test]
fn a_tail_tip_comes_to_where_a_pose_has_it() {
    let actor = Actor::named("shaggy");
    for lean in [-15.0, 0.0, 15.0, 30.0] {
        for roll in [-15.0, 5.0, 15.0] {
            for tail in [-45.0, -20.0, 10.0, 45.0] {
                held(&actor, &["tail tip"], &tailed([lean, roll, tail]));
            }
        }
    }
}

#[test]
fn goals_that_hardly_move_hardly_move_the_toy() {
    let actor = Actor::named("velvet");
    let at = |lean: f32| {
        let mut there = tailed([lean, 18.0, 10.0]);
        there.arm_r[0] = -55.0;
        held(&actor, &["tail tip", "right palm"], &there)
    };
    let far = apart(&actor, &at(-19.989), &at(-19.9885));
    assert!(far < STILL, "it jumps {far}");
    let mut was = at(-20.0);
    for step in 1..=200_u8 {
        let lean = -20.0 + f32::from(step) * 5e-4;
        let now = at(lean);
        let far = apart(&actor, &was, &now);
        assert!(far < STILL, "it jumps {far} at {lean}");
        was = now;
    }
}

#[test]
fn two_hands_that_follow_moving_goals_never_jump() {
    let arms =
        |[swing_l, out_l, elbow_l]: [f32; 3], [swing_r, out_r, elbow_r]: [f32; 3]| PlushRigPose {
            arm_l: [swing_l, -out_l],
            elbow_l,
            arm_r: [swing_r, out_r],
            elbow_r,
            ..rough(-40.0, 0.0)
        };
    let paths = [
        [
            arms([-90.0, 0.0, 20.0], [-10.0, 30.0, 60.0]),
            arms([-60.0, 20.0, 50.0], [-30.0, 10.0, 90.0]),
        ],
        [
            arms([-20.0, 10.0, 80.0], [-80.0, 0.0, 10.0]),
            arms([0.0, 30.0, 40.0], [-100.0, 20.0, 40.0]),
        ],
        [
            arms([10.0, 0.0, 90.0], [10.0, 0.0, 90.0]),
            arms([-40.0, 40.0, 100.0], [20.0, 20.0, 60.0]),
        ],
        [
            arms([-100.0, 40.0, 0.0], [-100.0, 40.0, 0.0]),
            arms([-120.0, 0.0, 30.0], [-70.0, 50.0, 0.0]),
        ],
    ];
    std::thread::scope(|scope| {
        for toy in ["velvet", "shaggy", "robot"] {
            let paths = &paths;
            scope.spawn(move || {
                let actor = Actor::named(toy);
                for [from, to] in paths {
                    let at = |part: f32| {
                        let mut there = from.clone();
                        there.arm_l = Vec2::from(from.arm_l).lerp(to.arm_l.into(), part).into();
                        there.arm_r = Vec2::from(from.arm_r).lerp(to.arm_r.into(), part).into();
                        there.elbow_l += (to.elbow_l - from.elbow_l) * part;
                        there.elbow_r += (to.elbow_r - from.elbow_r) * part;
                        held(&actor, &PALMS, &there)
                    };
                    let mut was = at(0.0);
                    for step in 1..=200_u8 {
                        let now = at(f32::from(step) / 200.0);
                        let far = apart(&actor, &was, &now);
                        assert!(far < STEP, "{toy} jumps {far} at {step} of {from:?}");
                        was = now;
                    }
                }
            });
        }
    });
}

#[test]
fn what_a_meeting_does_not_need_keeps_every_bit() {
    let actor = Actor::named("velvet");
    let none = -0.0_f32;
    let mut base = PlushRigPose {
        tail: none,
        elbow_l: none,
        head: [none; 3],
        arm_l: [none; 2],
        ..rough(-40.0, 0.0)
    };
    base.arm_r = [-40.0, 8.0];
    let bits = |pose: &PlushRigPose| {
        let own = [pose.tail, pose.elbow_l, pose.splay, pose.view];
        let own = own.into_iter().chain(pose.head).chain(pose.arm_l);
        own.map(f32::to_bits).collect::<Vec<_>>()
    };
    let from = actor.drawn("right palm", &base, Mat4::IDENTITY);
    for by in [Vec3::new(0.02, 0.03, -0.02), Vec3::new(0.0, -0.1, 0.1)] {
        for seconds in [0.75, HELD] {
            let asked = [actor.contact("right palm").meets(from + by, HOLDS)];
            let done = actor.finished(&base, &asked, seconds).pose;
            assert_ne!(done.arm_r, base.arm_r);
            assert_eq!(bits(&done), bits(&base), "{by} at {seconds}");
        }
    }
}
