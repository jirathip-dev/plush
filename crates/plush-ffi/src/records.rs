use plushspec::{BodyChannels, BodySample, PlushRigSkeleton};
use std::collections::HashMap;

/// Two floats: an (x, z) spot, a look's (yaw, pitch), a pose's pair of angles.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

/// A point or a direction.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Four floats: a tail segment's point and radius.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// A 3×3 rotation by its rows.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Rotation {
    pub row0: Vec3,
    pub row1: Vec3,
    pub row2: Vec3,
}

/// A bone's frame: rotation, origin and uniform scale; a point goes to `origin + s * rotation * p`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Frame {
    pub rotation: Rotation,
    pub origin: Vec3,
    pub s: f32,
}

/// Where the figure stands in the world, and how much it is squashed.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Placement {
    pub world: Frame,
    pub squash: f32,
}

/// The box around a figure: low and high corners.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Bounds {
    pub low: Vec3,
    pub high: Vec3,
}

/// A posed skeleton; each sided list is `[left, right]`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Skeleton {
    pub hips: Frame,
    pub head: Frame,
    pub arm: Vec<Frame>,
    pub fore: Vec<Frame>,
    pub leg: Vec<Frame>,
    pub shin: Vec<Frame>,
    pub shoe: Vec<Frame>,
    pub tail: Vec<Vec4>,
    pub arm_root: Vec<Vec3>,
    pub elbow: Vec<Vec3>,
    pub paw: Vec<Vec3>,
    pub marks: HashMap<String, Vec<Vec3>>,
    pub points: Vec<Vec3>,
    pub bounds: Bounds,
}

/// The host's channel values (BODY.md §3).
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Channels {
    pub floats: HashMap<String, f32>,
    pub poke_at: Vec3,
    pub look: Vec2,
}

/// A painted surface (BODY.md §4).
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Surface {
    pub alb: Vec3,
    pub spec: f32,
    pub gloss: f32,
    pub wrap: f32,
    pub sheen: f32,
    pub emit: Vec3,
}

/// The body at one point: distance, winning material index and its surface.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Sample {
    pub distance: f32,
    pub part: Option<u32>,
    pub surface: Surface,
}

impl From<[f32; 2]> for Vec2 {
    fn from([x, y]: [f32; 2]) -> Self {
        Self { x, y }
    }
}

impl From<Vec2> for [f32; 2] {
    fn from(v: Vec2) -> Self {
        [v.x, v.y]
    }
}

impl From<[f32; 3]> for Vec3 {
    fn from([x, y, z]: [f32; 3]) -> Self {
        Self { x, y, z }
    }
}

impl From<Vec3> for [f32; 3] {
    fn from(v: Vec3) -> Self {
        [v.x, v.y, v.z]
    }
}

impl From<[f32; 4]> for Vec4 {
    fn from([x, y, z, w]: [f32; 4]) -> Self {
        Self { x, y, z, w }
    }
}

impl From<plushspec::Frame> for Frame {
    fn from(f: plushspec::Frame) -> Self {
        let [row0, row1, row2] = f.rotation.map(Vec3::from);
        Self {
            rotation: Rotation { row0, row1, row2 },
            origin: f.origin.into(),
            s: f.s,
        }
    }
}

impl From<Frame> for plushspec::Frame {
    fn from(f: Frame) -> Self {
        let r = f.rotation;
        Self {
            rotation: [r.row0.into(), r.row1.into(), r.row2.into()],
            origin: f.origin.into(),
            s: f.s,
        }
    }
}

impl From<plushspec::Placement> for Placement {
    fn from(p: plushspec::Placement) -> Self {
        Self {
            world: p.world.into(),
            squash: p.squash,
        }
    }
}

impl From<Placement> for plushspec::Placement {
    fn from(p: Placement) -> Self {
        Self {
            world: p.world.into(),
            squash: p.squash,
        }
    }
}

impl From<[[f32; 3]; 2]> for Bounds {
    fn from([low, high]: [[f32; 3]; 2]) -> Self {
        Self {
            low: low.into(),
            high: high.into(),
        }
    }
}

impl Skeleton {
    pub(crate) fn of(s: &PlushRigSkeleton, bounds: [[f32; 3]; 2]) -> Self {
        let frames = |f: &[plushspec::Frame; 2]| f.iter().copied().map(Frame::from).collect();
        let points = |p: &[[f32; 3]]| p.iter().copied().map(Vec3::from).collect();
        Self {
            hips: s.hips.into(),
            head: s.head.into(),
            arm: frames(&s.arm),
            fore: frames(&s.fore),
            leg: frames(&s.leg),
            shin: frames(&s.shin),
            shoe: frames(&s.shoe),
            tail: s.tail.iter().copied().map(Vec4::from).collect(),
            arm_root: points(&s.arm_root),
            elbow: points(&s.elbow()),
            paw: points(&s.paw),
            marks: s
                .marks
                .iter()
                .map(|(name, at)| (name.clone(), points(at)))
                .collect(),
            points: points(&s.points()),
            bounds: bounds.into(),
        }
    }
}

impl From<Channels> for BodyChannels {
    fn from(c: Channels) -> Self {
        Self {
            floats: c.floats.into_iter().collect(),
            poke_at: c.poke_at.into(),
            look: c.look.into(),
        }
    }
}

impl From<BodyChannels> for Channels {
    fn from(c: BodyChannels) -> Self {
        Self {
            floats: c.floats.into_iter().collect(),
            poke_at: c.poke_at.into(),
            look: c.look.into(),
        }
    }
}

impl From<BodySample> for Sample {
    fn from(s: BodySample) -> Self {
        let f = s.surface;
        Self {
            distance: s.distance,
            part: s.part.and_then(|p| u32::try_from(p).ok()),
            surface: Surface {
                alb: f.alb.into(),
                spec: f.spec,
                gloss: f.gloss,
                wrap: f.wrap,
                sheen: f.sheen,
                emit: f.emit.into(),
            },
        }
    }
}
