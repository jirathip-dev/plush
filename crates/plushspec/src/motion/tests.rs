use super::*;

mod property_motion;

const LONGS: [i64; 7] = [
    8_388_609, 8_388_611, 9_000_001, 10_066_329, 12_582_911, 16_777_213, 16_777_215,
];

fn float(whole: i64, power: i32) -> f32 {
    let power = 2.0_f64.powi(power);
    let own = i32::try_from(whole).map(|whole| f64::from(whole) * power);
    format!("{:e}", own.unwrap_or(f64::NAN))
        .parse()
        .unwrap_or(f32::NAN)
}

fn shares_exactly(long: i64, up: u32, grain: i64) -> Result<(), String> {
    let x = long << up;
    let (low, over) = (x.div_euclid(grain), x.rem_euclid(grain));
    let part = |over: i64| i32::try_from(over).map_or(f64::NAN, f64::from);
    let part = |over: i64| part(over) / part(grain);
    let want = [(low, part(grain - over)), (low + 1, part(over))];
    let want = want.map(|(on, share)| Some((i32::try_from(on).ok()?, share)));
    let power = i32::try_from(up).unwrap_or(0) - 60;
    let got = SoftPlace::beside(float(long, power), float(grain, -60));
    let told = format!("{long} · 2^{up} by {grain}: {got:?} and not {want:?}");
    (got == want).then_some(()).ok_or(told)
}

#[test]
fn a_place_just_short_of_a_far_step_lies_before_it() -> Result<(), String> {
    for grain in LONGS {
        let mut step = 1_i64;
        for _ in 0..5 {
            step = (step * (2 - ((grain * step) & 0x7fff_ffff))).rem_euclid(1 << 31);
        }
        assert_eq!((grain * step) & 0x7fff_ffff, 1);
        let long = (grain * step) >> 31;
        assert_eq!((long << 31) + 1, grain * step);
        shares_exactly(long, 31, grain)?;
        shares_exactly(-long, 31, grain)?;
    }
    Ok(())
}
