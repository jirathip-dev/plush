use proptest::prelude::*;
use proptest::sample::select;

use crate::articulated::PartSlot;
use crate::gesture::tests::any::{config, lowest, pose, species};
use crate::reaction_keys::{DEFEAT, DODGE, DOWN, GET_UP, KNOCKDOWN, Key, Pace, Place, STAGGER};
use crate::{Look, Posture};

fn keys() -> Vec<Key> {
    [&DODGE[..], &STAGGER, &KNOCKDOWN, &GET_UP, &DEFEAT, &[DOWN]].concat()
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_pace_goes_from_start_to_end_and_never_back(
        pace in select(vec![Pace::Even, Pace::Falls, Pace::Rises]),
        [a, b] in prop::array::uniform2(0.0_f32..=1.0),
    ) {
        prop_assert_eq!([pace.shares(0.0), pace.shares(1.0)], [[0.0; 2], [1.0; 2]]);
        let [early, late] = [a.min(b), a.max(b)].map(|t| pace.shares(t));
        for (early, late) in early.into_iter().zip(late) {
            prop_assert!((0.0..=1.0).contains(&early) && early <= late + 1e-6, "{early} to {late}");
        }
    }

    #[test]
    fn a_key_leaves_a_standing_foot_put_and_sets_one_ahead_on_the_ground(
        own in species(),
        mut base in pose(),
        key in select(keys()),
    ) {
        let shape = own.shape();
        base.lie.0 = false;
        let stand = Posture::standing(&shape, &base);
        let to = key.posture(&shape, &stand);
        for ((place, now), was) in key.feet.iter().zip(to.ankles).zip(stand.ankles) {
            let back = was.at.z - now.at.z;
            match place {
                Place::Back(by) => {
                    prop_assert!((back - by * shape.leg_length()).abs() < 1e-5, "{back} back");
                    prop_assert!(now.at.x.to_bits() == was.at.x.to_bits() && now.at.y <= was.at.y);
                    prop_assert!(*by > 0.0 || now.at == was.at);
                }
                Place::Ahead(..) => prop_assert!(now.at.z > shape.rig.hip_joint[2]),
            }
        }
        if key.feet.iter().all(|place| matches!(place, Place::Ahead(..))) {
            let sits = shape.articulate(&to.grounded(&shape), &Look::default());
            let soles = lowest(&sits, |slot| slot == PartSlot::Foot);
            prop_assert!(soles.abs() < 0.01, "{own:?} has its soles at {soles}");
        }
    }
}
