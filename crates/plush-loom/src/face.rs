use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;
use plushspec::rig::PlushRigSpec;

use crate::frame_mat4;
use crate::gesture::ease;

const TILT: f32 = 0.6;
const LIFT: f32 = 0.075;
const WIDEST: f32 = 1.3;
const WITHIN: f32 = 0.5;
const SHARE: f32 = 0.5;
const STARE: f32 = 0.6;
const TURNS: f32 = 60.0;
const NODS: f32 = 32.0;

/// One value for each side of a face. Right is +X, as for every paired piece.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sides {
    pub left: f32,
    pub right: f32,
}

impl Sides {
    #[must_use]
    pub const fn both(value: f32) -> Self {
        Self {
            left: value,
            right: value,
        }
    }

    #[must_use]
    pub const fn of(self, right: bool) -> f32 {
        if right { self.right } else { self.left }
    }

    /// Each side's value as `change` gives it.
    #[must_use]
    pub fn map(self, change: impl Fn(f32) -> f32) -> Self {
        Self {
            left: change(self.left),
            right: change(self.right),
        }
    }

    fn toward(self, to: Self, t: f32) -> Self {
        Self {
            left: mix(self.left, to.left, t),
            right: mix(self.right, to.right, t),
        }
    }
}

/// A point both eyes look at, in the figure's own space, and how much they do: 0 looks straight ahead, 1 at the point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gaze {
    pub at: Vec3,
    pub pull: f32,
}

impl Gaze {
    /// Looks at `point` of the world, for a figure drawn at `place`. Broken numbers look straight ahead.
    #[must_use]
    pub fn at(point: Vec3, place: &Mat4) -> Self {
        let at = place.inverse().transform_point3(point);
        if at.is_finite() {
            Self { at, pull: 1.0 }
        } else {
            Self::default()
        }
    }

    fn toward(self, to: Self, t: f32) -> Self {
        let (from, onto) = (self.pull * (1.0 - t), to.pull * t);
        let pull = from + onto;
        let at = if pull > 0.0 {
            self.at.lerp(to.at, onto / pull)
        } else {
            to.at
        };
        Self { at, pull }
    }

    /// `base` with its head turned `amount` of the way to the point, from 0 to 1, as far as a neck goes. The eyes look at the point whatever the head does, so an `amount` that follows late lets them lead. A point inside the head turns it less the deeper it lies, so one that passes through never snaps it.
    #[must_use]
    pub fn followed(self, rig: &PlushRigSpec, base: &PlushRigPose, amount: f32) -> PlushRigPose {
        let amount = part(amount) * part(self.pull);
        let mut pose = base.clone();
        let mut level = base.clone();
        level.head = [0.0; 3];
        let neck = frame_mat4(&rig.skeleton(&level, 0.0, 0.0).head);
        let to = neck.inverse().transform_point3(self.at);
        let long = to.length();
        if amount <= 0.0 || !long.is_finite() || long <= 0.0 {
            return pose;
        }
        let inside = WITHIN * headroom(rig);
        let amount = amount * ease((long / inside).min(1.0));
        let to = to / long;
        let flat = to.x.hypot(to.z);
        let yaw = within_reach(to.x.atan2(to.z).to_degrees()) * ease((flat / 0.35).min(1.0));
        let up = to.y.atan2(flat).to_degrees().clamp(-NODS, NODS);
        let (yaw, up) = (yaw.to_radians(), up.to_radians());
        let nod = (-up.sin()).atan2(yaw.cos() * up.cos());
        let turn = (yaw.sin() * up.cos()).asin();
        let [was_nod, was_turn, _] = base.head;
        pose.head[0] = mix(was_nod, nod.to_degrees(), amount);
        pose.head[1] = mix(was_turn, turn.to_degrees(), amount);
        pose
    }
}

fn headroom(rig: &PlushRigSpec) -> f32 {
    let long = |offset: [f32; 3]| Vec3::from_array(offset).length();
    let limbs = [
        long(rig.hips),
        long(rig.hip_joint),
        long(rig.shoulder),
        rig.upper_arm.abs() + rig.forearm.abs(),
        long(rig.knee) + long(rig.ankle),
    ];
    let figure = limbs.into_iter().fold(0.0, f32::max);
    let room = long(rig.head).max(SHARE * figure);
    if room > 0.0 { room } else { 1.0 }
}

fn within_reach(yaw: f32) -> f32 {
    let far = yaw.abs();
    let most = far.min(TURNS).min((180.0 - far).max(0.0));
    most.copysign(yaw)
}

/// One control of a [`Face`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    Gaze,
    Blink,
    Wide,
    Squint,
    Raise,
    Knit,
    Open,
    Smile,
}

/// The controls every face shares, all 0 at rest. One performance is a run of these, and each figure answers in its own way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Face {
    pub gaze: Gaze,
    /// 0 open, 0.5 half shut, 1 shut.
    pub blink: Sides,
    /// How the eye is held: 1 stares, -1 lets the upper lid fall shut.
    pub wide: Sides,
    /// How far a cheek pushes the lower lid up, to 1.
    pub squint: Sides,
    /// The brow: 1 raised, -1 lowered.
    pub raise: Sides,
    /// The brow's tilt: 1 a scowl, the inner end down, and -1 a worried brow, the inner end up.
    pub knit: Sides,
    /// How far the mouth is open: 1 wide, a laugh a little more.
    pub open: f32,
    /// A corner of the mouth: 1 a broad smile, -1 a deep frown. A set face uses half of either.
    pub smile: Sides,
}

impl Face {
    /// The face `t` of the way to `to`. Time outside [0, 1] clamps and invalid time stays here.
    #[must_use]
    pub fn toward(self, to: Self, t: f32) -> Self {
        let t = part(t);
        if t <= 0.0 {
            return self;
        }
        if t >= 1.0 {
            return to;
        }
        Self {
            gaze: self.gaze.toward(to.gaze, t),
            blink: self.blink.toward(to.blink, t),
            wide: self.wide.toward(to.wide, t),
            squint: self.squint.toward(to.squint, t),
            raise: self.raise.toward(to.raise, t),
            knit: self.knit.toward(to.knit, t),
            open: mix(self.open, to.open, t),
            smile: self.smile.toward(to.smile, t),
        }
    }

    /// This face with its eyes looking where `gaze` says.
    #[must_use]
    pub const fn looking(mut self, gaze: Gaze) -> Self {
        self.gaze = gaze;
        self
    }

    /// The controls that are away from rest.
    pub fn moved(&self) -> impl Iterator<Item = Control> {
        let set = |sides: Sides| sides != Sides::default();
        let all = [
            (Control::Gaze, self.gaze.pull != 0.0),
            (Control::Blink, set(self.blink)),
            (Control::Wide, set(self.wide)),
            (Control::Squint, set(self.squint)),
            (Control::Raise, set(self.raise)),
            (Control::Knit, set(self.knit)),
            (Control::Open, self.open != 0.0),
            (Control::Smile, set(self.smile)),
        ];
        all.into_iter()
            .filter_map(|(control, moved)| moved.then_some(control))
    }

    pub(crate) fn sound(self) -> Self {
        let signed = |sides: Sides| sides.map(|value| within(value, -1.0, 1.0));
        Self {
            gaze: Gaze {
                pull: part(self.gaze.pull),
                ..self.gaze
            },
            blink: self.blink.map(part),
            wide: signed(self.wide),
            squint: self.squint.map(part),
            raise: signed(self.raise),
            knit: signed(self.knit),
            open: within(self.open, 0.0, WIDEST),
            smile: signed(self.smile),
        }
    }

    pub(crate) fn eye_height(&self, right: bool, blink: f32) -> f32 {
        let wide = self.wide.of(right);
        let held = 1.0 + if wide > 0.0 { STARE * wide } else { wide };
        let shut = 1.0 - (1.0 - part(blink)) * (1.0 - self.blink.of(right));
        (held - self.squint.of(right)) * (1.0 - 0.88 * shut)
    }

    pub(crate) fn brow_turn(&self, right: bool) -> f32 {
        TILT * self.knit.of(right)
    }

    pub(crate) fn brow_lift(&self, right: bool) -> f32 {
        LIFT * self.raise.of(right)
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub(crate) fn part(t: f32) -> f32 {
    within(t, 0.0, 1.0)
}

fn within(value: f32, low: f32, high: f32) -> f32 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_face;
}
