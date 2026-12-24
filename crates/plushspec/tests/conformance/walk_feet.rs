use super::property_files::{config, fail};
use super::spec_root;
use plushspec::walk::{Feet, Level, Stance, Walk, Walker};
use plushspec::{Plush, PlushRigPose};
use proptest::prelude::*;
use serde_json::Value;
use std::error::Error;
use std::fs;

const DT: f32 = 1.0 / 60.0;
const HELD: f32 = 1e-4;

fn plush(stride: f32, pace: f32) -> Result<Plush, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/neutral-plush.plush.json"))?;
    let mut tree: Value = serde_json::from_str(&raw)?;
    let gait = tree.pointer_mut("/gait").and_then(Value::as_object_mut);
    let gait = gait.ok_or("the plush has no gait")?;
    gait.insert("stride_length".into(), stride.into());
    gait.insert("pace".into(), pace.into());
    Ok(Plush::read(&tree.to_string())?)
}

struct Straight {
    plush: Plush,
    walker: Walker,
    heading: f32,
    held: [Option<[f32; 2]>; 2],
    slid: f32,
    landings: usize,
    lowest_hip: f32,
}

impl Straight {
    fn new(plush: Plush, heading: f32) -> Self {
        Self {
            walker: Walker::new(&plush, [0.0; 2], heading),
            plush,
            heading,
            held: [None; 2],
            slid: 0.0,
            landings: 0,
            lowest_hip: f32::INFINITY,
        }
    }

    fn step(&mut self, dt: f32, ahead: Option<f32>) -> Stance {
        let (sin, cos) = self.heading.sin_cos();
        let pose = PlushRigPose::default();
        let walk = Walk {
            towards: ahead.map(|far| [far * sin, far * cos]),
            pose: &pose,
            feet: Feet::Placed,
        };
        let stance = self.walker.step(dt, &walk, &Level(0.0));
        let swing = stance.pose.tail - pose.tail;
        let still = stance.speed <= 0.0;
        let planted = [still || swing <= 0.0, still || swing >= 0.0];
        let shoes = self.plush.skeleton(&stance.pose, [0.0; 2]).shoe;
        for ((held, planted), shoe) in self.held.iter_mut().zip(planted).zip(shoes) {
            let [x, _, z] = stance.place.world.then(&shoe).origin;
            if !planted {
                *held = None;
            } else if let Some([hx, hz]) = *held {
                self.slid = self.slid.max((x - hx).hypot(z - hz));
            } else {
                *held = Some([x, z]);
                self.landings += 1;
            }
        }
        let rig = &self.plush.spec().rig;
        let bones = rig.hip_joint[1] + rig.knee[1] + rig.ankle[1];
        let hip = stance.place.world.origin[1] + stance.pose.y + rig.hip_joint[1] - bones;
        self.lowest_hip = self.lowest_hip.min(hip);
        stance
    }

    fn assert_held(&self, at: &str) {
        assert!(self.landings >= 4, "{at}: {} landings", self.landings);
        assert!(self.slid <= HELD, "{at}: a planted foot slid {}", self.slid);
    }
}

#[test]
fn bug_91_planted_feet_stay_put_from_spot_to_spot() -> Result<(), Box<dyn Error>> {
    for (stride, pace) in [(0.2, 0.62), (0.12, 0.62), (0.2, 1.5)] {
        for gap in [0.1, 0.3, 0.6, 1.0] {
            let mut walk = Straight::new(plush(stride, pace)?, 0.0);
            let mut spot = gap;
            for _ in 0..600 {
                if walk.step(DT, Some(spot)).arrived {
                    spot += gap;
                }
            }
            let at = format!("stride {stride}, pace {pace}, a spot every {gap}");
            walk.assert_held(&at);
            let hip = walk.lowest_hip;
            assert!(hip >= 0.15, "{at}: the hips came down to {hip}");
        }
    }
    Ok(())
}

#[test]
fn bug_91_planted_feet_stay_put_through_a_pause() -> Result<(), Box<dyn Error>> {
    for (stride, pace) in [(0.2, 0.62), (0.15, 1.0)] {
        for before in 20..100 {
            for pause in [1, 8, 30, 200] {
                let mut walk = Straight::new(plush(stride, pace)?, 0.0);
                for (steps, ahead) in [(before, Some(9.0)), (pause, None), (120, Some(9.0))] {
                    for _ in 0..steps {
                        walk.step(DT, ahead);
                    }
                }
                walk.assert_held(&format!(
                    "stride {stride}, pace {pace}, {before} steps, then {pause} standing"
                ));
            }
        }
    }
    Ok(())
}

#[test]
fn bug_91_planted_feet_stay_put_at_any_stride_and_pace_the_leg_reaches()
-> Result<(), Box<dyn Error>> {
    for (stride, pace) in [(0.25, 0.62), (0.2, 2.5), (0.1, 0.3), (0.15, 1.0)] {
        let mut walk = Straight::new(plush(stride, pace)?, 0.0);
        for _ in 0..400 {
            walk.step(DT, Some(90.0));
        }
        walk.assert_held(&format!("stride {stride}, pace {pace}"));
    }
    Ok(())
}

#[test]
fn a_figure_with_no_stride_keeps_its_standing_foot_under_it() -> Result<(), Box<dyn Error>> {
    let mut walk = Straight::new(plush(0.0, 0.62)?, 0.0);
    let [rest, _] = walk.step(0.0, None).pose.leg_r;
    for _ in 0..200 {
        let [now, _] = walk.step(DT, Some(1.5)).pose.leg_r;
        assert!((now - rest).abs() < 0.1, "{now} not {rest}");
    }
    Ok(())
}

proptest! {
    #![proptest_config(config(48))]

    #[test]
    fn planted_feet_stay_put_on_any_walk_that_faces_its_spot(
        stride in 0.08_f32..0.2,
        pace in 0.3_f32..1.0,
        heading in -3.0_f32..3.0,
        asks in prop::collection::vec((prop::option::of(0.0_f32..1.5), 1_usize..60), 2..8),
        ticks in prop::collection::vec(0.0_f32..0.04, 60),
    ) {
        let mut walk = Straight::new(plush(stride, pace).map_err(fail)?, heading);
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
        let slid = walk.slid;
        prop_assert!(slid <= 1e-3, "a planted foot slid {}", slid);
    }
}
