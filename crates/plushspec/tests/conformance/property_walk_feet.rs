use super::cycles::config;
use super::walk_feet::{Straight, figure};
use super::walk_grounds::{Stairs, grounds};
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn planted_feet_stay_put_on_any_walk_that_faces_its_spot(
        on in 0_usize..3,
        stride in 0.08_f32..0.2,
        pace in 0.3_f32..1.0,
        heading in -3.0_f32..3.0,
        asks in prop::collection::vec((prop::option::of(0.0_f32..1.5), 1_usize..60), 2..8),
        ticks in prop::collection::vec(0.0_f32..0.04, 60),
    ) {
        let mut walk = Straight::new(figure(stride, pace).map_err(|e| TestCaseError::fail(e.to_string()))?, heading);
        if let Some((_, ground)) = grounds().into_iter().nth(on) {
            walk.ground = ground;
        }
        let mut ticks = ticks.iter().cycle();
        for (further, steps) in asks {
            let (sin, cos) = heading.sin_cos();
            let [x, _, z] = walk.step(0.0, None).place.world.origin;
            let spot = further.map(|far| x * sin + z * cos + 0.1 + far);
            for dt in ticks.by_ref().take(steps) {
                if walk.step(*dt, spot).arrived {
                    break;
                }
            }
        }
        let (slid, off) = (walk.slid, walk.off);
        prop_assert!(slid <= 1e-3 && off <= 1e-4, "a planted foot slid {slid}, {off} off the ground");
    }

    #[test]
    fn no_planted_foot_slides_or_leaves_its_stair_while_the_other_knee_can_bend(
        heading in -3.0_f32..3.0,
        stride in 0.08_f32..0.24,
        dt in 0.005_f32..0.04,
    ) {
        climbs(heading, stride, dt)?;
    }
}

fn climbs(heading: f32, stride: f32, dt: f32) -> Result<(), TestCaseError> {
    let figure = figure(stride, 0.62).map_err(|e| TestCaseError::fail(e.to_string()))?;
    let mut walk = Straight::new(figure, heading);
    walk.ground = &Stairs;
    for _ in 0..200 {
        walk.step(dt, Some(90.0));
    }
    let (slid, off, loose, jump) = (walk.slid, walk.off, walk.loose, walk.jump);
    prop_assert!(slid <= 1e-3, "a planted foot slid {slid}");
    prop_assert!(loose <= 1e-3, "one lifts {loose} with a knee left to bend");
    prop_assert!(off <= 0.04, "a planted foot was {off} off");
    prop_assert!(jump < 0.18 + 1.5 * dt, "a foot jumped {jump}");
    Ok(())
}

#[test]
fn bug_183_a_planted_foot_stays_down_while_the_other_clears_a_step() -> Result<(), TestCaseError> {
    climbs(-1.4, 0.2, 1.0 / 60.0)
}
