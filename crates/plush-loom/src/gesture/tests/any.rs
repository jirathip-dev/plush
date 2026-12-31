use std::f32::consts::TAU;

use loom_render::{Mat4, Vec3};
use plushspec::{PlushGait, PlushRigPose, PlushRigSpec};
use proptest::prelude::*;
use proptest::sample::select;
use serde::Deserialize;

use crate::articulated::extent;
use crate::{
    Activity, ArticulatedFrame, BodyShape, Expression, PartSlot, Species, activity_pose, frame_mat4,
};

#[cfg(not(target_family = "wasm"))]
#[path = "../../../../plushspec/tests/conformance/cycles.rs"]
mod cycles;

pub(crate) use cycles::{config, finite};

#[derive(Deserialize)]
pub(crate) struct Figure {
    pub(crate) gait: PlushGait,
    pub(crate) rig: PlushRigSpec,
}

pub(crate) fn figure() -> Result<Figure, TestCaseError> {
    let text = include_str!("../../../../../spec/fixtures/neutral-figure.json");
    serde_json::from_str(text).map_err(|e| TestCaseError::fail(e.to_string()))
}

pub(crate) fn activity() -> impl Strategy<Value = Activity> {
    use Activity::{Carry, Celebrate, Idle, Rest, Sleep, Walk, Work};
    select(vec![Idle, Walk, Carry, Work, Celebrate, Rest, Sleep])
}

pub(crate) fn expression() -> impl Strategy<Value = Expression> {
    use Expression::{
        Alert, Angry, Focused, Happy, Neutral, Sad, Sleepy, Strain, Surprised, Tired,
    };
    let own = [Neutral, Focused, Happy, Alert, Tired];
    select([own, [Strain, Sleepy, Sad, Angry, Surprised]].concat())
}

pub(crate) fn species() -> impl Strategy<Value = Species> {
    select(&Species::ALL[..])
}

pub(crate) fn pose() -> impl Strategy<Value = PlushRigPose> {
    let own = (activity(), expression(), 0.0..TAU);
    own.prop_map(|(activity, expression, phase)| activity_pose(activity, expression, phase))
}

pub(crate) fn steps() -> impl Iterator<Item = f32> {
    (0..=200_u16).map(|step| f32::from(step) / 200.0)
}

pub(crate) fn point(span: f32) -> impl Strategy<Value = Vec3> {
    prop::array::uniform3(-span..span).prop_map(Vec3::from)
}

pub(crate) fn feet(shape: &BodyShape, pose: &PlushRigPose) -> [Vec3; 2] {
    let shoes = shape.rig.skeleton(pose, 0.0, 0.0).shoe;
    shoes.map(|shoe| frame_mat4(&shoe).w_axis.truncate())
}

pub(crate) fn lowest(frame: &ArticulatedFrame, of: impl Fn(PartSlot) -> bool) -> f32 {
    let parts = frame.parts.iter().filter(|part| of(part.slot));
    let low = parts.map(|part| part.local.w_axis.y - extent(&part.local, part.size, Vec3::Y));
    low.fold(f32::INFINITY, f32::min)
}

pub(crate) fn no_jump(now: &ArticulatedFrame, was: &ArticulatedFrame) -> bool {
    let near = |now: Mat4, was: Mat4| {
        let turns = [
            now.x_axis - was.x_axis,
            now.y_axis - was.y_axis,
            now.z_axis - was.z_axis,
        ];
        now.w_axis.distance(was.w_axis) < 0.1 && turns.iter().all(|turn| turn.length() < 0.1)
    };
    near(now.tool_socket, was.tool_socket) && near(now.hat_socket, was.hat_socket)
}
