use crate::error::PlushError;
use crate::plush::{Plush, Shader};
use crate::records::{Bounds, Sample, Vec2, Vec3};
use plushspec::{
    SceneBackdrop, SceneCameraSpec, SceneLightingSpec, ScenePlacement, SceneSky, SceneSpec,
    SceneWaypoint, convert,
};
use std::sync::Arc;

/// A sky's horizon and zenith colours.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct SkyColours {
    pub horizon: Vec3,
    pub zenith: Vec3,
}

/// The sky at day, dusk and night: what is drawn where no prop is.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Sky {
    pub day: SkyColours,
    pub dusk: SkyColours,
    pub night: SkyColours,
}

/// Where the camera looks from, at what, and its focal length.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Camera {
    pub target: Vec3,
    pub distance: f32,
    pub height: f32,
    pub focal_length: f32,
}

/// The key light, the accent lamp and the ambient, at day, dusk and night.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Lighting {
    pub key_dir: Vec3,
    pub accent_pos: Vec3,
    pub accent_color: Vec3,
    pub accent_power: Vec3,
    pub day_key: Vec3,
    pub dusk_key: Vec3,
    pub night_key: Vec3,
    pub day_ambient: Vec3,
    pub dusk_ambient: Vec3,
    pub night_ambient: Vec3,
}

/// A walk spot and the way the figure faces there.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Waypoint {
    pub pos_xz: Vec2,
    pub yaw: f32,
}

/// One prop placed by id: where, turned how far, how large, and whether the figure's shadow falls on it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Placed {
    pub prop: String,
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub shadowed: bool,
}

/// A scene: the sky, the camera, the lights, the walk spots and the placed props.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Scene {
    pub id: String,
    pub display_name: String,
    pub sky: Sky,
    pub camera: Camera,
    pub lighting: Lighting,
    pub waypoints: Vec<Waypoint>,
    pub props: Vec<Placed>,
}

/// A prop read, checked and resolved: a body and its paint, with no rig.
#[derive(Debug, uniffi::Object)]
pub struct Prop(plushspec::Prop);

#[uniffi::export]
impl Prop {
    /// Reads a prop file: version 3 only, every look written out, its body typed.
    #[uniffi::constructor]
    pub fn new(json: &str) -> Result<Arc<Self>, PlushError> {
        Ok(Arc::new(Self(plushspec::Prop::read(json)?)))
    }

    /// The id a scene places it by.
    #[must_use]
    pub fn id(&self) -> String {
        self.0.id().to_string()
    }

    /// The materials in part order; `sky` among them is drawn as the backdrop.
    #[must_use]
    pub fn materials(&self) -> Vec<String> {
        self.0.materials().to_vec()
    }

    /// The box around its bound points; none when it has no edge.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        self.0.bounds().map(Bounds::from)
    }

    /// The prop at `at` (its own space) at a time of day (0 day, 1 dusk, 2 night).
    pub fn sample(&self, at: Vec3, time_of_day: f32) -> Result<Sample, PlushError> {
        Ok(self.0.sample(at.into(), time_of_day)?.into())
    }
}

fn colours([horizon, zenith]: [[f32; 3]; 2]) -> SkyColours {
    SkyColours {
        horizon: horizon.into(),
        zenith: zenith.into(),
    }
}

fn pair(c: SkyColours) -> [[f32; 3]; 2] {
    [c.horizon.into(), c.zenith.into()]
}

mirror!(
    SceneCameraSpec,
    Camera,
    [target, distance, height, focal_length]
);
mirror!(SceneWaypoint, Waypoint, [pos_xz, yaw]);
mirror!(ScenePlacement, Placed, [prop, at, yaw, scale, shadowed]);
mirror!(
    SceneLightingSpec,
    Lighting,
    [
        key_dir,
        accent_pos,
        accent_color,
        accent_power,
        day_key,
        dusk_key,
        night_key,
        day_ambient,
        dusk_ambient,
        night_ambient,
    ]
);

fn each<A, B: From<A>>(list: Vec<A>) -> Vec<B> {
    list.into_iter().map(B::from).collect()
}

impl From<SceneSpec> for Scene {
    fn from(s: SceneSpec) -> Self {
        let sky = s.backdrop.sky;
        Self {
            id: s.id,
            display_name: s.display_name,
            sky: Sky {
                day: colours(sky.day),
                dusk: colours(sky.dusk),
                night: colours(sky.night),
            },
            camera: s.camera.into(),
            lighting: s.lighting.into(),
            waypoints: each(s.waypoints),
            props: each(s.props),
        }
    }
}

impl From<Scene> for SceneSpec {
    fn from(s: Scene) -> Self {
        Self {
            schema_version: plushspec::SCENE_SCHEMA_VERSION,
            id: s.id,
            display_name: s.display_name,
            backdrop: SceneBackdrop {
                sky: SceneSky {
                    day: pair(s.sky.day),
                    dusk: pair(s.sky.dusk),
                    night: pair(s.sky.night),
                },
            },
            camera: s.camera.into(),
            lighting: s.lighting.into(),
            waypoints: each(s.waypoints),
            props: each(s.props),
        }
    }
}

fn given(props: &[Arc<Prop>]) -> Vec<&plushspec::Prop> {
    props.iter().map(|p| &p.0).collect()
}

/// Decodes a scene: version 2, or 1 converted as it is read.
#[uniffi::export]
pub fn scene(json: &str) -> Result<Scene, PlushError> {
    Ok(SceneSpec::from_json_str(json)?.into())
}

/// A scene file of any version from the oldest converted up, as the current version.
#[uniffi::export]
pub fn convert_scene(json: &str) -> Result<String, PlushError> {
    Ok(convert::scene(json)?.json)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "uniffi hands lists and foreign objects over by value"
)]
/// A scene's props as WGSL joined after `plush`'s, the Metal source of both joined, and the props' materials.
#[uniffi::export]
pub fn props_shader(
    plush: Arc<Plush>,
    scene: Scene,
    props: Vec<Arc<Prop>>,
) -> Result<Shader, PlushError> {
    let shader = plush_wgsl::props_shader(&scene.into(), &given(&props))?;
    let joined = plush_wgsl::shader(&plush.0).wgsl + &shader.wgsl;
    Ok(Shader {
        msl: plush_msl::metal(&joined)?,
        wgsl: shader.wgsl,
        materials: shader.materials,
    })
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "uniffi hands lists and foreign objects over by value"
)]
/// The bytes of the props shader's `PlushProps` at a time of day (0 day, 1 dusk, 2 night).
#[uniffi::export]
pub fn placed(
    scene: Scene,
    props: Vec<Arc<Prop>>,
    time_of_day: f32,
) -> Result<Vec<u8>, PlushError> {
    Ok(plush_wgsl::placed_bytes(
        &scene.into(),
        &given(&props),
        time_of_day,
    )?)
}
