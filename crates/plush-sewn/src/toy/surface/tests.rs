use super::*;
use crate::pattern::Build;
use crate::stuff::Fabric;

#[test]
fn fibres_count_from_the_height_that_loom_grows_them() {
    let whole = Sewn::new(&Build::default().pattern(Fabric::SHAGGY.dyed([0.5; 3])));
    let whole = whole.surface(true);
    let coat = whole.fibres.as_ref().map(|(coat, _)| coat);
    let grown = |tall: f32| {
        let mask = vec![tall; whole.vertices.len()];
        coat.map(|coat| coat.roots(&whole.vertices, &whole.indices, &mask).len())
    };
    assert!(grown(GROWS) > Some(0));
    assert_eq!(grown(GROWS.next_down()), Some(0));
}

#[test]
fn what_moves_apart_never_shares_a_place() {
    let toy = Sewn::new(&Build::default().pattern(Fabric::VELVET.dyed([0.5; 3])));
    let shared = |vertices: &[Vertex], skins: &[Skin]| {
        let mut known = BTreeMap::new();
        let all = vertices.iter().zip(skins);
        all.filter(|(vertex, skin)| {
            let own = known.entry(vertex.at.map(f32::to_bits)).or_insert(**skin);
            own != *skin
        })
        .count()
    };
    let drawn = toy.meshes(true).iter();
    let lids: usize = drawn.map(|mesh| shared(&mesh.vertices, &mesh.skins)).sum();
    assert!(lids > 0, "no lids meet, so this looks at nothing");
    let whole = toy.surface(true);
    assert_eq!(shared(&whole.vertices, &whole.skins), 0);
    let drawn = toy.meshes(true).iter().flat_map(|mesh| &mesh.vertices);
    for (own, drawn) in whole.vertices.iter().zip(drawn) {
        let off = Vec3::from(own.at).distance(Vec3::from(drawn.at));
        assert!(off < 1e-6, "{off} off the drawn skin");
    }
}
