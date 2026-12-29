use super::property_files::{config, fail};
use super::soft_shares::shares_exactly;
use plushspec::{SoftField, SoftFrame, SoftLate, SoftMark, SoftMotion, SoftPlace};
use proptest::prelude::*;

fn vec3(span: f32) -> impl Strategy<Value = [f32; 3]> {
    prop::array::uniform3(-span..span)
}

fn turn() -> impl Strategy<Value = [f32; 4]> {
    (vec3(1.0), -3.0_f32..3.0).prop_filter_map("an axis", |(axis, angle)| {
        let long = axis.iter().map(|x| x * x).sum::<f32>().sqrt();
        let (sin, cos) = (angle / 2.0).sin_cos();
        let [x, y, z] = axis.map(|x| x / long * sin);
        (long > 0.01).then_some([x, y, z, cos])
    })
}

fn moved() -> impl Strategy<Value = Vec<SoftPlace>> {
    let on = prop::array::uniform3(-4_i32..4);
    prop::collection::btree_map(on, vec3(0.2), 0..12).prop_map(|all| {
        let place = |(on, by)| SoftPlace { on, by };
        all.into_iter().map(place).collect()
    })
}

fn marks() -> impl Strategy<Value = Vec<SoftMark>> {
    let one = (vec3(2.0), 0.0_f32..1.0, 0.0_f32..=1.0, 0.0_f32..=1.0);
    let told = one.prop_map(|(at, radius, pressed, wet)| SoftMark {
        at,
        radius,
        pressed,
        wet,
    });
    prop::collection::vec(told, 0..6)
}

fn frame() -> impl Strategy<Value = SoftFrame> {
    let late =
        (turn(), turn(), turn()).prop_map(|(ear_l, ear_r, tail)| SoftLate { ear_l, ear_r, tail });
    (moved(), late, marks()).prop_map(|(moved, late, marks)| SoftFrame { moved, late, marks })
}

proptest! {
    #![proptest_config(config(64))]

    #[test]
    fn a_motion_reads_back_as_the_same_bits(
        frames in prop::collection::vec(frame(), 0..5),
        seconds in 0.001_f32..1.0,
        grain in 0.001_f32..1.0,
    ) {
        let own = SoftMotion { schema_version: 1, id: "any".into(), seconds, grain, frames };
        let json = own.to_json().map_err(fail)?;
        let read = SoftMotion::from_json_str(&json).map_err(fail)?;
        prop_assert_eq!(read.to_json().map_err(fail)?, json);
        prop_assert_eq!(read, own);
    }

    #[test]
    fn a_place_never_moves_further_than_the_grid_around_it(moved in moved(), p in vec3(1.0)) {
        let field = SoftField::new(0.25, &moved);
        let far = |by: [f32; 3]| by.iter().map(|x| x * x).sum::<f32>().sqrt();
        let most = moved.iter().map(|own| far(own.by)).fold(0.0, f32::max);
        let by = field.at(p);
        prop_assert!(far(by) <= most + 1e-6);
        prop_assert!(field.reaches(p) || far(by) <= 0.0);
        let step = field.at([p[0] + 1e-4, p[1], p[2]]);
        let apart = by.iter().zip(step).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        prop_assert!(apart <= 2.0 * most * 1e-4 / 0.25 + 1e-5, "a tear of {apart}");
    }

    #[test]
    fn a_place_is_shared_exactly_however_far_out(
        long in -(1_i64 << 24)..1_i64 << 24,
        up in 0_u32..31,
        grain in 1_i64 << 23..1_i64 << 24,
    ) {
        prop_assert_eq!(shares_exactly(long, up, grain), Ok(()));
    }

    #[test]
    fn finite_numbers_never_mix_into_one_that_is_not(
        on in prop::array::uniform3(any::<i32>()),
        by in prop::array::uniform3(prop::num::f32::NORMAL),
        grain in prop::num::f32::POSITIVE | prop::num::f32::SUBNORMAL,
        p in prop::array::uniform3(prop::num::f32::NORMAL | prop::num::f32::ZERO),
    ) {
        let grain = grain.abs();
        let field = SoftField::new(grain, &[SoftPlace { on, by }]);
        for at in [p, SoftPlace::rest(on, grain)] {
            let went = field.at(at);
            let within = |(went, by): (&f32, &f32)| went.abs() <= by.abs();
            prop_assert!(went.iter().zip(&by).all(within), "{went:?} at {at:?}");
        }
    }
}
