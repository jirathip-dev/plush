use loom_render::{Mat4, Vec3};
use plush_sewn::pattern::Bone;
use plush_sewn::{Finished, Probe};
use plushspec::PlushRigPose;

use super::idle;
use super::meets::{Actor, HELD, HOLDS, TOGETHER, gaps};
use crate::{outfits, toys};

const SWAY: f32 = 7.0;

pub(super) fn gowned() -> Actor {
    let gown = outfits::all().into_iter().find(|(name, _)| *name == "gown");
    let person = toys::all().into_iter().find(|(name, _)| *name == "person");
    let Some(((_, gown), (_, pattern))) = gown.zip(person) else {
        unreachable!("no gown for a person");
    };
    let on = |high: f32, way: Vec3| Probe::new(Bone::Hips, Vec3::Y * high, way);
    let marks = [
        ("hem", on(-0.35, Vec3::Z)),
        ("train", on(-0.30, Vec3::NEG_Z)),
        ("side", on(-0.25, Vec3::X)),
    ];
    Actor::new(pattern, &gown, &marks)
}

fn told(actor: &Actor, name: &str, done: &Finished, to: Vec3) -> f32 {
    let off = actor.drawn(name, &done.pose, Mat4::IDENTITY).distance(to);
    let gap = done.met.first().map_or(f32::NAN, |met| met.gap);
    assert!((gap - off).abs() < 1e-5, "{name} is {off} off, not {gap}");
    off
}

fn bent(lean: f32, roll: f32) -> PlushRigPose {
    PlushRigPose {
        lean,
        roll,
        ..idle()
    }
}

#[test]
fn a_place_on_hanging_cloth_meets_where_a_pose_has_brought_it() {
    let actor = gowned();
    let bends = [
        (-10.0, 0.0),
        (10.0, 0.0),
        (25.0, 0.0),
        (0.0, 10.0),
        (0.0, -15.0),
        (8.0, -6.0),
    ];
    std::thread::scope(|scope| {
        for name in ["hem", "train", "side"] {
            let actor = &actor;
            scope.spawn(move || {
                for (lean, roll) in bends {
                    let to = actor.drawn(name, &bent(lean, roll), Mat4::IDENTITY);
                    let asked = [actor.contact(name).meets(to, HOLDS)];
                    let done = actor.finished(&idle(), &asked, HELD);
                    let off = told(actor, name, &done, to);
                    assert!(off < TOGETHER, "{name} is {off} off for {lean} {roll}");
                }
            });
        }
    });
    let from = actor.drawn("hem", &idle(), Mat4::IDENTITY);
    let to = from + Vec3::new(0.0, 0.3, 0.3);
    let done = actor.finished(&idle(), &[actor.contact("hem").meets(to, HOLDS)], HELD);
    assert!(told(&actor, "hem", &done, to) < from.distance(to));
}

#[test]
fn a_hand_and_a_hem_come_together_and_ease_in_without_a_jump() {
    let actor = gowned();
    let mut there = bent(-10.0, 0.0);
    (there.arm_l[0], there.elbow_l) = (there.arm_l[0] - 25.0, 25.0);
    let asked = ["hem", "left palm"].map(|name| {
        let to = actor.drawn(name, &there, Mat4::IDENTITY);
        actor.contact(name).meets(to, HOLDS)
    });
    let mut was = idle();
    for part in 0..=12_u8 {
        let seconds = HOLDS.start + (HOLDS.arrive - HOLDS.start) * f32::from(part) / 12.0;
        let done = actor.finished(&idle(), &asked, seconds);
        let now = &done.pose;
        let far = (now.lean - was.lean).abs().max((now.roll - was.roll).abs());
        assert!(far < SWAY, "the body swings {far} at {seconds}");
        if part == 12 {
            assert!(gaps(&done) < TOGETHER, "{} apart", gaps(&done));
        }
        was = done.pose;
    }
}
