use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn stand_view() -> f32 {
    30.0
}

fn stand_splay() -> f32 {
    22.0
}

fn stand_arm_l() -> [f32; 2] {
    [-52.0, -14.0]
}

fn stand_arm_r() -> [f32; 2] {
    [-52.0, 14.0]
}

/// A pose's on/off switch (`tongue`, `mouth`, `chalky`, `lie`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Flag(pub bool);

fn open_eyes() -> String {
    "open".into()
}

/// One pose of the rig in degrees (BODY.md §2); a missing field keeps the stand's value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlushRigPose {
    #[serde(default)]
    pub label: String,
    #[serde(default = "stand_view")]
    pub view: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub lean: f32,
    #[serde(default)]
    pub roll: f32,
    #[serde(default = "stand_splay")]
    pub splay: f32,
    #[serde(default)]
    pub head: [f32; 3],
    #[serde(default = "stand_arm_l", rename = "armL")]
    pub arm_l: [f32; 2],
    #[serde(default = "stand_arm_r", rename = "armR")]
    pub arm_r: [f32; 2],
    #[serde(default, rename = "legL")]
    pub leg_l: [f32; 2],
    #[serde(default, rename = "legR")]
    pub leg_r: [f32; 2],
    #[serde(default, rename = "ankleL")]
    pub ankle_l: f32,
    #[serde(default, rename = "ankleR")]
    pub ankle_r: f32,
    #[serde(default)]
    pub tail: f32,
    #[serde(default, rename = "elbowL")]
    pub elbow_l: f32,
    #[serde(default, rename = "elbowR")]
    pub elbow_r: f32,
    #[serde(default, rename = "kneeL")]
    pub knee_l: f32,
    #[serde(default, rename = "kneeR")]
    pub knee_r: f32,
    #[serde(default)]
    pub squash: f32,
    #[serde(default = "open_eyes")]
    pub eyes: String,
    #[serde(default)]
    pub tongue: Flag,
    #[serde(default)]
    pub mouth: Flag,
    #[serde(default)]
    pub chalky: Flag,
    #[serde(default)]
    pub lie: Flag,
}

impl Default for PlushRigPose {
    fn default() -> Self {
        Self {
            label: String::new(),
            view: stand_view(),
            y: 0.0,
            lean: 0.0,
            roll: 0.0,
            splay: stand_splay(),
            head: [0.0; 3],
            arm_l: stand_arm_l(),
            arm_r: stand_arm_r(),
            leg_l: [0.0; 2],
            leg_r: [0.0; 2],
            ankle_l: 0.0,
            ankle_r: 0.0,
            tail: 0.0,
            elbow_l: 0.0,
            elbow_r: 0.0,
            knee_l: 0.0,
            knee_r: 0.0,
            squash: 0.0,
            eyes: open_eyes(),
            tongue: Flag(false),
            mouth: Flag(false),
            chalky: Flag(false),
            lie: Flag(false),
        }
    }
}

/// Decodes a pose library: JSON `{ "name": pose }` (BODY.md §2).
pub fn pose_library(input: &str) -> Result<BTreeMap<String, PlushRigPose>, serde_json::Error> {
    serde_json::from_str(input)
}

/// Blends `a` toward `b` by `t` (BODY.md §2).
#[must_use]
pub fn blend(a: &PlushRigPose, b: &PlushRigPose, t: f32) -> PlushRigPose {
    let f = |from: f32, to: f32| from + (to - from) * t;
    let mut out = if t < 0.5 { a.clone() } else { b.clone() };
    out.view = f(a.view, b.view);
    out.y = f(a.y, b.y);
    out.lean = f(a.lean, b.lean);
    out.roll = f(a.roll, b.roll);
    out.splay = f(a.splay, b.splay);
    out.head = [0, 1, 2].map(|i| {
        f(
            a.head.get(i).copied().unwrap_or(0.0),
            b.head.get(i).copied().unwrap_or(0.0),
        )
    });
    let pair = |from: [f32; 2], to: [f32; 2]| [f(from[0], to[0]), f(from[1], to[1])];
    out.arm_l = pair(a.arm_l, b.arm_l);
    out.arm_r = pair(a.arm_r, b.arm_r);
    out.leg_l = pair(a.leg_l, b.leg_l);
    out.leg_r = pair(a.leg_r, b.leg_r);
    out.ankle_l = f(a.ankle_l, b.ankle_l);
    out.ankle_r = f(a.ankle_r, b.ankle_r);
    out.tail = f(a.tail, b.tail);
    out.elbow_l = f(a.elbow_l, b.elbow_l);
    out.elbow_r = f(a.elbow_r, b.elbow_r);
    out.knee_l = f(a.knee_l, b.knee_l);
    out.knee_r = f(a.knee_r, b.knee_r);
    out.squash = f(a.squash, b.squash);
    out
}
