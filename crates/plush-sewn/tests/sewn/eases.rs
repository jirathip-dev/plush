use loom_render::{Mat4, Vec3};
use plush_sewn::{Meeting, When};
use plushspec::PlushRigPose;

use super::hangs::gowned;
use super::idle;
use super::meets::{Actor, TOGETHER, rough};

const FIRST: When = When::new(1.0, 1.0, 0.5);
const SECOND: When = When::new(1.5, 1.0, 0.5);
const THIRD: When = When::new(1.4, 0.6, 0.6);
const JUMP: f32 = 0.012;

struct Film<'a> {
    actor: &'a Actor,
    base: PlushRigPose,
    asked: Vec<Meeting>,
}

impl<'a> Film<'a> {
    fn new(actor: &'a Actor, base: &PlushRigPose, all: &[(&str, When)], own: [f32; 4]) -> Self {
        let mut there = base.clone();
        [there.lean, there.roll, there.tail, there.head[1]] = own;
        there.arm_l[0] += 20.0;
        there.arm_r[0] -= 15.0;
        Self::to(actor, base, all, &there)
    }

    fn to(
        actor: &'a Actor,
        base: &PlushRigPose,
        all: &[(&str, When)],
        there: &PlushRigPose,
    ) -> Self {
        let asked = all.iter().map(|(name, when)| {
            let to = actor.drawn(name, there, Mat4::IDENTITY);
            actor.contact(name).meets(to, *when)
        });
        Self {
            actor,
            base: base.clone(),
            asked: asked.collect(),
        }
    }

    fn at(&self, seconds: f32) -> Vec<Vec3> {
        let done = self.actor.finished(&self.base, &self.asked, seconds);
        for (met, own) in done.met.iter().zip(&self.asked) {
            let slips = met.amount >= 1.0 && met.gap > TOGETHER;
            assert!(!slips, "{own:?} slips {} at {seconds}", met.gap);
        }
        let own = self.actor.pattern.rig.skeleton(&done.pose, 0.0, 0.0);
        let hips = [0.0, done.pose.y, 0.0];
        let [knees, feet] = [own.shin, own.shoe].map(|own| own.map(|own| own.origin));
        let ends = own.paw.into_iter().chain(knees).chain(feet);
        let ends = ends.chain([own.head.origin, hips]);
        ends.map(Vec3::from).collect()
    }

    fn runs(&self, [from, to]: [f32; 2], steps: u16, most: f32) {
        let mut was = self.at(from);
        for step in 1..=steps {
            let seconds = from + (to - from) * f32::from(step) / f32::from(steps);
            let now = self.at(seconds);
            let far = was.iter().zip(&now).map(|(a, b)| a.distance(*b));
            let far = far.fold(0.0, f32::max);
            assert!(far < most, "it jumps {far} at {seconds}");
            was = now;
        }
    }
}

#[test]
fn a_second_place_comes_while_the_first_is_held_and_neither_jumps() {
    let cases = [
        (
            "velvet",
            ["tail tip", "left ear"],
            [-18.0, -18.0, 10.0, -20.0],
        ),
        (
            "velvet",
            ["left ear", "tail tip"],
            [-18.0, -18.0, 10.0, -20.0],
        ),
        (
            "shaggy",
            ["tail tip", "right palm"],
            [8.0, 18.0, 30.0, 30.0],
        ),
        (
            "knitted",
            ["left palm", "left ear"],
            [12.0, -9.0, 0.0, 20.0],
        ),
        ("robot", ["right palm", "left sole"], [6.0, 4.0, 0.0, 0.0]),
    ];
    std::thread::scope(|scope| {
        for (toy, [first, second], own) in cases {
            scope.spawn(move || {
                let actor = Actor::named(toy);
                let all = [(first, FIRST), (second, SECOND)];
                let film = Film::new(&actor, &rough(-40.0, 0.0), &all, own);
                film.runs([0.5, 3.0], 300, JUMP);
            });
        }
    });
}

#[test]
fn neighbouring_moments_of_an_ease_have_neighbouring_poses() {
    let actor = Actor::named("velvet");
    let base = rough(-40.0, 0.0);
    let mut there = base.clone();
    [there.lean, there.roll, there.tail, there.head[1]] = [-18.0, -18.0, 10.0, -20.0];
    let all = [("tail tip", FIRST), ("left ear", SECOND)];
    let film = Film::to(&actor, &base, &all, &there);
    film.runs([1.169_001_8, 1.169_001_9], 1, 1e-4);
    film.runs([1.0, 1.5], 120, JUMP);
}

#[test]
fn three_places_come_and_go_one_after_another_without_a_jump() {
    let actor = Actor::named("velvet");
    let all = [("nose", FIRST), ("right palm", SECOND), ("tail tip", THIRD)];
    let own = [-10.0, 8.0, 15.0, -12.0];
    Film::new(&actor, &rough(-40.0, 0.0), &all, own).runs([0.5, 3.0], 200, JUMP);
}

#[test]
fn a_hand_comes_to_a_held_hem_without_a_jump() {
    let actor = gowned();
    let all = [("hem", FIRST), ("left palm", SECOND)];
    let mut there = PlushRigPose {
        lean: -10.0,
        ..idle()
    };
    (there.arm_l[0], there.elbow_l) = (there.arm_l[0] - 25.0, 25.0);
    Film::to(&actor, &idle(), &all, &there).runs([1.0, 1.5], 12, 0.05);
}

#[test]
fn a_meeting_that_comes_later_changes_nothing_for_one_long_gone() {
    let actor = Actor::named("velvet");
    let base = rough(-40.0, 0.0);
    let own = [-18.0, -18.0, 10.0, -20.0];
    let far = When::new(9.0, 1.0, 0.5);
    let both = Film::new(
        &actor,
        &base,
        &[("tail tip", FIRST), ("left ear", far)],
        own,
    );
    let alone = Film::new(&actor, &base, &[("tail tip", FIRST)], own);
    for seconds in [0.8, 1.5, 2.2] {
        assert_eq!(both.at(seconds), alone.at(seconds), "at {seconds}");
    }
}
