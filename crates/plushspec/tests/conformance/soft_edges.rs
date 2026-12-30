use super::along;
use plushspec::{SoftField, SoftPlace};

const BY: [f32; 3] = [0.5, -0.25, 1.0];

fn alone(on: [i32; 3], grain: f32) -> SoftField {
    SoftField::new(grain, &[SoftPlace { on, by: BY }])
}

#[test]
fn a_place_too_far_out_for_the_grid_never_moves() {
    for end in [i32::MAX, i32::MIN] {
        for grain in [1e-10, 1e-20, 1e-40, f32::from_bits(1)] {
            let field = alone([end, 0, 0], grain);
            for x in [1.0, -1.0, 1e20, f32::MAX, f32::MIN] {
                let at = field.at([x, 0.0, 0.0]);
                assert_eq!(at, [0.0; 3], "{x} by {grain}");
                assert!(!field.reaches([x, 0.0, 0.0]), "{x} by {grain}");
            }
        }
    }
    let field = alone([0; 3], 0.5);
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(field.at([x, 0.0, 0.0]), [0.0; 3]);
    }
}

#[test]
fn the_grid_ends_with_the_last_step_that_a_file_can_name() {
    let end = 1_073_741_824.0_f32;
    for axis in 0..3 {
        let (put, on) = (|to: f32| along(axis, to), |to: i32| along(axis, to));
        let low = alone(on(i32::MIN), 0.5);
        assert_eq!(low.at(put(-end)), BY);
        assert_eq!(low.at(put((-end).next_down())), [0.0; 3]);
        assert_eq!(low.at(put(end)), [0.0; 3]);
        let last = 2_147_483_520;
        let high = alone(on(last), 0.5);
        assert_eq!(high.at(put(end.next_down())), BY);
        assert_eq!(high.at(put(end)), [0.0; 3]);
        let most = alone(on(i32::MAX), 0.5);
        assert_eq!(most.at(put(end)), [0.0; 3]);
        assert_eq!(most.at(put(end.next_down())), [0.0; 3]);
    }
}

#[test]
fn the_steps_beside_a_place_share_it() {
    assert_eq!(
        SoftPlace::beside(0.625, 0.5),
        [Some((1, 0.75)), Some((2, 0.25))]
    );
    assert_eq!(
        SoftPlace::beside(-0.625, 0.5),
        [Some((-2, 0.25)), Some((-1, 0.75))]
    );
    assert_eq!(SoftPlace::beside(f32::MAX, f32::from_bits(1)), [None; 2]);
    assert_eq!(SoftPlace::beside(0.0, 0.0), [None; 2]);
    let far = [40_000, -40_000, i32::MIN];
    assert_eq!(SoftPlace::rest(far, 0.5), [2e4, -2e4, -1_073_741_824.0]);
}

#[test]
fn the_furthest_that_a_file_can_tell_stays_a_number() {
    let by = [f32::MAX, f32::MIN, f32::MAX];
    let both = [0, 1];
    let all = both.map(|i| both.map(|j| both.map(|k| SoftPlace { on: [i, j, k], by })));
    let field = SoftField::new(0.3, all.as_flattened().as_flattened());
    for x in [0.01, 0.07, 0.1, 0.17, 0.29] {
        assert_eq!(field.at([x, 0.3 - x, x * 0.7]), by, "{x}");
    }
}

#[test]
fn a_far_step_moves_a_place_by_a_share_too_small_for_the_quotient() {
    let (grain, x, far) = (9.313_227e-10_f32, 1.007_812_6_f32, 8_388_609.0_f32);
    assert_eq!((grain.to_bits(), x.to_bits()), (0x3080_0001, 0x3f81_0001));
    for (side, step) in [(1.0, 1_082_130_432), (-1.0, -1_082_130_432)] {
        for axis in 0..3 {
            let (on, at) = (along(axis, step), along(axis, x * side));
            let by = [far, -far, 0.0];
            let field = SoftField::new(grain, &[SoftPlace { on, by }]);
            assert!(field.reaches(at));
            assert_eq!(field.at(at), [1.0, -1.0, 0.0], "{at:?}");
        }
    }
}
