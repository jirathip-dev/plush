use std::collections::BTreeMap;
use std::f64::consts::PI;

use loom_render::{Mat4, Vec3, Vertex};
use plush_sewn::{Bent, Fabric, Outfit, Prop, Sewn};
use plushspec::{SoftFrame, SoftMotion, SoftPlace};

use super::dents::beside;
use super::follows::cast;
use super::pressed::SECONDS;
use super::{idle, plain};
use crate::toys;

fn spun(about: Vec3, axis: Vec3, angle: f64, grain: f32) -> SoftMotion {
    let (sin, cos) = angle.sin_cos();
    let axis = axis.normalize().as_dvec3();
    let all = (-9..=9).flat_map(|x| (-3..=18).flat_map(move |y| (-9..=9).map(move |z| [x, y, z])));
    let moved = all.map(|on: [i32; 3]| {
        let off = Vec3::from(SoftPlace::rest(on, grain)).as_dvec3() - about.as_dvec3();
        let to = off * cos + axis.cross(off) * sin + axis * (axis.dot(off) * (1.0 - cos));
        let by = (to - off).as_vec3().to_array();
        SoftPlace { on, by }
    });
    let frame = SoftFrame {
        moved: moved.collect(),
        ..SoftFrame::default()
    };
    SoftMotion {
        schema_version: 1,
        id: "spun".into(),
        seconds: SECONDS,
        grain,
        frames: vec![frame],
    }
}

type Key = (u32, [u8; 4], [u32; 4]);

fn parts(toy: &Sewn, all: &[Vertex]) -> BTreeMap<Key, Vec<[Vec3; 2]>> {
    let mut parts: BTreeMap<Key, Vec<[Vec3; 2]>> = BTreeMap::new();
    let mut all = all.iter();
    for mesh in toy.meshes(false) {
        let own = mesh.vertices.iter().zip(&mesh.skins).zip(&mesh.parts);
        for (((rest, skin), part), now) in own.zip(all.by_ref()) {
            if *part > 0 {
                let key = (*part, skin.joints, skin.weights.map(f32::to_bits));
                let both = [rest.at.into(), now.at.into()];
                parts.entry(key).or_default().push(both);
            }
        }
    }
    parts
}

fn stretched(all: &[[Vec3; 2]]) -> f32 {
    let some = all.iter().step_by((all.len() / 12).max(1));
    let pairs = some.flat_map(|[rest, now]| {
        let far = |[was, is]: &[Vec3; 2]| (is.distance(*now) - was.distance(*rest)).abs();
        all.iter().map(far)
    });
    pairs.fold(0.0, f32::max)
}

#[test]
fn a_stiff_part_keeps_its_shape_however_far_its_skin_is_turned() {
    let axes = [
        Vec3::X,
        Vec3::Y,
        Vec3::Z,
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(-1.0, 2.0, 3.0),
    ];
    let near = [0.0, 1e-5, 5e-4, -5e-4, 0.02];
    let told = beside(cast().step_by(3), |(name, toy)| {
        let tall = toy.height();
        let about = Vec3::Y * 0.7 * tall;
        let mut count = 0;
        for axis in axes {
            for angle in near.map(|near| PI - near).into_iter().chain([1.0]) {
                let motion = spun(about, axis, angle, 0.1 * tall);
                let follower = toy.follower(&motion, false);
                for frame in &motion.frames {
                    let bent = follower.bent(&toy, frame, &idle(), &plain());
                    let all = follower.vertices(&toy, &bent);
                    for ((part, ..), own) in parts(&toy, &all) {
                        let off = stretched(&own);
                        assert!(
                            off < 2e-5 * tall,
                            "{name}, {part}: {axis} by {angle}: {off}"
                        );
                        count += 1;
                    }
                }
            }
        }
        count
    });
    assert!(told.iter().all(|parts| *parts >= 60), "{told:?}");
}

fn turned(toy: &Sewn, bent: &Bent, spin: Mat4) -> Vec<Vec3> {
    let mut all = Vec::new();
    for mesh in toy.meshes(false) {
        for (rest, skin) in mesh.vertices.iter().zip(&mesh.skins) {
            let pulls = skin.joints.iter().zip(skin.weights);
            let pulls = pulls.map(|(joint, share)| {
                let own = bent.palette.get(usize::from(*joint)).copied();
                own.unwrap_or_default() * share
            });
            let to = spin.transform_point3(rest.at.into());
            all.push(pulls.sum::<Mat4>().transform_point3(to));
        }
    }
    all
}

fn edges(toy: &Sewn) -> Vec<[usize; 2]> {
    let (mut first, mut all) = (0, Vec::new());
    for mesh in toy.meshes(false) {
        let (tris, _) = mesh.indices.as_chunks::<3>();
        for tri in tris {
            let [a, b, c] = tri.map(|i| first + usize::try_from(i).unwrap_or(usize::MAX));
            all.extend([[a, b], [b, c], [c, a]]);
        }
        first += mesh.vertices.len();
    }
    all
}

fn spins(name: &str, toy: &Sewn) -> usize {
    let tall = toy.height();
    let about = Vec3::Y * 0.7 * tall;
    let axes = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::new(-1.0, 2.0, 3.0)];
    let mut count = 0;
    for axis in axes {
        for angle in [0.1, -0.1, 1.0, 3.0] {
            let motion = spun(about, axis, f64::from(angle), 0.1 * tall);
            let spin = Mat4::from_axis_angle(axis.normalize(), angle);
            let spin = Mat4::from_translation(about) * spin * Mat4::from_translation(-about);
            let follower = toy.follower(&motion, false);
            for frame in &motion.frames {
                let bent = follower.bent(toy, frame, &idle(), &plain());
                let all = follower.vertices(toy, &bent);
                let want = turned(toy, &bent, spin);
                assert_eq!(all.len(), want.len());
                let told = format!("{name}: {axis} by {angle}");
                let own: Vec<Vec3> = all.iter().map(|own| own.at.into()).collect();
                for (own, want) in own.iter().zip(&want) {
                    let off = own.distance(*want) / tall;
                    assert!(off < 1e-5, "{told}: {off} off at {want}");
                }
                for [from, to] in edges(toy) {
                    let long = |all: &[Vec3]| Some(all.get(from)?.distance(*all.get(to)?));
                    let off = long(&own).zip(long(&want));
                    let off = off.map_or(f32::NAN, |(own, want)| (own - want).abs() / tall);
                    assert!(off < 1e-5, "{told}: an edge is {off} longer or shorter");
                    count += 1;
                }
            }
        }
    }
    count
}

#[test]
fn a_whole_turn_of_the_skin_carries_every_part_and_edge_with_it() {
    let metal = Fabric::METAL.dyed([0.5; 3]);
    let hat = Outfit::default().bearing(Prop::tall_hat(metal, metal));
    let hats = toys::all().into_iter().map(|(name, pattern)| {
        (
            format!("{name} in a tall hat"),
            Sewn::dressed(&pattern, &hat),
        )
    });
    let told = beside(cast().chain(hats).step_by(3), |(name, toy)| {
        spins(&name, &toy)
    });
    assert!(told.iter().all(|count| *count > 1000), "{told:?}");
}
