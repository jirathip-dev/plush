use super::walk_grounds::grounds;
use super::{Checked, Figure};
use plushspec::PlushRigPose;
use plushspec::walk::{Feet, Ground, Level, Stance, Walk, Walker};

const DT: f32 = 1.0 / 60.0;
const HELD: f32 = 1e-4;
const HAIR: f32 = 1e-5;
const FOLDED: f32 = 161.5;

pub(super) fn figure(stride_length: f32, pace: f32) -> Checked<Figure> {
    let mut figure = Figure::neutral()?;
    (figure.gait.stride_length, figure.gait.pace) = (stride_length, pace);
    Ok(figure)
}

pub(super) struct Straight {
    figure: Figure,
    walker: Walker,
    heading: f32,
    pub(super) ground: &'static dyn Ground,
    held: [Option<[f32; 2]>; 2],
    pub(super) slid: f32,
    pub(super) off: f32,
    pub(super) loose: f32,
    pub(super) jump: f32,
    last: [f32; 2],
    landings: usize,
    lowest_hip: f32,
}

impl Straight {
    pub(super) fn new(figure: Figure, heading: f32) -> Self {
        Self {
            walker: figure.walker([0.0; 2], heading),
            figure,
            heading,
            ground: &Level(0.0),
            held: [None; 2],
            slid: 0.0,
            off: 0.0,
            loose: 0.0,
            jump: 0.0,
            last: [f32::NAN; 2],
            landings: 0,
            lowest_hip: f32::INFINITY,
        }
    }

    pub(super) fn step(&mut self, dt: f32, ahead: Option<f32>) -> Stance {
        let (sin, cos) = self.heading.sin_cos();
        let pose = PlushRigPose::default();
        let walk = Walk {
            towards: ahead.map(|far| [far * sin, far * cos]),
            pose: &pose,
            feet: Feet::Placed,
        };
        let stance = self.walker.step(dt, &walk, self.ground);
        let swing = stance.pose.tail - pose.tail;
        let still = stance.speed <= 0.0;
        let planted = [still || swing <= 0.0, still || swing >= 0.0];
        let shoes = self.figure.rig.skeleton(&stance.pose, 0.0, 0.0).shoe;
        let others = [stance.pose.knee_r, stance.pose.knee_l];
        let feet = self.held.iter_mut().zip(&mut self.last).zip(planted);
        for ((((held, last), planted), other), shoe) in feet.zip(others).zip(shoes) {
            let [x, y, z] = stance.place.world.then(&shoe).origin;
            self.jump = self.jump.max((y - std::mem::replace(last, y)).abs());
            if planted {
                let sole = y - self.figure.ankle();
                let off = [-HAIR, 0.0, HAIR]
                    .map(|hair| (sole - self.ground.at(x, z + hair).height).abs())
                    .into_iter()
                    .fold(f32::INFINITY, f32::min);
                self.off = self.off.max(off);
                if other < FOLDED {
                    self.loose = self.loose.max(off);
                }
            }
            if !planted {
                *held = None;
            } else if let Some([hx, hz]) = *held {
                self.slid = self.slid.max((x - hx).hypot(z - hz));
            } else {
                *held = Some([x, z]);
                self.landings += 1;
            }
        }
        let hip = self.figure.rig.hip_joint[1] - self.figure.ankle();
        let hip = stance.place.world.origin[1] + stance.pose.y + hip;
        self.lowest_hip = self.lowest_hip.min(hip);
        stance
    }

    fn assert_held(&self, at: &str) {
        assert!(self.landings >= 4, "{at}: {} landings", self.landings);
        assert!(self.slid <= HELD, "{at}: a planted foot slid {}", self.slid);
        assert!(
            self.off <= HELD,
            "{at}: a planted foot was {} off",
            self.off
        );
    }
}

#[test]
fn bug_91_planted_feet_stay_put_from_spot_to_spot() -> Checked {
    for (stride, pace) in [(0.2, 0.62), (0.12, 0.62), (0.2, 1.5)] {
        for gap in [0.1, 0.3, 0.6, 1.0] {
            let mut walk = Straight::new(figure(stride, pace)?, 0.0);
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
fn bug_91_planted_feet_stay_put_through_a_pause() -> Checked {
    for (stride, pace) in [(0.2, 0.62), (0.15, 1.0)] {
        for before in 20..100 {
            for pause in [1, 8, 30, 200] {
                let mut walk = Straight::new(figure(stride, pace)?, 0.0);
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
fn bug_91_planted_feet_stay_put_at_any_stride_and_pace_the_leg_reaches() -> Checked {
    for (stride, pace) in [(0.25, 0.62), (0.2, 2.5), (0.1, 0.3), (0.15, 1.0)] {
        for (name, ground) in grounds() {
            let mut walk = Straight::new(figure(stride, pace)?, 0.0);
            walk.ground = ground;
            for _ in 0..400 {
                walk.step(DT, Some(90.0));
            }
            walk.assert_held(&format!("stride {stride}, pace {pace}, {name}"));
        }
    }
    Ok(())
}

#[test]
fn a_figure_with_no_stride_keeps_its_standing_foot_under_it() -> Checked {
    let mut walk = Straight::new(figure(0.0, 0.62)?, 0.0);
    let [rest, _] = walk.step(0.0, None).pose.leg_r;
    for _ in 0..200 {
        let [now, _] = walk.step(DT, Some(1.5)).pose.leg_r;
        assert!((now - rest).abs() < 0.1, "{now} not {rest}");
    }
    Ok(())
}
