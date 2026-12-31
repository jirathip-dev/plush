use super::*;
use crate::math::{length, sub};
use crate::tests::cycles::config;
use crate::walk::tests::slope;
use proptest::prelude::*;

const NEAR: f32 = 1e-5;

fn spot() -> impl Strategy<Value = [f32; 2]> {
    prop::array::uniform2(-0.3_f32..0.3)
}

fn foot(xz: [f32; 2]) -> Foot {
    let at = [xz[0], 0.0, xz[1]];
    Foot {
        xz,
        height: None,
        planted: true,
        from: at,
        to: at,
        start: 0.0,
        lead: 0.0,
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_lifted_foot_goes_straight_to_where_it_lands_and_then_stays(
        ground in slope(),
        from in spot(),
        land in spot(),
        lift in 0.0_f32..0.2,
        start in 0.0_f32..0.9,
        parts in prop::collection::vec(0.0_f32..1.0, 0..6),
    ) {
        let mut foot = foot(from);
        let on = |[x, z]: [f32; 2]| [x, ground.at(x, z).height, z];
        for part in [0.0].into_iter().chain(parts).chain([1.0]) {
            let got = foot.lift(land, start + (1.0 - start) * part, lift, &ground);
            let [x, y, z] = lerp(on(from), on(land), part);
            prop_assert!(length(sub(got.point, [x, y + lift, z])) < NEAR, "{part}");
            prop_assert!((got.ground - y).abs() < NEAR && !got.planted);
        }
        let tether = Tether {
            spot: land,
            forward: [0.0, 1.0],
            stride: 0.2,
            hip: land,
            reach: 1.0,
            spread: 1.0,
        };
        for _ in 0..3 {
            let got = foot.plant(true, 1.0, &tether, &ground);
            prop_assert!(got.planted && got.slope.map(f32::to_bits) == ground.rise.map(f32::to_bits));
            prop_assert!(length(sub(got.point, on(land))) < NEAR, "{:?}", got.point);
        }
    }

    #[test]
    fn a_standing_foot_moves_only_as_far_as_its_leg_and_its_spot_pull_it(
        ground in slope(),
        own in prop::array::uniform2(-2.0_f32..2.0),
        spot in spot(),
        turn in -3.0_f32..3.0,
        stride in 0.05_f32..0.3,
        [reach, narrow] in [0.05_f32..0.6, 0.5_f32..1.0],
        lead in -1.0_f32..1.0,
    ) {
        let (sin, cos) = turn.sin_cos();
        let spread = reach * narrow;
        let tether = Tether { spot, forward: [sin, cos], stride, hip: spot, reach, spread };
        let mut foot = Foot { lead, ..foot(own) };
        let got = foot.plant(false, 0.5, &tether, &ground);
        let far = |xz: [f32; 2]| (xz[0] - spot[0]).hypot(xz[1] - spot[1]);
        let most = reach.min((STANCE + SPARE) * stride);
        prop_assert!(far(foot.xz) <= most + NEAR, "{} over {most}", far(foot.xz));
        let aside = (foot.xz[0] - spot[0]) * cos - (foot.xz[1] - spot[1]) * sin;
        prop_assert!(aside.abs() <= spread + NEAR, "{aside} over {spread}");
        prop_assert!((got.ground - ground.at(foot.xz[0], foot.xz[1]).height).abs() < NEAR);
        let kept = foot.xz.map(f32::to_bits) == own.map(f32::to_bits);
        prop_assert_eq!(kept || far(own) > spread.min(stride), true);
        let again = foot.plant(false, 0.5, &tether, &ground);
        prop_assert!(length(sub(again.point, got.point)) < NEAR);
    }
}
