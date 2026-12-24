mod articulated;
mod blend;
mod cache;
mod expression;
mod field;
mod footing;
mod gait;
mod gear;
mod gesture;
mod ground;
mod idle;
mod leg;
mod loadout;
mod marks;
mod material;
mod portrait;
mod reaction;
mod reaction_keys;
mod talk;

use std::collections::BTreeMap;

pub use articulated::{
    ArticulatedFrame, ArticulatedPart, BodyShape, HeadShape, Look, Lump, PartShape, PartSlot,
    Quadruped, QuadrupedPose, Species, articulate, frame_mat4, standard_rig,
};
pub use blend::{PoseBlender, compose_pose};
pub use cache::BakeCache;
pub use expression::{Activity, Expression, Face, activity_pose};
pub use field::{Figure, Neck};
pub use footing::{FootedWalker, SurfaceQuery};
pub use gait::walking_pose;
pub use gear::{Gear, Tone, WornPart};
pub use gesture::Gesture;
pub use idle::Idle;
pub use loadout::{Layer, Loadout, Sockets};
pub use loom_procgen::MeshData;
pub use marks::{Cue, Foot, Mark, gait_fraction, marks_crossed, walk_marks};
pub use material::material;
pub use portrait::{Portrait, portrait_pose};
pub use reaction::Reaction;
pub use talk::Talk;

use field::Bridge;
use loom_procgen::Sdf;
use loom_render::Vec3;
use plushspec::{BodyChannels, BodyError, Plush, PlushRigPose, Surface};

const BRIDGE_INSIDE: f32 = 0.1;
const GROW: f32 = 0.15;

/// How a plush is baked: the cell, finer cells by material, the crevice reach, the host's channels and the neck.
#[derive(Clone, Debug, PartialEq)]
pub struct Bake {
    pub cell: f32,
    pub fine: BTreeMap<String, f32>,
    pub crevice: f32,
    pub channels: BodyChannels,
    pub neck: Option<Neck>,
}

/// One material's mesh in one pose, its crevice AO in the vertex colours, with the mean of its paint.
#[derive(Clone, Debug, PartialEq)]
pub struct PlushMesh {
    pub material: String,
    pub mesh: MeshData,
    pub surface: Surface,
}

/// Why a plush could not be baked.
#[derive(Clone, Debug, PartialEq)]
pub enum BakeError {
    Body(BodyError),
    Loom(loom_procgen::BakeError),
}

impl Default for Bake {
    fn default() -> Self {
        Self {
            cell: 0.05,
            fine: BTreeMap::new(),
            crevice: 0.06,
            channels: BodyChannels::default(),
            neck: Some(Neck {
                radius: 0.16,
                blend: 0.14,
            }),
        }
    }
}

impl std::fmt::Display for BakeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Body(why) => write!(f, "plush body: {why}"),
            Self::Loom(why) => write!(f, "loom: {why}"),
        }
    }
}

impl std::error::Error for BakeError {}

/// One list a pose, in the order asked: a mesh a material with any surface there, in the plush's material order.
pub fn bake(
    plush: &Plush,
    poses: &[PlushRigPose],
    bake: &Bake,
) -> Result<Vec<Vec<PlushMesh>>, BakeError> {
    poses
        .iter()
        .map(|pose| posed(plush, &bake_pose(pose), bake))
        .collect()
}

fn bake_pose(pose: &PlushRigPose) -> PlushRigPose {
    PlushRigPose {
        label: String::new(),
        view: 0.0,
        squash: 0.0,
        ..pose.clone()
    }
}

fn posed(plush: &Plush, pose: &PlushRigPose, bake: &Bake) -> Result<Vec<PlushMesh>, BakeError> {
    let skeleton = plush.skeleton(pose, [0.0; 2]);
    let open = channels(plush, pose, bake, 0.0);
    let shut = channels(plush, pose, bake, 1.0);
    plush
        .sample(skeleton.hips.origin, &skeleton, &open)
        .map_err(BakeError::Body)?;
    let own = |m: usize| {
        let mut body = plush.body().clone();
        body.parts.retain(|part| part.material == m);
        Figure::part(plush, body, &skeleton, [&open, &shut])
    };
    let (from, to) = (
        Vec3::from(skeleton.hips.origin),
        Vec3::from(skeleton.head.origin),
    );
    let bridged = bake.neck.and_then(|neck| {
        (0..plush.materials().len())
            .find(|m| {
                let f = own(*m);
                f.distance(from.lerp(to, BRIDGE_INSIDE)) < 0.0
                    && f.distance(to.lerp(from, BRIDGE_INSIDE)) < 0.0
            })
            .map(|m| (m, Bridge { from, to, neck }))
    });
    let [low, high] = plush.bounds(&skeleton).map(Vec3::from);
    let mut meshes = Vec::new();
    for (m, name) in plush.materials().iter().enumerate() {
        let bridge = bridged.filter(|(b, _)| *b == m).map(|(_, b)| b);
        let figure = own(m).bridged(bridge);
        let cell = bake.fine.get(name).copied().unwrap_or(bake.cell);
        let mesh = grown(&figure, [low, high], cell, bake.crevice)?;
        if mesh.index.is_empty() {
            continue;
        }
        let surface = material::mean(mesh.at.iter().map(|p| figure.surface(*p)));
        meshes.push(PlushMesh {
            material: name.clone(),
            mesh,
            surface,
        });
    }
    Ok(meshes)
}

fn grown(
    figure: &Figure,
    [low, high]: [Vec3; 2],
    cell: f32,
    crevice: f32,
) -> Result<MeshData, BakeError> {
    let mut grow = GROW;
    loop {
        let baker = loom_procgen::Bake {
            low: low - Vec3::splat(grow),
            high: high + Vec3::splat(grow),
            cell,
            crevice,
        };
        match baker.mesh(figure) {
            Err(loom_procgen::BakeError::Open) => grow += GROW,
            done => return done.map_err(BakeError::Loom),
        }
    }
}

fn channels(plush: &Plush, pose: &PlushRigPose, bake: &Bake, blink: f32) -> BodyChannels {
    let mut channels = bake.channels.clone();
    let mut set = |name: &str, value: f32| channels.floats.insert(name.to_owned(), value);
    set("eye_kind", eye_kind(&pose.eyes));
    set("blink", blink);
    if pose.mouth.0 {
        set("mouth", 2.0);
    } else if pose.tongue.0 {
        set("mouth", 1.0);
    }
    if pose.chalky.0 {
        set("chalk_L", plush.spec().chalk);
        set("chalk_R", plush.spec().chalk);
    }
    channels
}

fn eye_kind(eyes: &str) -> f32 {
    match eyes {
        "shut" => 1.0,
        "narrow" => 2.0,
        "wide" => 3.0,
        "happy" => 4.0,
        "strain" => 5.0,
        "sleepy" => 6.0,
        _ => 0.0,
    }
}

/// Centre and floor a baked pose at a given height with one transform for all its materials.
#[must_use]
pub fn display_transform(parts: &[PlushMesh], height: f32) -> Option<loom_render::Mat4> {
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = -low;
    for &p in parts.iter().flat_map(|part| &part.mesh.at) {
        if !p.is_finite() {
            return None;
        }
        low = low.min(p);
        high = high.max(p);
    }
    let scale = height / (high.y - low.y);
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let pivot = (low * 0.5 + high * 0.5).with_y(low.y);
    let m = loom_render::Mat4::from_scale(Vec3::splat(scale))
        * loom_render::Mat4::from_translation(-pivot);
    m.is_finite().then_some(m)
}

#[cfg(test)]
mod display_tests {
    use super::*;
    #[test]
    fn one_scale_across_materials() {
        let part = |at| PlushMesh {
            material: String::new(),
            mesh: MeshData {
                at: vec![at],
                ..Default::default()
            },
            surface: Surface::default(),
        };
        let parts = [part(Vec3::new(1., -1., 2.)), part(Vec3::new(3., 3., 2.))];
        let m = display_transform(&parts, 2.);
        assert_eq!(
            m.map(|x| x.transform_point3(Vec3::new(2., -1., 2.))),
            Some(Vec3::ZERO)
        );
        assert_eq!(
            m.map(|x| x.transform_point3(Vec3::new(2., 3., 2.))),
            Some(Vec3::Y * 2.)
        );
        assert!(display_transform(&[], 2.).is_none());
        assert!(display_transform(&parts, -1.).is_none());
    }
}
