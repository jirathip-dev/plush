use loom_render::Vec3;
use plushspec::PlushRigPose;

use crate::articulated::extent;
use crate::{Activity, BodyShape, Expression, Look, PartSlot, activity_pose};

const TURN: f32 = 0.32;
const RISE: f32 = 0.08;
const FILL: f32 = 0.88;

/// A camera in the figure's own space, +Y up, with its vertical field of view in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portrait {
    pub eye: Vec3,
    pub target: Vec3,
    pub fov_y: f32,
}

impl Portrait {
    /// Fits the head, ears and shoulders into a picture `aspect` wide to high; invalid view or aspect is 0.5 or 1.
    #[must_use]
    pub fn of(shape: &BodyShape, pose: &PlushRigPose, fov_y: f32, aspect: f32) -> Self {
        let within = |x: f32, low: f32, high: f32, other: f32| {
            if x.is_finite() {
                x.clamp(low, high)
            } else {
                other
            }
        };
        let fov_y = within(fov_y, 0.1, 2.0, 0.5);
        let aspect = within(aspect, 0.1, 10.0, 1.0);
        let turn = pose.view.to_radians() + TURN;
        let back = Vec3::new(turn.sin() * RISE.cos(), RISE.sin(), turn.cos() * RISE.cos());
        let right = Vec3::Y.cross(back).normalize_or(Vec3::X);
        let up = back.cross(right);
        let boxes = framed(shape, pose, [right, up, back]);
        let (low, high) = boxes.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(low, high), (at, half)| (low.min(at - half), high.max(at + half)),
        );
        let mid = low * 0.5 + high * 0.5;
        let tall = (fov_y * 0.5).tan() * FILL;
        let distance = boxes.iter().fold(f32::MIN, |far, (at, half)| {
            let off = (at - mid).abs() + half;
            far.max(at.z + half.z + (off.y / tall).max(off.x / (tall * aspect)))
        });
        let axis = right * mid.x + up * mid.y;
        Self {
            eye: axis + back * distance,
            target: axis + back * mid.z,
            fov_y,
        }
    }
}

fn framed(shape: &BodyShape, pose: &PlushRigPose, axes: [Vec3; 3]) -> Vec<(Vec3, Vec3)> {
    let [right, up, back] = axes;
    let frame = shape.articulate(pose, &Look::default());
    let shown = |slot| {
        matches!(
            slot,
            PartSlot::Head | PartSlot::Snout | PartSlot::Nose | PartSlot::EarOuter
        )
    };
    let shoulders = shape.rig.skeleton(pose, 0.0, 0.0).arm;
    let round = Vec3::splat(shape.arm.size.x * 0.5);
    let on = |at: Vec3| Vec3::new(at.dot(right), at.dot(up), at.dot(back));
    let mut boxes: Vec<_> = frame
        .parts
        .iter()
        .filter(|part| shown(part.slot))
        .map(|part| {
            let half = |axis| extent(&part.local, part.size, axis);
            (
                on(part.local.w_axis.truncate()),
                Vec3::new(half(right), half(up), half(back)),
            )
        })
        .collect();
    boxes.extend(shoulders.map(|arm| (on(Vec3::from(arm.origin)), round)));
    boxes
}

/// A standing still with a head tilt that suits `expression`, to draw with [`Expression::face`].
#[must_use]
pub fn portrait_pose(expression: Expression) -> PlushRigPose {
    let mut pose = activity_pose(Activity::Idle, expression, 0.0);
    (pose.head, pose.lean) = match expression {
        Expression::Neutral => ([0.0, 4.0, 0.0], 0.0),
        Expression::Focused => ([6.0, 0.0, 0.0], 5.0),
        Expression::Happy => ([-5.0, 4.0, 7.0], 0.0),
        Expression::Alert => ([-6.0, 0.0, 0.0], -4.0),
        Expression::Tired => ([12.0, 6.0, 6.0], 5.0),
        Expression::Strain => ([9.0, -5.0, -6.0], 7.0),
        Expression::Sleepy => ([15.0, 0.0, 12.0], 4.0),
    };
    pose
}
