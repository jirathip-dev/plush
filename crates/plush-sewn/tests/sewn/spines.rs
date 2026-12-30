use plush_sewn::pattern::{Build, Spines};
use plush_sewn::{Fabric, Pattern, SewnMesh};

use super::body::everything;
use super::solid::Solid;
use crate::baked;

fn spiny(count: [u8; 2], round: f32) -> Pattern {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    Build::default().pattern(felt).spines(&Spines {
        length: 0.13,
        round,
        count,
        stuff: felt,
    })
}

fn sizes(pattern: &Pattern) -> [(usize, usize); 2] {
    let toy = baked::bare(pattern);
    [true, false].map(|near| {
        let meshes = toy.meshes(near);
        let body = Solid::of(meshes, |_| true).pieces();
        let all = meshes.iter().map(SewnMesh::triangles).sum();
        (all, body.first().map_or(0, |body| body.tris.len()))
    })
}

#[test]
fn many_spines_get_simpler_and_leave_the_body_as_it_is() {
    let bare = sizes(&spiny([0, 0], 0.046));
    for count in [[26, 18], [140, 70], [180, 90], [255, 255]] {
        for round in [0.046, 0.12] {
            let [(near, close), (far, away)] = sizes(&spiny(count, round));
            assert!(near <= 25_000, "{count:?} {round}: {near} close by");
            assert!(far <= 10_000, "{count:?} {round}: {far} far away");
            for ((all, body), (least, bare)) in [(near, close), (far, away)].into_iter().zip(bare) {
                assert!(body * 10 > bare * 9, "{count:?} {round}: {body} of {bare}");
                assert!(
                    all > least + 500,
                    "{count:?} {round}: {all} with spines, {least} bare"
                );
            }
        }
    }
}

#[test]
fn a_toy_with_many_spines_wearing_and_holding_everything_keeps_within_its_budget() {
    for count in [[140, 70], [255, 255]] {
        let toy = baked::dressed(&spiny(count, 0.046), &everything(0.0));
        let near: usize = toy.meshes(true).iter().map(SewnMesh::triangles).sum();
        assert!(near <= 25_000, "{count:?}: {near} close by");
    }
}
