use plushspec::PlushRigPose;
use proptest::prelude::*;

use crate::gesture::tests::any::{config, finite, point};
use crate::{
    ArticulatedPart, Face, Gaze, Idle, Look, PartSlot, Quadruped, Sides, Species, frame_mat4,
};

type Numbers = [f32; 6];

fn face([blink, wide, squint, raise, knit, smile]: [Sides; 6], open: f32) -> Face {
    let gaze = Gaze::default();
    Face {
        gaze,
        blink,
        wide,
        squint,
        raise,
        knit,
        open,
        smile,
    }
}

fn drawn(face: Face, blink: f32) -> [Vec<ArticulatedPart>; 2] {
    let idle = Idle {
        blink,
        ..Idle::default()
    };
    let look = Look {
        face,
        idle,
        ..Look::default()
    };
    let four = Quadruped::default();
    let on_two = Species::Standard
        .shape()
        .articulate(&PlushRigPose::default(), &look);
    [
        on_two.parts,
        four.articulate(&four.standing(Idle::default()), &look)
            .parts,
    ]
}

fn number() -> impl Strategy<Value = f32> {
    let broken = prop::sample::select(vec![f32::NAN, f32::INFINITY, f32::NEG_INFINITY]);
    prop_oneof![3 => -1.5_f32..1.5, 1 => finite(), 1 => broken]
}

fn sound(own: f32, low: f32, high: f32) -> f32 {
    if own.is_finite() {
        own.clamp(low, high)
    } else {
        0.0
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn broken_controls_give_whole_parts_as_if_at_rest_or_at_an_end(
        own in prop::array::uniform6(number()),
        [open, blink, pull] in prop::array::uniform3(number()),
        at in point(3.0),
    ) {
        let lows = [0.0, -1.0, 0.0, -1.0, -1.0, -1.0];
        let whole: Numbers = std::array::from_fn(|i| {
            let own = own.get(i).copied().unwrap_or(0.0);
            sound(own, lows.get(i).copied().unwrap_or(0.0), 1.0)
        });
        let mut broken = face(own.map(Sides::both), open);
        broken.gaze = Gaze { at: at * pull, pull };
        let got = drawn(broken, blink);
        let wanted = drawn(face(whole.map(Sides::both), sound(open, 0.0, 1.3)), sound(blink, 0.0, 1.0));
        prop_assert_eq!(&got, &wanted);
        prop_assert!(got.iter().flatten().all(|part| part.local.is_finite() && part.size.is_finite()));
    }

    #[test]
    fn each_side_of_a_face_moves_alone_and_raise_lifts_as_knit_tilts(
        [left, right] in prop::array::uniform2(prop::array::uniform6(-1.0_f32..1.0)),
    ) {
        let mut sides = left.map(Sides::both);
        sides.iter_mut().zip(right).for_each(|(own, right)| own.right = right);
        let [apart, _] = drawn(face(sides, 0.0), 0.0);
        let shape = Species::Standard.shape();
        let head = frame_mat4(&shape.rig.skeleton(&PlushRigPose::default(), 0.0, 0.0).head).inverse();
        for (own, on, side) in [(left, 0, -1.0), (right, 1, 1.0)] {
            let [both, _] = drawn(face(own.map(Sides::both), 0.0), 0.0);
            for slot in [PartSlot::Eye, PartSlot::Brow] {
                let of = |parts: &[ArticulatedPart]| {
                    parts.iter().filter(|part| part.slot == slot).nth(on).copied()
                };
                prop_assert_eq!(of(&apart), of(&both));
                let part = of(&both).filter(|_| slot == PartSlot::Brow);
                let Some(part) = part else { continue };
                let [_, _, _, raise, knit, _] = own;
                let brow = head * part.local;
                let (up, tilt) = (brow.w_axis.y - shape.head.brow.at.y, brow.x_axis.y.atan2(brow.x_axis.x));
                prop_assert!((up - 0.06 * raise).abs() < 1e-5, "{up} for {raise}");
                prop_assert!((tilt - side * 0.6 * knit).abs() < 1e-5, "{tilt} for {knit}");
            }
        }
    }
}
