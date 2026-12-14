use crate::plush::Plush;
use crate::pose::Pose;
use crate::records::{Placement, Vec2};
use plushspec::PlushRigPose;
use plushspec::walk;
use std::sync::{Arc, Mutex, PoisonError};

/// The ground at one point: its height, and its rise along x and along z.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct GroundPoint {
    pub height: f32,
    pub slope: Vec2,
}

/// All that plush knows of a world: the ground under one point, answered by the host.
#[uniffi::export(with_foreign)]
pub trait Ground: Send + Sync {
    fn at(&self, x: f32, z: f32) -> GroundPoint;
}

/// How the legs are drawn: planted on the ground, or as the pose has them (a sit, a lie).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Feet {
    Placed,
    AsPosed,
}

/// The figure after a step: where it stands, its pose, its ears' bounce and its speed.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Stance {
    pub place: Placement,
    pub pose: Pose,
    pub ears: f32,
    pub speed: f32,
    pub arrived: bool,
}

/// A figure walking on the ground its host answers (MATH.md §5).
#[derive(Debug, uniffi::Object)]
pub struct Walker(Mutex<walk::Walker>);

struct Level(f32);

impl Ground for Level {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        let here = walk::Ground::at(&walk::Level(self.0), x, z);
        GroundPoint {
            height: here.height,
            slope: here.slope.into(),
        }
    }
}

struct Asked<'a>(&'a dyn Ground);

impl walk::Ground for Asked<'_> {
    fn at(&self, x: f32, z: f32) -> walk::GroundPoint {
        let here = self.0.at(x, z);
        walk::GroundPoint {
            height: here.height,
            slope: here.slope.into(),
        }
    }
}

/// A flat floor at one height.
#[uniffi::export]
#[must_use]
pub fn level(height: f32) -> Arc<dyn Ground> {
    Arc::new(Level(height))
}

#[uniffi::export]
impl Walker {
    /// A figure standing at `at` (x, z), facing `heading` (radians about +y; 0 faces +z).
    #[uniffi::constructor]
    #[must_use]
    pub fn new(plush: &Plush, at: Vec2, heading: f32) -> Self {
        Self(Mutex::new(walk::Walker::new(&plush.0, at.into(), heading)))
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "uniffi hands lists and foreign objects over by value"
    )]
    /// One step of `dt` seconds towards `towards` in `pose`, asking `ground` at most three times.
    pub fn step(
        &self,
        dt: f32,
        towards: Option<Vec2>,
        pose: Pose,
        feet: Feet,
        ground: Arc<dyn Ground>,
    ) -> Stance {
        let pose = PlushRigPose::from(pose);
        let ask = walk::Walk {
            towards: towards.map(Into::into),
            pose: &pose,
            feet: match feet {
                Feet::Placed => walk::Feet::Placed,
                Feet::AsPosed => walk::Feet::AsPosed,
            },
        };
        let stance = self.0.lock().unwrap_or_else(PoisonError::into_inner).step(
            dt,
            &ask,
            &Asked(ground.as_ref()),
        );
        Stance {
            place: stance.place.into(),
            pose: stance.pose.into(),
            ears: stance.ears,
            speed: stance.speed,
            arrived: stance.arrived,
        }
    }
}
