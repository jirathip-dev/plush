mod acted;
mod backed;
mod baked;
mod bends;
mod blinks;
mod body;
mod broken;
mod clothes;
mod controls;
mod covers;
mod crests;
mod dents;
mod eases;
mod extremes;
mod faces;
mod fits;
mod flows;
mod follows;
mod fronts;
mod gaps;
mod garments;
mod gazes;
mod going;
mod hangs;
mod hats;
mod holds;
mod jabs;
mod layers;
mod leans;
mod lies;
mod lifts;
mod lips;
mod locks;
mod marks;
mod meets;
mod moves;
mod near;
mod nears;
mod outfits;
mod owns;
mod patches;
mod pelts;
mod people;
mod places;
mod plaits;
mod pressed;
mod pushes;
mod reacts;
mod recipes;
mod robots;
mod sides;
mod slim;
mod solid;
mod spines;
mod spots;
mod stands;
mod steps;
mod swings;
mod tears;
mod tight;
mod touches;
mod toys;
mod vast;
mod walks;
mod wools;

use plush_loom::{Activity, Expression, Face, Gesture, Look, Reaction, Talk, activity_pose};
use plush_sewn::Pattern;
use plush_sewn::toy::{Stride, airborne, seated, swimming};
use plushspec::PlushRigPose;

const GESTURES: [Gesture; 5] = [
    Gesture::Strike,
    Gesture::Brace,
    Gesture::Aim,
    Gesture::Cast,
    Gesture::Recoil,
];

fn idle() -> PlushRigPose {
    activity_pose(Activity::Idle, Expression::Neutral, 0.0)
}

fn motions(pattern: &Pattern) -> Vec<(String, PlushRigPose)> {
    let (shape, base) = (pattern.shape(), idle());
    let mut all = vec![("idle".to_owned(), base.clone())];
    for gesture in GESTURES {
        let pose = gesture.sample(&base, gesture.peak());
        all.push((format!("{gesture:?}"), pose));
    }
    for talk in Talk::ALL {
        all.push((format!("{talk:?}"), talk.sample(&base, 0.42)));
    }
    for reaction in Reaction::ALL {
        for t in [0.35, 0.7] {
            let pose = reaction.sample(&shape, &base, t);
            all.push((format!("{reaction:?} {t}"), pose));
        }
    }
    let stride = Stride::of(pattern);
    for part in [0.1, 0.7, 1.3] {
        let pose = stride.pose(&base, stride.step * part, 1.0);
        all.push((format!("walk {part}"), pose));
    }
    for part in [0.2, 0.75, 1.2] {
        let pose = stride.run(&base, stride.leap() * part, 1.0);
        all.push((format!("run {part}"), pose));
    }
    for climb in [0.9, 0.0, -0.9] {
        all.push((format!("jump {climb}"), airborne(&shape, &base, climb, 1.0)));
    }
    all.push(("swim".to_owned(), swimming(&shape, &base, [0.2, 1.0], 1.0)));
    for seat in [0.0, 0.4] {
        all.push((format!("seat {seat}"), seated(&shape, &base, seat)));
    }
    all
}

fn faced(face: Face) -> Look {
    Look { face, ..plain() }
}

fn named(wanted: &str) -> Pattern {
    let found = toys::all().into_iter().find(|(name, _)| *name == wanted);
    found.map_or_else(|| unreachable!("{wanted}"), |(_, pattern)| pattern)
}

fn needed<T>(got: Result<T, impl std::fmt::Display>) -> T {
    got.unwrap_or_else(|why| unreachable!("{why}"))
}

fn plain() -> Look {
    Look::default()
}
