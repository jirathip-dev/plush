use plush_loom::{Activity, Expression, FootedWalker, SurfaceQuery};

use crate::{Figure, Result, figure};

#[test]
fn a_walker_tilts_its_feet_to_the_slope_and_wears_the_expression() -> Result {
    let Figure { gait, rig } = figure()?;
    let mut walker = FootedWalker::new(&rig, gait, [0.0; 2], 0.0);
    let ground = SurfaceQuery::new(|x, z| (0.2 * z + 0.05 * x, [0.05, 0.2]));
    let mut step = |activity| {
        walker.step(
            0.05,
            Some([0.0, 2.0]),
            activity,
            Expression::Focused,
            &ground,
        )
    };
    for _ in 0..30 {
        step(Activity::Walk);
    }
    let walking = step(Activity::Walk);
    assert!(walking.place.world.origin[1] > 0.05);
    assert!(walking.pose.ankle_l.abs() > 1.0);
    assert_eq!(walking.pose.eyes, "narrow");
    let asleep = step(Activity::Sleep);
    assert_eq!((asleep.pose.leg_l, asleep.pose.ankle_l), ([0.0; 2], 0.0));
    Ok(())
}
