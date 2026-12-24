use std::sync::LazyLock;

use loom_render::{Mat4, Vec3};
use plush_loom::{
    Activity, ArticulatedFrame, Expression, Gesture, Idle, PartSlot, activity_pose, articulate,
    standard_rig,
};

pub const ALL: [Gesture; 5] = [
    Gesture::Strike,
    Gesture::Brace,
    Gesture::Aim,
    Gesture::Cast,
    Gesture::Recoil,
];

#[test]
fn gestures_start_and_end_at_the_callers_pose_and_preserve_footing() {
    let mut base = activity_pose(Activity::Carry, Expression::Focused, 0.7);
    base.knee_r = 13.0;
    base.ankle_l = -9.0;
    let rig = standard_rig();
    let feet = rig.skeleton(&base, 0.0, 0.0).shoe;
    for gesture in ALL {
        for t in [-0.1, 0.0, 1.0, 1.1, f32::NAN, f32::INFINITY] {
            assert_eq!(gesture.sample(&base, t), base);
        }
        let mut prior = None;
        for step in 0..=200_u16 {
            let t = f32::from(step) / 200.0;
            let pose = gesture.sample(&base, t);
            assert_eq!(pose, gesture.sample(&base, t));
            assert_eq!(pose.eyes, base.eyes);
            assert_eq!(rig.skeleton(&pose, 0.0, 0.0).shoe, feet);
            let frame = articulate(
                &rig,
                &pose,
                Expression::Focused,
                Idle::sample(0.0, 0.0),
                0.0,
            );
            let tool = frame.tool_socket;
            assert!(tool.is_finite());
            if let Some(last) = prior {
                assert_continuous(tool, last);
            }
            prior = Some(tool);
        }
    }
}

pub fn assert_continuous(tool: Mat4, last: Mat4) {
    assert!(tool.w_axis.distance(last.w_axis) < 0.10);
    for (axis, prior) in [
        (tool.x_axis, last.x_axis),
        (tool.y_axis, last.y_axis),
        (tool.z_axis, last.z_axis),
    ] {
        let turn = axis.truncate().angle_between(prior.truncate());
        assert!(turn < 0.10, "{axis} turned {turn} rad from {prior}");
    }
}

#[test]
fn each_accent_is_distinct_and_the_strike_lifts_before_it_extends() {
    let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let rig = standard_rig();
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
        let pose = Gesture::Strike.sample(&base, t);
        articulate(
            &rig,
            &pose,
            Expression::Focused,
            Idle::sample(0.0, 0.0),
            0.0,
        )
        .tool_socket
        .w_axis
    };
    let peak = Gesture::Strike.peak();
    assert!(hand(peak * 0.6).y > hand(peak).y);
    assert!(hand(peak).z > hand(0.0).z);
}

const ACTIVITIES: [Activity; 7] = [
    Activity::Idle,
    Activity::Walk,
    Activity::Carry,
    Activity::Work,
    Activity::Celebrate,
    Activity::Rest,
    Activity::Sleep,
];

#[test]
fn gestures_never_push_a_paw_surface_deeper_into_the_head_or_body_than_the_callers_pose() {
    let rig = standard_rig();
    let frame = |pose: &plushspec::PlushRigPose| {
        let idle = Idle::sample(0.0, 0.0);
        articulate(&rig, pose, Expression::Focused, idle, 0.0)
    };
    for activity in ACTIVITIES {
        for phase in [0.0, 0.7, 1.56, 3.1, 4.8] {
            let base = activity_pose(activity, Expression::Focused, phase);
            let floor = Clearance::of(&frame(&base)).floor();
            for gesture in ALL {
                for step in 0..=100_u16 {
                    let pose = gesture.sample(&base, f32::from(step) / 100.0);
                    let reach = Clearance::of(&frame(&pose));
                    assert!(
                        reach.clears(floor),
                        "{gesture:?} over {activity:?} at phase {phase} step {step}: {reach:?} < {floor:?}"
                    );
                }
            }
        }
    }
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
