use loom_render::{Mat4, Vec3};
use plush_loom::{
    Activity, ArticulatedPart, BodyShape, Expression, Face, Gaze, Idle, Look, PartSlot, Quadruped,
    Sides, activity_pose, frame_mat4,
};

use crate::articulation::still;

fn drawn(face: Face, idle: Idle) -> [Vec<ArticulatedPart>; 2] {
    let look = Look {
        face,
        idle,
        ..Look::default()
    };
    let four = Quadruped::default();
    let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let on_two = BodyShape::standard().articulate(&pose, &look);
    let on_four = four.articulate(&four.standing(Idle::default()), &look);
    [on_two.parts, on_four.parts]
}

fn brow(raise: f32, knit: f32) -> (f32, f32) {
    let shape = BodyShape::standard();
    let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let head = frame_mat4(&shape.rig.skeleton(&pose, 0.0, 0.0).head).inverse();
    let face = Face {
        raise: Sides::both(raise),
        knit: Sides::both(knit),
        ..Face::default()
    };
    let [parts, _] = drawn(face, Idle::default());
    let own = parts.iter().rfind(|part| part.slot == PartSlot::Brow);
    let own = head * own.map_or(Mat4::NAN, |part| part.local);
    (own.w_axis.y, own.x_axis.y.atan2(own.x_axis.x))
}

#[test]
fn raise_lifts_a_part_based_brow_and_knit_tilts_it_each_on_its_own() {
    let (rest, level) = brow(0.0, 0.0);
    assert!(level.abs() < 1e-5);
    let amounts = [-1.0, -0.5, 0.0, 0.5, 1.0];
    for raise in amounts {
        let (high, _) = brow(raise, 0.0);
        assert!((high - rest - 0.06 * raise).abs() < 1e-5, "{raise}: {high}");
        for knit in amounts {
            let (_, tilt) = brow(0.0, knit);
            assert!((tilt - 0.6 * knit).abs() < 1e-5, "{knit}: {tilt}");
            let (up, turn) = brow(raise, knit);
            assert!((up - high).abs() < 1e-5, "{knit} moves the brow");
            assert!((turn - tilt).abs() < 1e-5, "{raise} tilts the brow");
        }
    }
}

#[test]
fn broken_controls_give_whole_parts_as_if_at_rest_or_at_an_end() {
    type Set = fn(&mut Face, f32);
    let controls: [Set; 9] = [
        |face, own| face.gaze.pull = own,
        |face, own| {
            face.gaze = Gaze {
                at: Vec3::splat(own),
                pull: 1.0,
            }
        },
        |face, own| face.blink = Sides::both(own),
        |face, own| face.wide = Sides::both(own),
        |face, own| face.squint = Sides::both(own),
        |face, own| face.raise = Sides::both(own),
        |face, own| face.knit = Sides::both(own),
        |face, own| face.open = own,
        |face, own| face.smile = Sides::both(own),
    ];
    let with = |set: Set, own: f32| {
        let mut face = Face::default();
        set(&mut face, own);
        drawn(face, Idle::default())
    };
    let rest = drawn(Face::default(), Idle::default());
    for (i, set) in controls.into_iter().enumerate() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(with(set, bad), rest, "control {i} at {bad}");
        }
        for (far, end) in [(1e38, 1.3), (-1e38, -1.0)] {
            assert_eq!(with(set, far), with(set, end), "control {i} at {far}");
        }
    }
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(drawn(Face::default(), still(bad)), rest, "a blink of {bad}");
    }
    let whole = |part: &ArticulatedPart| part.local.is_finite() && part.size.is_finite();
    assert!(rest.iter().flatten().all(whole));
}
