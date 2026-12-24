use std::ops::Range;
use std::time::Instant;

use loom_render::{CoatId, Figure, Instance, Mat4, MaterialId, MeshId, Scene, Vec3, Vertex};
use plush_loom::{Activity, Expression, Look, activity_pose};
use plush_sewn::{Fabrics, Sewn, SewnMesh};
use plushspec::PlushRigPose;

use crate::stage::{Failed, Stage};
use crate::{outfits, toys};

struct Part {
    mesh: MeshId,
    material: MaterialId,
    coat: Option<CoatId>,
    still: bool,
}

struct Case {
    name: String,
    scene: Scene,
    times: Vec<f32>,
}

struct Way {
    name: &'static str,
    near: bool,
    coats: bool,
    split: usize,
    still: bool,
}

const WAYS: [Way; 7] = [
    way("near", true),
    Way {
        coats: false,
        ..way("near without fibres", true)
    },
    Way {
        coats: false,
        still: true,
        ..way("near without fibres, skinned beforehand", true)
    },
    way("far", false),
    Way {
        coats: false,
        ..way("far without fibres", false)
    },
    Way {
        coats: false,
        still: true,
        ..way("far without fibres, skinned beforehand", false)
    },
    Way {
        coats: false,
        split: 8,
        ..way("far without fibres, in 8 times the draws", false)
    },
];

const fn way(name: &'static str, near: bool) -> Way {
    Way {
        name,
        near,
        coats: true,
        split: 1,
        still: false,
    }
}

fn bent(mesh: &SewnMesh, palette: &[Mat4]) -> Vec<Vertex> {
    let pairs = mesh.vertices.iter().zip(&mesh.skins);
    let own = pairs.map(|(vertex, skin)| {
        let sum = |own: &dyn Fn(&Mat4) -> Vec3| {
            let all = skin.joints.iter().zip(skin.weights);
            all.fold(Vec3::ZERO, |sum, (joint, weight)| {
                let bone = palette.get(usize::from(*joint));
                sum + bone.map_or(Vec3::ZERO, own) * weight
            })
        };
        let (at, normal) = (Vec3::from(vertex.at), Vec3::from(vertex.normal));
        Vertex {
            at: sum(&|bone| bone.transform_point3(at)).to_array(),
            normal: sum(&|bone| bone.transform_vector3(normal))
                .normalize_or(Vec3::Y)
                .to_array(),
            ..*vertex
        }
    });
    own.collect()
}

fn parts(
    stage: &mut Stage,
    fabrics: &mut Fabrics,
    toy: &Sewn,
    way: &Way,
    palette: &[Mat4],
) -> Vec<Part> {
    let device = &mut stage.gpu.device;
    let mut all = Vec::new();
    for mesh in toy.meshes(way.near) {
        let material = fabrics.of(device, mesh.fabric);
        let coat = mesh.coat.as_ref().filter(|_| way.coats);
        let coat = coat.map(|(coat, roots)| device.coat(coat, roots));
        let long = mesh.indices.len().div_ceil(3 * way.split) * 3;
        for share in mesh.indices.chunks(long.max(3)) {
            let id = if way.still {
                device.mesh(&bent(mesh, palette), share)
            } else {
                device.skinned_mesh(&mesh.vertices, &mesh.skins, share)
            };
            all.push(Part {
                mesh: id,
                material,
                coat,
                still: way.still,
            });
        }
    }
    all
}

fn places(range: Range<u8>) -> impl Iterator<Item = Instance> {
    range.map(|i| {
        let (x, z) = (f32::from(i % 6) - 2.5, f32::from(i / 6) - 0.5);
        let place = Vec3::new(x * 1.15 + z * 0.5, 0.0, z * 2.0);
        Instance::new(
            Mat4::from_translation(place) * Mat4::from_rotation_y(-x * 0.16),
            [1.0; 4],
        )
    })
}

type Cast = Vec<(Sewn, Vec<Mat4>)>;

fn cast(pose: &PlushRigPose) -> Cast {
    let outfits = outfits::all();
    let mut cast = Vec::new();
    for (i, (_, pattern)) in toys::all().into_iter().enumerate() {
        for step in [0, 2] {
            let wears = outfits.get((i + step) % outfits.len());
            let outfit = wears.map_or_default(|(_, outfit)| outfit.clone());
            let toy = Sewn::dressed(&pattern, &outfit);
            let palette = toy.palette(pose, &Look::default());
            cast.push((toy, palette));
        }
    }
    cast
}

fn empty(stage: &Stage) -> Scene {
    stage.scene(Vec3::new(0.0, 5.2, 11.0), Vec3::Y * 0.5, 0.42)
}

fn case(stage: &mut Stage, fabrics: &mut Fabrics, cast: &Cast, way: &Way) -> Case {
    let mut scene = empty(stage);
    let mut draws = 0;
    for ((toy, palette), at) in cast.iter().zip(places(0..12)) {
        for part in parts(stage, fabrics, toy, way, palette) {
            draws += 1;
            if part.still {
                scene.draw(part.mesh, part.material, &[at]);
            } else {
                scene.figure(Figure {
                    mesh: part.mesh,
                    material: part.material,
                    at,
                    palette: palette.clone(),
                    coat: part.coat,
                });
            }
        }
    }
    Case {
        name: format!("{} ({draws} meshes)", way.name),
        scene,
        times: Vec::new(),
    }
}

fn time(stage: &mut Stage, cases: &mut [Case]) -> Result<(), Failed> {
    for round in 0..40 {
        for case in &mut *cases {
            for _ in 0..3 {
                stage.gpu.render(&case.scene)?;
            }
            let stats = stage.gpu.render(&case.scene)?;
            case.times.push(stats.gpu_ms);
            if round == 0 {
                case.name = format!("{}, {} triangles", case.name, stats.triangles);
            }
        }
    }
    Ok(())
}

fn print_posing(cast: &Cast, pose: &PlushRigPose) {
    let look = Look::default();
    for (name, near) in [("near", true), ("far", false)] {
        let start = Instant::now();
        for _ in 0..100 {
            for (toy, _) in cast {
                let own = if near {
                    toy.palette(pose, &look)
                } else {
                    toy.far_palette(pose, &look)
                };
                std::hint::black_box(own);
            }
        }
        println!("posing 12 toys, {name}: {:.2?}", start.elapsed() / 100);
    }
}

pub(crate) fn costs(stage: &mut Stage, fabrics: &mut Fabrics) -> Result<(), Failed> {
    let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let cast = cast(&pose);
    let mut cases = vec![Case {
        name: "no toys".into(),
        scene: empty(stage),
        times: Vec::new(),
    }];
    for way in &WAYS {
        cases.push(case(stage, fabrics, &cast, way));
    }
    time(stage, &mut cases)?;
    print_posing(&cast, &pose);
    for case in &mut cases {
        case.times.sort_by(f32::total_cmp);
        let at = |i: usize| case.times.get(i).copied().unwrap_or_default();
        println!(
            "{}: best {:.2} ms, middle {:.2} ms",
            case.name,
            at(1),
            at(case.times.len() / 2)
        );
    }
    Ok(())
}
