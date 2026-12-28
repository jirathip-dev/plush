use loom_render::{Level, Mat4, Spot, Touchable, Vec3, Vertex, touch};
use plush_sewn::{Contact, Finished, Meeting, Outfit, Pattern, Place, Probe, Sewn, Surface, When};
use plushspec::PlushRigPose;

use super::{idle, plain};
use crate::toys;

pub(super) const TOGETHER: f32 = 1e-4;
pub(super) const HOLDS: When = When::new(1.0, 1.0, 0.5);
pub(super) const HELD: f32 = 1.5;

pub(super) struct Actor {
    pub(super) toy: Sewn,
    pub(super) pattern: Pattern,
    surface: Surface,
    skin: Touchable,
}

impl Actor {
    pub(super) fn new(pattern: Pattern, outfit: &Outfit, marks: &[(&str, Probe)]) -> Self {
        let toy = Sewn::dressed(&pattern, outfit);
        let marked =
            |surface: Surface, (name, probe): &(&str, Probe)| surface.marked(*name, *probe);
        let surface = marks.iter().fold(toy.surface(true), marked);
        Self {
            skin: surface.touchable(),
            toy,
            pattern,
            surface,
        }
    }

    pub(super) fn named(wanted: &str) -> Self {
        let mut all = toys::all().into_iter();
        let found = all.find(|(name, _)| *name == wanted);
        let (_, pattern) = found.unwrap_or_else(|| unreachable!("{wanted}"));
        Self::new(pattern, &Outfit::default(), &[])
    }

    pub(super) fn contact(&self, name: &str) -> Contact {
        let own = self.surface.contact(name);
        own.unwrap_or_else(|| unreachable!("no {name}"))
    }

    pub(super) fn drawn(&self, name: &str, pose: &PlushRigPose, place: Mat4) -> Vec3 {
        let posed = self.skin.pose(place, &self.toy.palette(pose, &plain()));
        let spot = self.surface.named(name);
        let at = posed.zip(spot).and_then(|(posed, spot)| posed.at(spot));
        at.map_or(Vec3::NAN, |at| at.at)
    }

    pub(super) fn finished(
        &self,
        pose: &PlushRigPose,
        meetings: &[Meeting],
        seconds: f32,
    ) -> Finished {
        self.toy
            .finished(pose, &plain(), Mat4::IDENTITY, meetings, seconds)
    }
}

pub(super) fn gaps(done: &Finished) -> f32 {
    done.met.iter().map(|met| met.gap).fold(0.0, f32::max)
}

pub(super) fn rough(arms: f32, elbows: f32) -> PlushRigPose {
    PlushRigPose {
        view: 0.0,
        arm_l: [arms, -8.0],
        arm_r: [arms, 8.0],
        elbow_l: elbows,
        elbow_r: elbows,
        ..idle()
    }
}

fn leaf() -> (Touchable, Spot) {
    let corner = |x: f32, z: f32| Vertex {
        at: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        uv: [0.0; 2],
        colour: [255; 4],
    };
    let corners = [
        corner(-0.1, -0.1),
        corner(-0.1, 0.1),
        corner(0.1, 0.1),
        corner(0.1, -0.1),
    ];
    let middle = Spot {
        triangle: 0,
        share: [0.0, 0.5],
        out: Vec3::ZERO,
    };
    (Touchable::mesh(&corners, &[0, 1, 2, 0, 2, 3]), middle)
}

#[test]
fn every_toy_brings_its_places_to_a_point_near_by() {
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            scope.spawn(move || {
                let actor = Actor::new(pattern, &Outfit::default(), &[]);
                let tall = actor.toy.height();
                let place = Mat4::from_translation(Vec3::new(3.0, 0.5, -2.0))
                    * Mat4::from_rotation_y(2.0)
                    * Mat4::from_scale(Vec3::splat(1.5));
                for (own, by) in [
                    (Place::LeftPalm, Vec3::new(-0.02, 0.04, 0.03)),
                    (Place::RightPalm, Vec3::new(-0.03, 0.02, -0.03)),
                    (Place::Nose, Vec3::new(0.03, -0.04, 0.04)),
                    (Place::RightEar, Vec3::new(-0.03, -0.02, 0.03)),
                    (Place::LeftSole, Vec3::new(-0.02, 0.04, 0.03)),
                ] {
                    let Some(contact) = actor.surface.contact(own) else {
                        continue;
                    };
                    let from = actor.drawn(own.name(), &idle(), place);
                    let to = from + place.transform_vector3(by * tall);
                    let asked = [contact.meets(to, HOLDS)];
                    let done = actor.toy.finished(&idle(), &plain(), place, &asked, HELD);
                    let off = actor.drawn(own.name(), &done.pose, place).distance(to);
                    assert!(off < TOGETHER, "{name} {own:?} is {off} off");
                    assert!((gaps(&done) - off).abs() < 1e-5, "{name} {own:?}");
                }
            });
        }
    });
}

#[test]
fn a_furry_palm_comes_to_a_leaf_that_sways_and_lets_it_go() {
    let actor = Actor::named("shaggy");
    let (leaf, middle) = leaf();
    let palm = actor.contact("right palm");
    let base = |seconds: f32| rough(-70.0 + 4.0 * (seconds * 2.0).sin(), 12.0);
    let still = actor.drawn("right palm", &base(1.0), Mat4::IDENTITY);
    let mut last: Option<(f32, f32)> = None;
    for frame in 0..=72_u8 {
        let seconds = f32::from(frame) / 24.0;
        let sway = 0.03 * (seconds * 3.0).sin();
        let there = Mat4::from_translation(still + Vec3::new(0.04 + sway, 0.07, 0.05))
            * Mat4::from_rotation_z(sway * 4.0);
        let leaf = leaf.pose(there, &[]);
        let leaf = leaf.unwrap_or_else(|| unreachable!("no leaf"));
        let to = leaf.at(middle).map_or(Vec3::NAN, |at| at.at);
        let done = actor.finished(&base(seconds), &[palm.meets(to, HOLDS)], seconds);
        let amount = HOLDS.amount(seconds);
        if amount <= 0.0 {
            assert_eq!(done.pose, base(seconds), "the author's own at {seconds}");
        }
        if amount >= 1.0 {
            assert!(gaps(&done) < TOGETHER, "{} at {seconds}", gaps(&done));
            let palette = actor.toy.palette(&done.pose, &plain());
            let own = actor.skin.pose(Mat4::IDENTITY, &palette);
            let met = own.and_then(|own| touch(&own, &leaf, 1.0, Level::Exact));
            let gap = met.map_or(f32::NAN, |met| met.skin.gap);
            assert!(gap < TOGETHER, "loom sees {gap} at {seconds}");
        }
        if let Some((was, before)) = last {
            let nearer = amount <= before || gaps(&done) < was + 0.004;
            assert!(nearer, "it draws back at {seconds}");
        }
        last = Some((gaps(&done), amount));
    }
}

#[test]
fn two_hard_hands_stay_on_one_tool_as_it_turns() {
    let actor = Actor::named("robot");
    let base = rough(-52.0, 24.0);
    let hands = ["left palm", "right palm"];
    let from = hands.map(|own| actor.drawn(own, &base, Mat4::IDENTITY));
    let middle = from[0].midpoint(from[1]) + Vec3::new(0.0, 0.03, 0.03);
    let half = Vec3::X * 0.17;
    for frame in 0..24_u8 {
        let turn = (f32::from(frame) * 0.26).sin() * 0.3;
        let tool = Mat4::from_translation(middle) * Mat4::from_rotation_z(turn);
        let grips = [-half, half].map(|at| tool.transform_point3(at));
        let asked = [
            actor.contact("left palm").meets(grips[0], HOLDS),
            actor.contact("right palm").meets(grips[1], HOLDS),
        ];
        let done = actor.finished(&base, &asked, HELD);
        for (own, to) in hands.into_iter().zip(grips) {
            let off = actor.drawn(own, &done.pose, Mat4::IDENTITY).distance(to);
            assert!(off < TOGETHER, "{own} slips {off} at a turn of {turn}");
        }
        let hand_over = [
            asked[0].clone(),
            Meeting {
                when: When::new(HELD + 0.2, 1.0, 0.4),
                ..asked[1].clone()
            },
        ];
        let done = actor.finished(&base, &hand_over, HELD);
        let held = done.met.first().map_or(f32::NAN, |met| met.gap);
        assert!(held < TOGETHER, "one slips {held} as the other comes");
    }
}

#[test]
fn a_broken_number_leaves_the_authors_pose() {
    let actor = Actor::named("wide");
    let palm = actor.contact("left palm");
    let done = actor.finished(&idle(), &[palm.meets(Vec3::NAN, HOLDS)], HELD);
    assert_eq!(done.pose, idle());
    assert!(gaps(&done).is_infinite());
    let flat = Mat4::from_scale(Vec3::ZERO);
    let asked = [palm.meets(Vec3::ONE, HOLDS)];
    let none = actor.toy.finished(&idle(), &plain(), flat, &asked, HELD);
    assert_eq!(none.pose, idle());
    assert_eq!(actor.finished(&idle(), &asked, f32::NAN).pose, idle());
    let far = actor.finished(&idle(), &[palm.meets(Vec3::splat(1e30), HOLDS)], HELD);
    assert!(
        actor
            .drawn("left palm", &far.pose, Mat4::IDENTITY)
            .is_finite()
    );
    assert!(actor.surface.contact("handle").is_none());
    assert_eq!(actor.finished(&idle(), &[], HELD).pose, idle());
}
