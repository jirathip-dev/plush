use plush_loom::{Activity, BodyShape, Expression, Look, Reaction, Species, Talk, activity_pose};
use plushspec::PlushRigPose;

use crate::articulation::ACTIVITIES;
use crate::gesture::{ALL as GESTURES, Clearance};

type Motion<'a> = (String, Box<dyn Fn(f32) -> PlushRigPose + 'a>);

fn motions<'a>(shape: &'a BodyShape, base: &'a PlushRigPose) -> Vec<Motion<'a>> {
    let mut all: Vec<Motion> = Vec::new();
    for gesture in GESTURES {
        let sample = move |t| gesture.sample(base, t);
        all.push((format!("{gesture:?}"), Box::new(sample)));
    }
    for talk in Talk::ALL {
        let sample = move |t| talk.sample(base, t);
        all.push((format!("{talk:?}"), Box::new(sample)));
    }
    for reaction in Reaction::ALL {
        let sample = move |t| reaction.sample(shape, base, t);
        all.push((format!("{reaction:?}"), Box::new(sample)));
    }
    all
}

fn never_deeper(species: Species, activity: Activity, phase: f32, steps: u8) {
    let shape = species.shape();
    let base = activity_pose(activity, Expression::Focused, phase);
    let reach = |pose: &PlushRigPose| Clearance::of(&shape.articulate(pose, &Look::default()));
    let floor = reach(&base).floor();
    for (name, sample) in motions(&shape, &base) {
        for step in 0..=steps {
            let at = f32::from(step) / f32::from(steps);
            let now = reach(&sample(at));
            assert!(
                now.clears(floor),
                "{name} of {species:?} over {activity:?} at phase {phase} time {at}: {now:?} < {floor:?}"
            );
        }
    }
}

#[test]
fn no_motion_pushes_a_paw_deeper_into_the_head_or_body_than_the_callers_pose() {
    for activity in ACTIVITIES {
        for phase in [0.0, 0.7, 1.56, 3.1, 4.8] {
            never_deeper(Species::Standard, activity, phase, 100);
        }
    }
}

#[test]
fn the_motions_keep_the_paws_clear_on_every_species() {
    for species in Species::ALL.into_iter().skip(1) {
        for activity in [Activity::Idle, Activity::Carry, Activity::Celebrate] {
            never_deeper(species, activity, 0.7, 25);
        }
    }
}
