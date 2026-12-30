use super::*;
use crate::tests::cycles::config;
use crate::tests::{fail, vec3};
use proptest::prelude::*;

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

fn mark() -> impl Strategy<Value = SoftMark> {
    let one = (vec3(2.0), 0.0_f32..1.0, 0.0_f32..=1.0, 0.0_f32..=1.0);
    one.prop_map(|(at, radius, pressed, wet)| SoftMark {
        at,
        radius,
        pressed,
        wet,
    })
}

fn frame() -> impl Strategy<Value = SoftFrame> {
    let late =
        (turn(), turn(), turn()).prop_map(|(ear_l, ear_r, tail)| SoftLate { ear_l, ear_r, tail });
    (moved(), late, prop::collection::vec(mark(), 0..6))
        .prop_map(|(moved, late, marks)| SoftFrame { moved, late, marks })
}

fn out(low: f32, high: f32) -> impl Strategy<Value = f32> {
    prop::sample::select(vec![
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        low.next_down(),
        high.next_up(),
    ])
}

fn put(all: &mut [f32], axis: usize, own: f32) {
    all.iter_mut().skip(axis).take(1).for_each(|x| *x = own);
}

fn wrong() -> impl Strategy<Value = (SoftFrame, &'static str)> {
    let long = prop_oneof![Just(0.0), 0.0_f32..0.999, 1.001_f32..9.0, Just(f32::NAN)];
    let outs = (
        out(f32::MIN, f32::MAX),
        out(0.0, f32::MAX),
        out(0.0, 1.0),
        long,
    );
    let part = (0_usize..7, 0_usize..3);
    (frame(), mark(), part, outs).prop_map(|(mut own, mut mark, (part, axis), outs)| {
        let (far, radius, share, long) = outs;
        let mut place = SoftPlace {
            on: [99; 3],
            by: [0.0; 3],
        };
        let SoftLate { ear_l, ear_r, tail } = &mut own.late;
        match part {
            0 => put(&mut place.by, axis, far),
            1 => own.moved.insert(0, place),
            2 => {
                for turn in [ear_l, ear_r, tail].into_iter().skip(axis).take(1) {
                    *turn = turn.map(|x| x * long);
                }
            }
            3 => mark.radius = radius,
            4 => mark.pressed = share,
            5 => mark.wet = share,
            _ => put(&mut mark.at, axis, far),
        }
        own.moved.push(place);
        own.marks.push(mark);
        let whys = ["moved: not", "moved: one place twice", "late"];
        (own, whys.get(part).copied().unwrap_or("marks"))
    })
}

const ENDS: [(usize, i128, i64); 7] = [
    (0, 1, -45),
    (1, 1, -45),
    (1, 34_028_235, 31),
    (2, 34_028_235, 31),
    (3, 34_028_235, 31),
    (4, 34_028_235, 31),
    (5, 1, 0),
];

fn told(all: [&str; 6]) -> String {
    let [seconds, grain, by, at, radius, pressed] = all;
    format!(
        r#"{{"schema_version": 1, "id": "own", "seconds": {seconds}, "grain": {grain}, "frames": [{{
            "moved": [{{"on": [0, 0, 0], "by": [0, {by}, 0]}}],
            "marks": [{{"at": [0, 0, {at}], "radius": {radius}, "pressed": {pressed}}}]}}]}}"#
    )
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_motion_reads_back_as_the_same_bits(
        frames in prop::collection::vec(frame(), 0..5),
        seconds in 0.001_f32..1.0,
        grain in 0.001_f32..1.0,
    ) {
        let own = SoftMotion { schema_version: 1, id: "any".into(), seconds, grain, frames };
        let json = own.to_json().map_err(fail)?;
        let read = SoftMotion::from_json_str(&json).map_err(fail)?;
        prop_assert_eq!(read.to_json().map_err(fail)?, &json[..]);
        prop_assert_eq!(serde_json::to_string(&own).map_err(fail)?, &json[..]);
        prop_assert_eq!(&serde_json::from_str::<SoftMotion>(&json).map_err(fail)?, &own);
        prop_assert_eq!(read, own);
    }

    #[test]
    fn a_place_never_moves_further_than_the_grid_around_it(moved in moved(), p in vec3(1.0)) {
        let field = SoftField::new(0.25, &moved);
        let far = |by: [f32; 3]| by.iter().map(|x| x * x).sum::<f32>().sqrt();
        let most = moved.iter().map(|own| far(own.by)).fold(0.0, f32::max);
        for own in &moved {
            prop_assert_eq!(Vec::from(field.at(SoftPlace::rest(own.on, 0.25))), Vec::from(own.by));
        }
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
        up in 0_u32..=31,
        grain in 1_i64 << 23..1_i64 << 24,
    ) {
        prop_assert_eq!(shares_exactly(long, up, grain), Ok(()));
    }

    #[test]
    fn finite_numbers_never_mix_into_one_that_is_not(
        on in prop::array::uniform3(any::<i32>()),
        by in prop::array::uniform3(prop::num::f32::NORMAL),
        grain in prop::num::f32::POSITIVE | prop::num::f32::SUBNORMAL,
        p in prop::array::uniform3(prop::num::f32::NORMAL | prop::num::f32::SUBNORMAL | prop::num::f32::ZERO),
        far in prop::array::uniform3(any::<bool>()),
    ) {
        let grain = grain.abs();
        let field = SoftField::new(grain, &[SoftPlace { on, by }]);
        let [low, high] = SoftPlace::beside(p[0], grain);
        if low.is_some_and(|(_, share)| share < 1.0) {
            let other = |side: Option<(i32, f64)>| side.map(|(on, share)| (-on, share));
            prop_assert_eq!(SoftPlace::beside(-p[0], grain), [other(high), other(low)]);
        }
        let near = SoftField::new(grain, &[SoftPlace { on: [0; 3], by }]);
        prop_assert_eq!(near.at(p).map(f32::to_bits), near.at(p.map(|x| -x)).map(f32::to_bits));
        for at in [p, SoftPlace::rest(on, grain)] {
            let went = field.at(at);
            let within = |(went, by): (&f32, &f32)| went.abs() <= by.abs();
            prop_assert!(went.iter().zip(&by).all(within), "{went:?} at {at:?}");
        }
        let (mut inside, mut on, mut share) = (p, [0; 3], 1.0);
        for ((x, on), far) in inside.iter_mut().zip(&mut on).zip(far) {
            *x %= grain;
            let way = f64::from(x.abs()) / f64::from(grain);
            *on = if far && *x < 0.0 { -1 } else { i32::from(far) };
            share *= if far { way } else { 1.0 - way };
        }
        let went = SoftField::new(grain, &[SoftPlace { on, by }]).at(inside);
        for (went, by) in went.into_iter().zip(by) {
            let want = f64::from(by) * share;
            prop_assert!((f64::from(went) - want).abs() <= 1e-6 * want.abs() + 2e-45, "{went} not {want}");
        }
    }

    #[test]
    fn a_motion_with_one_wrong_part_is_never_written(
        frames in prop::collection::vec(frame(), 0..3),
        (frame, why) in wrong(),
        [seconds, grain] in prop::array::uniform2(prop_oneof![Just(1.0), out(1e-45, f32::MAX)]),
    ) {
        let by_serde = [
            frame.moved.last().map(serde_json::to_string),
            Some(serde_json::to_string(&frame.late)),
            frame.marks.last().map(serde_json::to_string),
            Some(serde_json::to_string(&frame)),
        ];
        let refused = by_serde.map(|own| own.is_some_and(|own| own.is_err()));
        let alone = [why == "moved: not", why == "late", why == "marks", true];
        prop_assert_eq!(refused, alone, "{}", why);
        let at = frames.len();
        let timed = SoftMotion::new("own", seconds, grain);
        let sized = [seconds, grain].iter().all(|own| (own - 1.0).abs() <= 0.0);
        prop_assert_eq!(timed.is_ok(), sized);
        let mut own = SoftMotion::new("own", 1.0, 1.0).map_err(fail)?;
        own.frames = frames;
        own.frames.push(frame);
        let why = format!("frame {at}, {why}");
        let refused = |own: &SoftMotion, why: &str| {
            own.to_json().is_err_and(|e| e.to_string().starts_with(&format!("a soft motion is not sound: {why}")))
        };
        prop_assert!(refused(&own, &why), "{why}: {:?}", own.to_json());
        prop_assert!(serde_json::to_string(&own).is_err());
        (own.seconds, own.grain) = (seconds, grain);
        let first = if sized { &why } else { "seconds and grain" };
        prop_assert!(refused(&own, first), "{:?}", own.to_json());
        own.frames.pop();
        prop_assert_eq!((own.to_json().is_ok(), serde_json::to_string(&own).is_ok()), (sized, sized));
    }

    #[test]
    fn a_number_is_judged_by_all_its_digits_as_they_are_written(
        (slot, end, power) in prop::sample::select(ENDS.to_vec()),
        long in 0_u32..28,
        near in -3_i128..=3,
        eighths in prop_oneof![3 => Just(0_i128), 1 => -8_i128..=8],
        point in 1_usize..40,
        far in prop_oneof![4 => Just(0_i64), 1 => prop::sample::select(vec![-9_999_999_999, -400, 400, 9_999_999_999])],
        minus in any::<bool>(),
    ) {
        let least = power < 0;
        let end = end * 10_i128.pow(long);
        let own = (end + end / 8 * eighths + near).max(0);
        let digits = format!("{own:040}");
        let (whole, part) = digits.split_at(point);
        let whole = whole.trim_start_matches('0');
        let whole = if whole.is_empty() { "0" } else { whole };
        let power = far + power - i64::from(long) + i64::try_from(part.len()).map_err(fail)?;
        let sign = if minus { "-" } else { "" };
        let number = format!("{sign}{whole}.{part}e{power}");
        let mut all = ["1"; 6];
        all.iter_mut().skip(slot).take(1).for_each(|told| *told = &number);
        let nearby = if least { own >= end } else { own <= end };
        let within = if far == 0 || own == 0 { nearby } else { far < 0 && slot > 1 };
        let kept = within && match slot {
            0 | 1 => own > 0 && !minus,
            2 | 3 => true,
            _ => own == 0 || !minus,
        };
        let read = SoftMotion::from_json_str(&told(all));
        prop_assert_eq!(read.is_ok(), kept, "{} at {}: {:?}", number, slot, read);
        let named = matches!(read, Err(PlushSpecError::MotionNotSound { .. }));
        prop_assert_eq!(named, !kept);
    }
}
