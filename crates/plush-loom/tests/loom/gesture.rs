use std::sync::LazyLock;

use loom_render::{Mat4, Vec3};
use plush_loom::{
    Activity, ArticulatedFrame, Expression, Gesture, Idle, PartSlot, activity_pose, articulate,
    standard_rig,
};
use plushspec::PlushRigPose;

pub const ALL: [Gesture; 5] = [
    Gesture::Strike,
    Gesture::Brace,
    Gesture::Aim,
    Gesture::Cast,
    Gesture::Recoil,
];

fn focused(pose: &PlushRigPose) -> ArticulatedFrame {
    let idle = Idle::sample(0.0, 0.0);
    articulate(&standard_rig(), pose, Expression::Focused, idle, 0.0)
}

#[test]
fn each_accent_is_distinct_and_the_strike_lifts_before_it_extends() {
    let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    for gesture in ALL {
        let key = gesture.sample(&base, gesture.peak());
        assert_ne!(key, base);
        for other in ALL {
            if gesture != other {
                assert_ne!(key, other.sample(&base, other.peak()));
            }
        }
    }
    let hand = |t| {
        let frame = focused(&Gesture::Strike.sample(&base, t));
        frame.tool_socket.w_axis
    };
    let peak = Gesture::Strike.peak();
    assert!(hand(peak * 0.6).y > hand(peak).y);
    assert!(hand(peak).z > hand(0.0).z);
}

#[derive(Debug, Clone, Copy)]
pub struct Clearance([f32; 3]);

impl Clearance {
    pub fn of(frame: &ArticulatedFrame) -> Self {
        let paws = || frame.parts.iter().filter(|part| part.slot == PartSlot::Paw);
        let reach = || {
            paws()
                .flat_map(|paw| paw_surface(paw.local, paw.size))
                .chain([frame.tool_socket.w_axis.truncate()])
        };
        Self(
            [PartSlot::Head, PartSlot::Torso, PartSlot::Belly]
                .map(|slot| deepest(frame, slot, reach())),
        )
    }

    pub fn floor(self) -> Self {
        Self(self.0.map(|depth| depth.min(1.0) - 1e-4))
    }

    pub fn clears(self, floor: Self) -> bool {
        self.0.iter().zip(floor.0).all(|(depth, min)| *depth >= min)
    }
}

fn deepest(frame: &ArticulatedFrame, slot: PartSlot, points: impl Iterator<Item = Vec3>) -> f32 {
    let Some(part) = frame.parts.iter().find(|part| part.slot == slot) else {
        return f32::NAN;
    };
    let to_part = part.local.inverse();
    points
        .map(|at| (to_part.transform_point3(at) * 2.0 / part.size).length_squared())
        .fold(f32::INFINITY, f32::min)
}

fn paw_surface(local: Mat4, size: Vec3) -> impl Iterator<Item = Vec3> {
    static DIRECTIONS: LazyLock<Vec<Vec3>> = LazyLock::new(|| sphere().collect());
    DIRECTIONS
        .iter()
        .map(move |dir| local.transform_point3(*dir * size * 0.5))
}

fn sphere() -> impl Iterator<Item = Vec3> {
    let rings = 12_u8;
    (0..=rings).flat_map(move |ring| {
        let polar = std::f32::consts::PI * f32::from(ring) / f32::from(rings);
        (0..2 * rings).map(move |slice| {
            let around = std::f32::consts::PI * f32::from(slice) / f32::from(rings);
            Vec3::new(
                polar.sin() * around.cos(),
                polar.cos(),
                polar.sin() * around.sin(),
            )
        })
    })
}
