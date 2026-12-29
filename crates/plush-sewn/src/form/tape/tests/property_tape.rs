use std::sync::LazyLock;

use super::*;
use crate::count::tests::any::{config, vec3};
use proptest::prelude::*;

static WORN: LazyLock<(Field, Tape)> = LazyLock::new(|| {
    let pattern = body(Build::default());
    let field = field(&pattern);
    let tape = Tape::new(&pattern, &field);
    (field, tape)
});

proptest! {
    #![proptest_config(config())]

    #[test]
    fn cloth_is_thinned_by_a_share_and_alike_on_both_sides(
        p in vec3(1.6),
        sleeve in -0.5_f32..1.5,
    ) {
        let (field, tape) = &*WORN;
        let fit = Fit { field, tape };
        let measured = |p: Vec3| {
            [
                fit.pit(p),
                fit.cropped(p),
                fit.snug(p, sleeve),
                fit.along_arm(p),
                fit.over_sole(p),
                fit.armward(p),
                fit.neck(p, 0.1),
                fit.ears(p, 0.1),
            ]
        };
        let own = measured(p);
        let [pit, cropped, snug, ..] = own;
        prop_assert!((0.12 - 1e-6..=1.0).contains(&pit), "{pit}");
        prop_assert!((0.42 - 1e-6..=1.0).contains(&cropped), "{cropped}");
        prop_assert!((0.3 - 1e-6..=1.0).contains(&snug), "{snug}");
        for (own, twin) in own.into_iter().zip(measured(p.with_x(-p.x))) {
            prop_assert!(own.is_finite() && close(own, twin), "{own} {twin}");
        }
    }

    #[test]
    fn a_tape_of_any_build_has_a_finite_measure_for_every_part(
        arm in (0.1_f32..0.9, 0.03_f32..0.2, 0.03_f32..0.2),
    ) {
        let pattern = body(Build { arm: [arm.0, arm.1, arm.2], ..Build::default() });
        let field = field(&pattern);
        let tape = Tape::new(&pattern, &field);
        prop_assert!((0.5..=1.0).contains(&tape.slim), "{}", tape.slim);
        prop_assert!(tape.ankle < tape.hip && tape.hip < tape.waist);
        prop_assert!(close(tape.reach, arm.0) && tape.unit > 0.0);
        let own = [tape.head, tape.arm, tape.foot];
        prop_assert!(own.iter().all(Mat4::is_finite) && tape.eye.is_finite());
    }
}
