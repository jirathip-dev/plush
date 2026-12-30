use loom_render::Vec3;
use proptest::prelude::*;

use super::super::Tread;
use crate::count::mix;
use crate::count::tests::any::config;
use crate::count::tests::velvet;
use crate::toy::Stride;
use plushspec::PlushRigPose;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_foot_on_the_ground_stays_put_in_any_gait_and_no_run_jumps_at_its_edges(
        runs in 0.0_f32..=1.0,
        amount in 0.0_f32..=1.0,
        part in 0.001_f32..0.999,
    ) {
        let stride = Stride::of(&velvet());
        let base = PlushRigPose { view: 0.0, ..PlushRigPose::default() };
        let at = |phase, amount| stride.tread(&base, Tread { phase, runs }, amount);
        let left = |pose: &PlushRigPose| {
            Vec3::from(stride.shape.rig.skeleton(pose, 0.0, 0.0).shoe[0].origin) / stride.step
        };
        let tread = Tread { phase: 0.0, runs };
        let phase = mix(tread.lands(), 1.0, part);
        let middle = f32::midpoint(tread.lands(), 1.0);
        let slides = left(&at(phase, 1.0)) + Vec3::Z * 2.0 * tread.long() * (phase - middle);
        prop_assert!(slides.distance(left(&base)) < 0.01, "{slides} by {runs}");
        for edge in [tread.lands(), 1.0] {
            let [was, now] = [edge - 1e-4, edge + 1e-4].map(|phase| at(phase, amount));
            let jump = left(&was).distance(left(&now));
            prop_assert!(jump < 0.003 || runs < 0.26, "a foot by {jump} at {runs}");
            let jump = (was.y - now.y).abs() / stride.step;
            prop_assert!(jump < 0.002 || runs < 0.26, "a body by {jump} at {runs}");
        }
    }
}
