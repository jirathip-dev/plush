use super::*;
use crate::rig::PlushRigPose;
use crate::tests::cycles::config;
use crate::tests::fail;
use crate::walk::{ARRIVE, Feet, Walk, distance};
use std::cell::Cell;

struct Counting<'a> {
    ground: &'a Slope,
    kerb: f32,
    asked: Cell<u32>,
}

impl Ground for Counting<'_> {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        self.asked.set(self.asked.get() + 1);
        let own = self.ground.at(x, z);
        let height = own.height + if z < 0.7 { 0.0 } else { self.kerb };
        GroundPoint { height, ..own }
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_walk_arrives_stops_there_and_asks_the_ground_at_most_four_times_a_step(
        ground in slope(),
        spot in prop::array::uniform2(-2.0_f32..2.0),
        heading in -3.0_f32..3.0,
        dt in 0.01_f32..0.05,
        [placed, level] in prop::array::uniform2(any::<bool>()),
        y in -0.25_f32..0.25,
        kerb in prop::sample::select(vec![0.0_f32, 0.05]),
    ) {
        let Figure { gait, rig } = neutral().map_err(fail)?;
        let pose = PlushRigPose { y, ..PlushRigPose::default() };
        let feet = if placed { Feet::Placed } else { Feet::AsPosed };
        let walk = Walk { towards: Some(spot), pose: &pose, feet };
        let rise = if level { [0.0; 2] } else { ground.rise };
        let ground = Slope { rise, ..ground };
        let ground = Counting { ground: &ground, kerb, asked: Cell::new(0) };
        let mut walker = Walker::new(&rig, gait, [0.0; 2], heading);
        let most = if y < -0.08 { 1e-3 - y } else { 0.0 };
        let mut seconds = 0.0;
        loop {
            let now = walker.step(dt, &walk, &ground);
            prop_assert!(ground.asked.take() <= 4);
            prop_assert!(!level || now.place.world.origin[1] <= ground.ground.height + kerb + most);
            if now.arrived {
                break;
            }
            seconds += dt;
            prop_assert!(seconds < 12.0, "still on the way at {:?}", walker.at);
        }
        let came = walker.at;
        prop_assert!(distance(came, spot) <= ARRIVE, "{came:?} is not {spot:?}");
        let mut last = walker.step(dt, &walk, &ground);
        for _ in 0..600 {
            prop_assert!(ground.asked.take() <= 4);
            last = walker.step(dt, &walk, &ground);
        }
        prop_assert!(last.arrived && last.speed <= 0.0 && distance(walker.at, came) <= 0.0);
        let [x, y, z] = last.place.world.origin;
        prop_assert!(distance([x, z], came) <= 0.0 && (placed || last.pose == pose));
        let floor = ground.at(x, z).height;
        prop_assert!(placed || (y - floor).abs() < 1e-6, "{y} over {floor}");
    }
}
