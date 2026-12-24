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
    let nearer = if t < 0.5 { a } else { b };
    let mut out = PlushRigPose {
        label: nearer.label.clone(),
        eyes: nearer.eyes.clone(),
        tongue: nearer.tongue,
        mouth: nearer.mouth,
        chalky: nearer.chalky,
        lie: nearer.lie,
        ..a.clone()
    };
    shift(&mut out, a, b, t);
    out
}

/// The library's cycle `name` between its `.swing` and `.bob` at `phase` radians (BODY.md §2); invalid phase is 0.
#[must_use]
pub fn cycle(
    library: &BTreeMap<String, PlushRigPose>,
    name: &str,
    phase: f32,
) -> Option<PlushRigPose> {
    let mid = library.get(name)?;
    let phase = if phase.is_finite() { phase } else { 0.0 };
    let (sin, cos) = phase.sin_cos();
    let mut pose = mid.clone();
    if let Some(swing) = library.get(&format!("{name}.swing")) {
        shift(&mut pose, mid, swing, sin);
        pose.y = mid.y + (swing.y - mid.y) * sin.abs();
    }
    if let Some(bob) = library.get(&format!("{name}.bob")) {
        shift(&mut pose, mid, bob, cos);
    }
    Some(pose)
}

fn shift(pose: &mut PlushRigPose, from: &PlushRigPose, to: &PlushRigPose, t: f32) {
    let add = |x: &mut f32, a: f32, b: f32| *x += (b - a) * t;
    add(&mut pose.view, from.view, to.view);
    add(&mut pose.y, from.y, to.y);
    add(&mut pose.lean, from.lean, to.lean);
    add(&mut pose.roll, from.roll, to.roll);
    add(&mut pose.splay, from.splay, to.splay);
    for ((x, a), b) in pose.head.iter_mut().zip(from.head).zip(to.head) {
        add(x, a, b);
    }
    let pair = |x: &mut [f32; 2], a: [f32; 2], b: [f32; 2]| {
        add(&mut x[0], a[0], b[0]);
        add(&mut x[1], a[1], b[1]);
    };
    pair(&mut pose.arm_l, from.arm_l, to.arm_l);
    pair(&mut pose.arm_r, from.arm_r, to.arm_r);
    pair(&mut pose.leg_l, from.leg_l, to.leg_l);
    pair(&mut pose.leg_r, from.leg_r, to.leg_r);
    add(&mut pose.ankle_l, from.ankle_l, to.ankle_l);
    add(&mut pose.ankle_r, from.ankle_r, to.ankle_r);
    add(&mut pose.tail, from.tail, to.tail);
    add(&mut pose.elbow_l, from.elbow_l, to.elbow_l);
    add(&mut pose.elbow_r, from.elbow_r, to.elbow_r);
    add(&mut pose.knee_l, from.knee_l, to.knee_l);
    add(&mut pose.knee_r, from.knee_r, to.knee_r);
    add(&mut pose.squash, from.squash, to.squash);
}
