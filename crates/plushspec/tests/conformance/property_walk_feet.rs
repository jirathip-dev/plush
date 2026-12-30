use super::cycles::config;
use super::walk_feet::{Straight, figure};
use super::walk_grounds::grounds;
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
}
