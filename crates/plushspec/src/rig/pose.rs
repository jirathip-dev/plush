use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A pose's on/off switch (`tongue`, `mouth`, `chalky`, `lie`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Flag(pub bool);

/// One pose of the rig in degrees (BODY.md §2); a missing field keeps the stand's value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlushRigPose {
    pub label: String,
    pub view: f32,
    pub y: f32,
    pub lean: f32,
    pub roll: f32,
    pub splay: f32,
    pub head: [f32; 3],
    pub arm_l: [f32; 2],
    pub arm_r: [f32; 2],
    pub leg_l: [f32; 2],
    pub leg_r: [f32; 2],
    pub ankle_l: f32,
    pub ankle_r: f32,
    pub tail: f32,
    pub elbow_l: f32,
    pub elbow_r: f32,
    pub knee_l: f32,
    pub knee_r: f32,
    pub squash: f32,
    pub eyes: String,
    pub tongue: Flag,
    pub mouth: Flag,
    pub chalky: Flag,
    pub lie: Flag,
}

impl Default for PlushRigPose {
    fn default() -> Self {
        Self {
            label: String::new(),
            view: 30.0,
            y: 0.0,
            lean: 0.0,
            roll: 0.0,
            splay: 22.0,
            head: [0.0; 3],
            arm_l: [-52.0, -14.0],
            arm_r: [-52.0, 14.0],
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
            eyes: "open".into(),
            tongue: Flag(false),
            mouth: Flag(false),
            chalky: Flag(false),
            lie: Flag(false),
        }
    }
}

impl PlushRigPose {
    /// Every number of the pose: the body, head, left limbs, right limbs and tail, then the view, splay and squash.
    #[rustfmt::skip]
    pub fn numbers_mut(&mut self) -> [&mut f32; 24] {
        let Self {
            y, lean, roll, head: [nod, turn, tilt],
            arm_l: [swing_l, out_l], elbow_l, leg_l: [kick_l, wide_l], knee_l, ankle_l,
            arm_r: [swing_r, out_r], elbow_r, leg_r: [kick_r, wide_r], knee_r, ankle_r,
            tail, view, splay, squash, ..
        } = self;
        [
            y, lean, roll, nod, turn, tilt, swing_l, out_l, elbow_l, kick_l, wide_l, knee_l,
            ankle_l, swing_r, out_r, elbow_r, kick_r, wide_r, knee_r, ankle_r, tail, view, splay,
            squash,
        ]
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

macro_rules! shifted {
    ($pose:ident, $from:ident, $to:ident, $t:ident: $($of:ident $([$n:literal])?)*) => {
        $($pose.$of $([$n])? += ($to.$of $([$n])? - $from.$of $([$n])?) * $t;)*
    };
}

fn shift(pose: &mut PlushRigPose, from: &PlushRigPose, to: &PlushRigPose, t: f32) {
    shifted! { pose, from, to, t:
        view y lean roll splay squash tail head[0] head[1] head[2]
        arm_l[0] arm_l[1] arm_r[0] arm_r[1] elbow_l elbow_r
        leg_l[0] leg_l[1] leg_r[0] leg_r[1] knee_l knee_r ankle_l ankle_r
    }
}
