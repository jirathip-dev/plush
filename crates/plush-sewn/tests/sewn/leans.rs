use loom_render::Skin;
use plush_loom::{Gesture, Talk};
use plush_sewn::toy::seated;
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Sewn};
use plushspec::PlushRigPose;

use super::solid::Solid;
use super::{idle, plain};
use crate::toys;

const ROWS: usize = 4;
const WIDENS: f32 = 0.06;
const NARROWS: f32 = 0.08;
const GESTURES: [Gesture; 5] = [
    Gesture::Strike,
    Gesture::Brace,
    Gesture::Aim,
    Gesture::Cast,
    Gesture::Recoil,
];

struct Hem {
    toy: Sewn,
    edge: Solid,
}

impl Hem {
    fn of(pattern: &Pattern, garment: Garment) -> Self {
        let first = Sewn::new(pattern).palette(&idle(), &plain()).len();
        let toy = Sewn::dressed(pattern, &Outfit::default().with(garment));
        let whole = Solid::of(toy.meshes(false), |_| true);
        let last = |joint: u8| {
            let slot = usize::from(joint).checked_sub(first);
            slot.is_some_and(|slot| slot % ROWS == ROWS - 1)
        };
        let hangs = |skin: &Skin| {
            let pulls = skin.joints.iter().zip(skin.weights);
            let own = pulls.filter(|(joint, _)| last(**joint));
            own.map(|(_, weight)| weight).sum::<f32>() > 0.9
        };
        let on = whole.at.iter().zip(&whole.skins);
        let on = on.filter(|(_, skin)| hangs(skin));
        let (at, skins): (Vec<_>, Vec<_>) = on.map(|(p, skin)| (*p, *skin)).unzip();
        assert!(at.len() > 20, "no hem hangs");
        let tris = Vec::new();
        let edge = Solid { at, skins, tris };
        Self { toy, edge }
    }

    fn wide(&self, pose: &PlushRigPose) -> f32 {
        let palette = self.toy.palette(pose, &plain());
        let (low, high) = self.edge.posed(&palette).box_of();
        let span = high - low;
        span.x.max(span.z) / self.toy.height()
    }
}

fn leaning(base: &PlushRigPose, lean: f32, roll: f32) -> PlushRigPose {
    let mut pose = base.clone();
    pose.lean += lean;
    pose.roll += roll;
    pose
}

fn leans(base: &PlushRigPose) -> Vec<(String, PlushRigPose)> {
    let mut all = Vec::new();
    for step in -4..=4_i8 {
        for roll in [-8.0, 0.0, 8.0] {
            let lean = f32::from(step) * 5.0;
            all.push((
                format!("lean {lean} roll {roll}"),
                leaning(base, lean, roll),
            ));
        }
    }
    all
}

fn from(
    motion: &str,
    base: &PlushRigPose,
    then: Vec<(String, PlushRigPose)>,
) -> Vec<(String, PlushRigPose)> {
    let first = std::iter::once((motion.to_owned(), base.clone()));
    first.chain(then).collect()
}

fn moves(base: &PlushRigPose) -> Vec<(String, PlushRigPose)> {
    let mut all = leans(base);
    for part in 1..12_u8 {
        let t = f32::from(part) / 12.0;
        for talk in Talk::ALL {
            all.push((format!("{talk:?} {t}"), talk.sample(base, t)));
        }
        for gesture in GESTURES {
            all.push((format!("{gesture:?} {t}"), gesture.sample(base, t)));
        }
    }
    for gesture in GESTURES {
        let pose = gesture.sample(base, gesture.peak());
        all.push((format!("{gesture:?} at its peak"), pose));
    }
    all
}

fn keeps_its_width(poses: impl Fn(&Pattern) -> Vec<Vec<(String, PlushRigPose)>> + Sync) {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let cuts = [
        ("robe", Garment::robe(felt)),
        ("coat", Garment::coat(felt)),
        ("skirt", Garment::skirt(felt)),
    ];
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            let poses = &poses;
            scope.spawn(move || {
                let sweeps = poses(&pattern);
                for (wears, garment) in cuts {
                    let hem = Hem::of(&pattern, garment);
                    for sweep in &sweeps {
                        let still = sweep.first().map_or(0.0, |(_, pose)| hem.wide(pose));
                        assert!(still > 0.1, "{name} {wears}: no hem");
                        for (motion, pose) in sweep {
                            let by = hem.wide(pose) - still;
                            assert!(
                                (-NARROWS..WIDENS).contains(&by),
                                "{name} {wears}, {motion}: {still} wide, then {by} more"
                            );
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn bug_100_a_standing_toys_hem_keeps_its_width_as_it_leans_and_gestures() {
    keeps_its_width(|_| vec![from("standing", &idle(), moves(&idle()))]);
}

#[test]
fn bug_100_a_seated_toys_hem_stays_on_its_lap_as_it_leans() {
    keeps_its_width(|pattern| {
        let shape = pattern.shape();
        let seats = [0.0, 0.4 * shape.rig.hips[1]];
        let sat = seats.map(|seat| seated(&shape, &idle(), seat));
        sat.map(|sat| from("seated", &sat, leans(&sat))).to_vec()
    });
}
