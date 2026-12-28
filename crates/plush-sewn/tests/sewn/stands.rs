use loom_render::{Mat4, Vec3};
use plush_loom::Posture;
use plush_sewn::pattern::Bone;
use plush_sewn::toy::seated;
use plush_sewn::{Outfit, Pattern, Probe};
use plushspec::PlushRigPose;

use super::idle;
use super::meets::{Actor, HELD, HOLDS, TOGETHER, gaps, rough};
use crate::toys;

const TURNS: f32 = 0.004;
const SOLES: [&str; 2] = ["left sole", "right sole"];
const TOES: [&str; 2] = ["left toe", "right toe"];

fn on_toes(wanted: &str) -> Actor {
    let mut all = toys::all().into_iter();
    let found = all.find(|(name, _)| *name == wanted);
    let (_, pattern) = found.unwrap_or_else(|| unreachable!("{wanted}"));
    let foot = pattern.shape().foot;
    let toe = foot.at + Vec3::Z * (foot.size.z * 0.35);
    let toe = Probe::new(Bone::Foot, toe, Vec3::NEG_Y);
    let marks = [(TOES[0], toe.left()), (TOES[1], toe)];
    Actor::new(pattern, &Outfit::default(), &marks)
}

fn stances(pattern: &Pattern) -> Vec<(String, PlushRigPose)> {
    let mut all = Vec::new();
    for [left, right] in [
        [0.0, 0.0],
        [-5.0, 5.0],
        [-10.0, 10.0],
        [-20.0, 20.0],
        [8.0, -8.0],
        [0.0, 12.0],
    ] {
        let mut pose = rough(-40.0, 0.0);
        (pose.leg_l[1], pose.leg_r[1]) = (left, right);
        all.push((format!("legs {left} {right}"), pose));
    }
    let shape = pattern.shape();
    let mut low = Posture::standing(&shape, &rough(-40.0, 0.0));
    low.pose.y -= 0.12 * shape.rig.hip_joint[1];
    all.push(("crouched".to_owned(), low.clone().grounded(&shape)));
    low.ankles[0].at.z += 0.05;
    low.ankles[1].at.z -= 0.05;
    all.push(("one foot ahead".to_owned(), low.grounded(&shape)));
    all
}

fn stays(actor: &Actor, [base, done]: [&PlushRigPose; 2], told: &str) {
    let slid = |name: &str| {
        let at = |pose| actor.drawn(name, pose, Mat4::IDENTITY);
        at(done).distance(at(base))
    };
    for (names, most) in [(SOLES, TOGETHER), (TOES, TURNS)] {
        let far = names.map(slid);
        let stays = far.iter().all(|far| *far < most);
        assert!(stays, "{told}: {names:?} slide {far:?}");
    }
}

fn reached(actor: &Actor, base: &PlushRigPose, by: Vec3) -> PlushRigPose {
    let to = actor.drawn("right palm", base, Mat4::IDENTITY) + by;
    let done = actor.finished(base, &[actor.contact("right palm").meets(to, HOLDS)], HELD);
    assert!(gaps(&done) < TOGETHER, "{} short", gaps(&done));
    done.pose
}

#[test]
fn soles_stay_on_the_ground_however_the_legs_are_set() {
    std::thread::scope(|scope| {
        for toy in ["velvet", "robot", "person"] {
            scope.spawn(move || {
                let actor = on_toes(toy);
                for (stance, base) in stances(&actor.pattern) {
                    let done = reached(&actor, &base, Vec3::new(0.0, -0.1, 0.1));
                    assert!(done.y < base.y - 1e-3, "{toy}, {stance}: no lower");
                    stays(&actor, [&base, &done], &format!("{toy}, {stance}"));
                }
            });
        }
    });
}

#[test]
fn soles_stay_with_a_leg_set_aside_and_nearly_straight() {
    std::thread::scope(|scope| {
        for toy in ["velvet", "robot", "person"] {
            scope.spawn(move || {
                let actor = on_toes(toy);
                let palm = actor.contact("right palm");
                let rig = actor.pattern.shape().rig;
                let (thigh, shin) = (Vec3::from(rig.knee), Vec3::from(rig.ankle));
                let straight = (thigh.z / thigh.y).atan() - (shin.z / shin.y).atan();
                let straight = straight.to_degrees();
                for bent in [-0.2, 0.0, 0.02, 0.05, 0.1, 0.4, 1.4, 5.0] {
                    for leg in [[10.0, 14.0], [-5.0, 8.0], [0.0, 20.0]] {
                        let mut base = rough(-40.0, 0.0);
                        (base.leg_r, base.knee_r) = (leg, straight + bent);
                        let from = actor.drawn("right palm", &base, Mat4::IDENTITY);
                        let asked = [palm.meets(from + Vec3::new(0.0, -0.1, 0.1), HOLDS)];
                        for seconds in [0.6, 0.75, 0.9, HELD] {
                            let done = actor.finished(&base, &asked, seconds);
                            let told = format!("{toy}, {leg:?}, {bent} at {seconds}");
                            stays(&actor, [&base, &done.pose], &told);
                            assert!(seconds < HELD || gaps(&done) < TOGETHER, "{told}");
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn a_seated_toy_keeps_its_seat_at_any_height() {
    for toy in ["velvet", "robot", "person"] {
        let actor = Actor::named(toy);
        let shape = actor.pattern.shape();
        for seat in [0.0, 0.1, 0.2, 0.3, 0.4, 0.6] {
            for kick in [-60.0, -15.0, 0.0, 15.0, 20.0, 30.0, 40.0, 60.0] {
                let mut base = rough(-40.0, 0.0);
                (base.leg_l[0], base.leg_r[0]) = (kick, kick);
                let sits = seated(&shape, &base, seat);
                let done = reached(&actor, &sits, Vec3::new(0.0, -0.08, 0.04));
                let sank = sits.y - done.y;
                assert!(
                    sank.abs() < TOGETHER,
                    "{toy} sinks {sank} on {seat}, {kick}"
                );
            }
        }
    }
}

fn legs(pose: &mut PlushRigPose) -> [&mut f32; 8] {
    let ([kick_l, wide_l], [kick_r, wide_r]) = (&mut pose.leg_l, &mut pose.leg_r);
    let (left, right) = (&mut pose.knee_l, &mut pose.knee_r);
    let (heel_l, heel_r) = (&mut pose.ankle_l, &mut pose.ankle_r);
    [kick_l, wide_l, left, heel_l, kick_r, wide_r, right, heel_r]
}

#[test]
fn a_broken_dial_or_a_toy_without_legs_still_reaches() {
    let actor = Actor::named("velvet");
    let by = Vec3::new(0.02, 0.03, -0.02);
    let broken = PlushRigPose {
        tail: f32::NAN,
        ..rough(-40.0, 10.0)
    };
    assert!(reached(&actor, &broken, by).tail.is_nan());
    for dial in 0..8 {
        for number in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            let mut base = rough(-40.0, 10.0);
            if let Some(own) = legs(&mut base).into_iter().nth(dial) {
                *own = number;
            }
            for by in [by, Vec3::new(0.0, -0.1, 0.1)] {
                let mut done = reached(&actor, &base, by);
                let told = [&mut base, &mut done].map(|pose| legs(pose).map(|own| own.to_bits()));
                assert_eq!(told[0], told[1], "leg dial {dial} is {number}");
                let limbs = [done.arm_l, done.arm_r, [done.elbow_l, done.elbow_r]];
                let trunk = [done.y, done.lean, done.roll, done.tail];
                let mut others = limbs.iter().flatten().chain(&trunk).chain(&done.head);
                let sound = others.all(|own| own.is_finite());
                assert!(sound, "leg dial {dial} is {number}: {done:?}");
            }
        }
    }
    let mut stumps = actor.pattern.clone();
    (stumps.rig.knee, stumps.rig.ankle) = ([0.0; 3], [0.0; 3]);
    let actor = Actor::new(stumps, &Outfit::default(), &[]);
    let done = reached(&actor, &rough(-40.0, 10.0), by);
    assert_eq!(done.y.to_bits(), idle().y.to_bits());
}

#[test]
fn a_leg_without_length_does_not_turn_when_its_sole_is_asked_for() {
    let actor = Actor::named("velvet");
    let whole = actor.pattern.clone();
    let real = (whole.rig.knee, whole.rig.ankle);
    for (bones, still) in [(([0.0; 3], [0.0; 3]), true), (real, false)] {
        let mut stumps = whole.clone();
        (stumps.rig.knee, stumps.rig.ankle) = bones;
        let actor = Actor::new(stumps, &Outfit::default(), &[]);
        for sole in SOLES {
            let mut base = rough(-40.0, 10.0);
            let from = actor.drawn(sole, &base, Mat4::IDENTITY);
            let to = from + Vec3::new(0.02, 0.01, 0.01);
            for seconds in [0.75, HELD] {
                let asked = [actor.contact(sole).meets(to, HOLDS)];
                let mut done = actor.finished(&base, &asked, seconds).pose;
                let told = [&mut base, &mut done].map(|pose| legs(pose).map(|own| own.to_bits()));
                assert_eq!(told[0] == told[1], still, "{sole}, {bones:?} at {seconds}");
            }
        }
    }
}
