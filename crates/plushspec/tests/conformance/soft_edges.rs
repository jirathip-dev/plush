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
        let put = |to: f32| {
            let mut at = [0.0; 3];
            at.iter_mut().skip(axis).take(1).for_each(|x| *x = to);
            at
        };
        let on = |to: i32| {
            let mut on = [0; 3];
            on.iter_mut().skip(axis).take(1).for_each(|x| *x = to);
            on
        };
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
fn a_place_and_its_mirror_image_move_alike_at_every_scale() {
    for grain in [1e-45, 1e-30, 1e-9, 0.035, 1.0, 1e9, 1e20, f32::MAX] {
        for x in [1e-45, 1e-30, 1e-9, 0.01, 0.3, 1.0, 1e9, 1e20, f32::MAX] {
            let [low, high] = SoftPlace::beside(x, grain);
            let other = |side: Option<(i32, f64)>| side.map(|(on, share)| (-on, share));
            let mirrored = SoftPlace::beside(-x, grain);
            if low.is_some() && low.is_none_or(|(_, share)| share < 1.0) {
                assert_eq!(mirrored, [other(high), other(low)], "{x} by {grain}");
            }
            let far = SoftField::new(grain, &[SoftPlace { on: [0; 3], by: BY }]);
            for axis in 0..3 {
                let [to, back] = [x, -x].map(|x| {
                    let mut at = [0.0; 3];
                    at.iter_mut().skip(axis).take(1).for_each(|own| *own = x);
                    far.at(at)
                });
                assert_eq!(to, back, "{x} by {grain}");
            }
        }
    }
}

#[test]
fn a_far_step_moves_a_near_place_by_its_small_share_on_both_sides() {
    for (grain, by) in [(1e20, 1e20), (1e30, 1e30), (1e38, 1e38), (1e20, 1e25)] {
        for step in [1, -1] {
            for axis in 0..3 {
                let mut on = [0; 3];
                on.iter_mut().skip(axis).take(1).for_each(|i| *i = step);
                let one = SoftPlace { on, by: [by; 3] };
                let field = SoftField::new(grain, &[one]);
                for x in [1.0, 0.25, 1e-10] {
                    let at = SoftPlace::rest(on, x);
                    let want = x * (by / grain);
                    let own = field.at(at);
                    let near = own.iter().all(|own| (own / want - 1.0).abs() < 1e-6);
                    assert!(near, "{at:?} by {grain}: {own:?} and not {want}");
                }
            }
        }
    }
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
