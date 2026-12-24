use loom_render::Vec3;
use plush_loom::{
    Activity, ArticulatedFrame, BodyShape, Expression, Idle, Look, PartSlot, Reaction, Species,
    activity_pose, frame_mat4,
};
use plushspec::PlushRigPose;

use crate::articulation::still;
use crate::gesture::assert_continuous;

fn shown(shape: &BodyShape, pose: &PlushRigPose, breath: f32) -> ArticulatedFrame {
    let idle = Idle {
        breath,
        ..still(0.0)
    };
    let look = Look {
        idle,
        ..Look::default()
    };
    shape.articulate(pose, &look)
}

pub fn lowest(frame: &ArticulatedFrame, of: impl Fn(PartSlot) -> bool) -> f32 {
    let parts = frame.parts.iter().filter(|part| of(part.slot));
    parts
        .map(|part| {
            let reach = part.local.transpose().transform_vector3(Vec3::Y) * part.size * 0.5;
            part.local.w_axis.y - reach.length()
        })
        .fold(f32::INFINITY, f32::min)
}

fn feet(shape: &BodyShape, pose: &PlushRigPose) -> [Vec3; 2] {
    let shoes = shape.rig.skeleton(pose, 0.0, 0.0).shoe;
    shoes.map(|shoe| frame_mat4(&shoe).w_axis.truncate())
}

fn bases() -> [PlushRigPose; 3] {
    let mut turned = activity_pose(Activity::Carry, Expression::Focused, 0.7);
    turned.view = 40.0;
    turned.knee_l = 24.0;
    turned.leg_l = [-14.0, 4.0];
    [
        activity_pose(Activity::Idle, Expression::Neutral, 0.0),
        activity_pose(Activity::Celebrate, Expression::Happy, 1.2),
        turned,
    ]
}

#[test]
fn motions_leave_and_return_to_the_base_or_join_at_the_downed_hold() {
    let shape = BodyShape::standard();
    for base in bases() {
        for reaction in Reaction::ALL {
            let at = |t| reaction.sample(&shape, &base, t);
            assert_eq!(at(f32::NAN), at(0.0));
            assert_eq!((at(-3.0), at(3.0)), (at(0.0), at(1.0)));
            assert_eq!(at(1.0) != base, reaction.holds(), "{reaction:?}");
            let mut lying = base.clone();
            lying.lie.0 = true;
            assert_eq!(reaction.sample(&shape, &lying, 0.5), lying);
        }
        let down = Reaction::Knockdown.sample(&shape, &base, 1.0);
        for (reaction, t) in [
            (Reaction::Downed, 0.0),
            (Reaction::Downed, 1.0),
            (Reaction::GetUp, 0.0),
        ] {
            assert_eq!(reaction.sample(&shape, &base, t), down);
        }
        assert_ne!(Reaction::Downed.sample(&shape, &base, 0.5), down);
        for leaves in [Reaction::Dodge, Reaction::Stagger, Reaction::Defeat] {
            assert_eq!(leaves.sample(&shape, &base, 0.0), base);
        }
    }
}

#[test]
fn every_reaction_is_continuous_repeatable_and_stays_on_the_ground() {
    for species in Species::ALL {
        let shape = species.shape();
        let count = if species == Species::Standard { 3 } else { 1 };
        for base in bases().into_iter().take(count) {
            for reaction in Reaction::ALL {
                sweep(
                    &shape,
                    &base,
                    reaction,
                    &format!("{reaction:?} of {species:?}"),
                );
            }
        }
    }
}

fn sweep(shape: &BodyShape, base: &PlushRigPose, reaction: Reaction, name: &str) {
    let floor = lowest(&shown(shape, base, 0.0), |_| true).min(0.0) - 2e-3;
    let mut prior: Option<(ArticulatedFrame, [Vec3; 2])> = None;
    for step in 0..=200_u16 {
        let t = f32::from(step) / 200.0;
        let pose = reaction.sample(shape, base, t);
        assert_eq!(pose, reaction.sample(shape, base, t));
        assert_eq!((&pose.eyes, pose.view), (&base.eyes, base.view));
        let frame = shown(shape, &pose, 1.0);
        let low = lowest(&frame, |_| true);
        assert!(low >= floor, "{name} at {t} sinks to {low}");
        let feet = feet(shape, &pose);
        if let Some((last, stood)) = prior {
            assert_continuous(frame.tool_socket, last.tool_socket);
            assert_continuous(frame.hat_socket, last.hat_socket);
            for (now, was) in feet.iter().zip(stood) {
                assert!(now.distance(was) < 0.03, "{name} at {t}: {was} to {now}");
            }
        }
        prior = Some((frame, feet));
    }
}

#[test]
fn planted_feet_stay_under_a_dodge_and_the_held_bodies_rest_on_the_ground() {
    for species in Species::ALL {
        let shape = species.shape();
        for base in bases() {
            let stood = feet(&shape, &base);
            for step in 0..=50_u8 {
                let pose = Reaction::Dodge.sample(&shape, &base, f32::from(step) / 50.0);
                for (now, was) in feet(&shape, &pose).iter().zip(stood) {
                    assert!(now.distance(was) < 2e-3, "{species:?} slid {was} to {now}");
                }
            }
            for reaction in [Reaction::Knockdown, Reaction::Defeat] {
                let held = reaction.sample(&shape, &base, 1.0);
                let frame = shown(&shape, &held, 1.0);
                let body = lowest(&frame, |slot| {
                    !matches!(slot, PartSlot::Leg | PartSlot::Foot)
                });
                assert!(
                    (-1e-3..0.045).contains(&body),
                    "{species:?} {reaction:?} {body}"
                );
                let soles = lowest(&frame, |slot| slot == PartSlot::Foot);
                assert!(
                    (-2e-3..0.02).contains(&soles),
                    "{species:?} soles at {soles}"
                );
                assert!(frame.head_top.y < shown(&shape, &base, 0.0).head_top.y - 0.2);
            }
        }
    }
}
