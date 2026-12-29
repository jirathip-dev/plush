use std::collections::BTreeSet;

use plush_loom::Look;
use plushspec::{PlushRigPose, SoftFrame, SoftMotion, SoftPlace};

use super::super::hull::Hull;
use super::*;
use crate::count::float;
use crate::pattern::Build;
use crate::stuff::Fabric;
use crate::toy::{Bent, Follower, Sewn};

#[cfg(not(target_family = "wasm"))]
mod property_cut;

const GRAIN: f32 = 0.08;

fn sewn(fabric: Fabric) -> Sewn {
    Sewn::new(&Build::default().pattern(fabric.dyed([0.5; 3])))
}

fn pushed(toy: &Sewn, near: bool) -> (Follower, Bent) {
    let all = (-20..=20).flat_map(|x| (0..30).flat_map(move |y| (1..15).map(move |z| [x, y, z])));
    let place = |on: [i32; 3]| {
        let [_, up, _] = on.map(|axis| f32::from(i16::try_from(axis).unwrap_or(0)));
        let by = [0.0, 0.0, -0.002 * up];
        SoftPlace { on, by }
    };
    let frame = SoftFrame {
        moved: all.map(place).collect(),
        ..SoftFrame::default()
    };
    let motion = SoftMotion {
        schema_version: 1,
        id: "pushed".into(),
        seconds: 0.04,
        grain: GRAIN,
        frames: vec![frame.clone()],
    };
    let follower = toy.follower(&motion, near);
    let pose = PlushRigPose::default();
    let bent = follower.bent(toy, &frame, &pose, &Look::default());
    (follower, bent)
}

type Bits = ([u32; 3], [u32; 3], [u32; 2], [u8; 4]);

fn bits(vertex: &Vertex) -> Bits {
    let (at, normal) = (vertex.at.map(f32::to_bits), vertex.normal.map(f32::to_bits));
    (at, normal, vertex.uv.map(f32::to_bits), vertex.colour)
}

fn corners(vertices: &[Vertex], tri: [u32; 3]) -> Vec<Bits> {
    let own = tri.iter().filter_map(|corner| vertices.get(slot(*corner)));
    own.map(bits).collect()
}

fn triangles(vertices: &[Vertex], indices: &[u32]) -> Vec<Vec<Bits>> {
    let (tris, _) = indices.as_chunks::<3>();
    tris.iter().map(|tri| corners(vertices, *tri)).collect()
}

type Grown = (Vec<Bits>, u32, [u32; 3], [u8; 4]);

fn grown(vertices: &[Vertex], coat: Option<&(Coat, Vec<Root>)>) -> Vec<Grown> {
    let roots = coat.into_iter().flat_map(|(_, roots)| roots);
    let own = roots.map(|root| {
        let [a, b] = root.share.map(f32::to_bits);
        let told = [a, b, root.length.to_bits()];
        (
            corners(vertices, root.corners),
            root.number,
            told,
            root.colour,
        )
    });
    own.collect()
}

#[test]
fn every_triangle_and_fibre_is_in_one_cut_as_it_was() {
    let mut seen = 0;
    for fabric in [Fabric::SHAGGY, Fabric::KNIT, Fabric::LAMBSWOOL] {
        let toy = sewn(fabric);
        for near in [true, false] {
            let (follower, bent) = pushed(&toy, near);
            let all = toy.meshes(near).iter().zip(&follower.cloths);
            for ((mesh, own), joints) in all.zip(&bent.cuts) {
                if own.cuts.is_empty() {
                    continue;
                }
                seen += 1;
                let cuts = own.cuts.iter();
                let cut = cuts
                    .clone()
                    .flat_map(|cut| triangles(&cut.vertices, &cut.indices));
                let (mut cut, mut whole) = (
                    cut.collect::<Vec<_>>(),
                    triangles(&mesh.vertices, &mesh.indices),
                );
                cut.sort();
                whole.sort();
                assert!(cut == whole, "{fabric:?}: other triangles");
                let coats = cuts
                    .clone()
                    .map(|cut| grown(&cut.vertices, cut.coat.as_ref()));
                let coats: Vec<Vec<Grown>> = coats.collect();
                let numbers = |own: &Vec<Grown>| own.is_sorted_by_key(|(_, number, ..)| *number);
                assert!(coats.iter().all(numbers), "{fabric:?}: out of order");
                let (mut cut, mut whole) = (
                    coats.into_iter().flatten().collect::<Vec<_>>(),
                    grown(&mesh.vertices, mesh.coat.as_ref()),
                );
                cut.sort();
                whole.sort();
                assert!(cut == whole, "{fabric:?}: other fibres");
                for (cut, joints) in cuts.zip(joints) {
                    assert_eq!(cut.joints() + ANCHORS, joints.len());
                    assert!(joints.len() <= 256);
                }
            }
        }
    }
    assert!(seen > 6, "only {seen} meshes were cut");
}

#[test]
fn cuts_bend_as_the_whole_mesh_is_told_to() {
    let toy = sewn(Fabric::KNIT);
    for near in [true, false] {
        let (follower, bent) = pushed(&toy, near);
        let mut moved = 0;
        for (i, mesh) in toy.meshes(near).iter().enumerate() {
            let whole = follower.skin(i, mesh, &bent);
            let place = |at: [f32; 3]| at.map(|x| cell((x * 1e4).round()));
            let known = mesh.vertices.iter().zip(&whole);
            let known: BTreeSet<_> = known
                .flat_map(|(rest, now)| {
                    let near = (-1..=1).flat_map(|x| (-1..=1).map(move |y| [x, y]));
                    near.flat_map(|[x, y]| (-1..=1).map(move |z| [x, y, z]))
                        .map(|off| {
                            let own = place(now.at).into_iter().zip(off);
                            (bits(rest), own.map(|(a, b)| a + b).collect::<Vec<_>>())
                        })
                })
                .collect();
            let own = follower.cloths.get(i).zip(bent.cuts.get(i));
            let cuts = own
                .into_iter()
                .flat_map(|(own, all)| own.cuts.iter().zip(all));
            for (cut, joints) in cuts {
                for (vertex, skin) in cut.vertices.iter().zip(&cut.skins) {
                    let own = |joint: u8| joints.get(usize::from(joint)).copied();
                    let motion =
                        super::super::dent::bent(skin, |joint| own(joint).unwrap_or_default());
                    let now = motion.transform_point3(vertex.at.into()).to_array();
                    let told = (bits(vertex), place(now).to_vec());
                    assert!(known.contains(&told), "{:?} went to {now:?}", vertex.at);
                    moved += usize::from(Vec3::from(now) != Vec3::from(vertex.at));
                }
            }
        }
        assert!(moved > 500, "{moved}");
    }
}

#[test]
fn a_cut_seems_as_large_and_as_near_as_the_whole_mesh() {
    let toy = sewn(Fabric::SHAGGY);
    let (follower, bent) = pushed(&toy, true);
    let size = |all: &[Mat4]| {
        let each = all.iter().map(|joint| joint.determinant().abs().cbrt());
        each.sum::<f32>() / float(all.len())
    };
    let meshes = toy.meshes(true).iter().zip(&follower.cloths);
    for ((mesh, own), all) in meshes.zip(&bent.cuts) {
        let used: BTreeSet<u8> = mesh
            .skins
            .iter()
            .flat_map(|skin| skin.joints.into_iter().zip(skin.weights))
            .filter(|(_, share)| *share > 0.0)
            .map(|(joint, _)| joint)
            .collect();
        let whole = used
            .iter()
            .filter_map(|joint| bent.palette.get(usize::from(*joint)));
        let whole = size(&whole.copied().collect::<Vec<_>>());
        for (cut, joints) in own.cuts.iter().zip(all) {
            assert!((size(joints) - whole).abs() < 1e-4, "{whole}");
            let Some([low, .., high]) = joints.last_chunk::<ANCHORS>() else {
                unreachable!("anchors")
            };
            let [low, high] = [low, high].map(|joint| joint.w_axis.truncate());
            for (vertex, skin) in cut.vertices.iter().zip(&cut.skins) {
                let own = |joint: u8| joints.get(usize::from(joint)).copied();
                let motion = super::super::dent::bent(skin, |joint| own(joint).unwrap_or_default());
                let at = motion.transform_point3(vertex.at.into());
                let within = at.cmpge(low - 0.06).all() && at.cmple(high + 0.06).all();
                assert!(within, "{at} is not from {low} to {high}");
            }
        }
        let still = Hull::new(mesh).anchors(&bent.palette, &[]);
        let first = all.first().and_then(|joints| joints.last());
        assert_eq!(
            first.map(|own| own.w_axis),
            still.last().map(|own| own.w_axis)
        );
    }
}
