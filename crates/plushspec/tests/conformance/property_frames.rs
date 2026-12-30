use super::cycles::config;
use plushspec::rig::{euler, rx, ry, rz};
use plushspec::{Frame, PlushRigPose, blend};
use proptest::prelude::*;

prop_compose! {
    fn frame()(
        [x, y, z] in prop::array::uniform3(-180.0_f32..180.0),
        origin in prop::array::uniform3(-2.0_f32..2.0),
        s in 0.5_f32..4.0,
    ) -> Frame {
        Frame { rotation: euler(x, y, z), origin, s }
    }
}

fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-4)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_frame_undoes_itself_and_chains_as_one_after_the_other(
        a in frame(),
        b in frame(),
        p in prop::array::uniform3(-2.0_f32..2.0),
    ) {
        prop_assert!(close(a.local(a.apply(p)), p) && close(a.apply(a.local(p)), p));
        prop_assert!(close(a.then(&b).apply(p), a.apply(b.apply(p))));
        prop_assert!((a.then(&b).s - a.s * b.s).abs() <= 1e-6 * a.s * b.s);
        prop_assert_eq!((Frame::default().then(&a), a.then(&Frame::default())), (a, a));
    }

    #[test]
    fn angles_told_together_turn_as_one_axis_after_another(
        [x, y, z] in prop::array::uniform3(-180.0_f32..180.0),
        p in prop::array::uniform3(-1.0_f32..1.0),
    ) {
        let [a, b, c] = [rx(x.to_radians()), ry(y.to_radians()), rz(z.to_radians())].map(Frame::r);
        let own = Frame::r(euler(x, y, z)).apply(p);
        prop_assert!(own.iter().zip(a.then(&b).then(&c).apply(p)).all(|(a, b)| (a - b).abs() < 2e-6));
    }
    #[test]
    fn a_blend_moves_every_number_evenly_and_takes_the_rest_of_the_nearer_pose(
        numbers in prop::collection::vec(prop::array::uniform2(-180.0_f32..180.0), 24),
        t in prop_oneof![0.0_f32..=1.0, Just(0.5), Just(0.5_f32.next_down())],
    ) {
        let [mut a, mut b] = [("a", false), ("b", true)].map(|(name, on)| {
            let mut own = PlushRigPose { label: name.into(), eyes: name.into(), ..PlushRigPose::default() };
            (own.tongue.0, own.mouth.0, own.chalky.0, own.lie.0) = (on, on, on, on);
            own
        });
        for ((a, b), [from, to]) in a.numbers_mut().into_iter().zip(b.numbers_mut()).zip(numbers) {
            (*a, *b) = (from, to);
        }
        let mut mixed = blend(&a, &b, t);
        let mut nearer = if t < 0.5 { a.clone() } else { b.clone() };
        let ways = a.numbers_mut().into_iter().zip(b.numbers_mut());
        let ends = mixed.numbers_mut().into_iter().zip(nearer.numbers_mut());
        for ((from, to), (now, near)) in ways.zip(ends) {
            prop_assert!((*from + (*to - *from) * t - *now).abs() < 1e-4, "{now} of {from} to {to}");
            *now = *near;
        }
        prop_assert_eq!(mixed, nearer);
    }
}
