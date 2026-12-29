use super::*;
use crate::count::tests::any::config;
use crate::form::joints::BODY;
use proptest::prelude::*;

type Told = (Vec<Skin>, Vec<u32>, Vec<bool>, Vec<[usize; 3]>);

fn told() -> impl Strategy<Value = Told> {
    let joint = 0..u8::try_from(BODY).unwrap_or(u8::MAX);
    let skin = (
        prop::array::uniform4(joint),
        prop::array::uniform4(prop_oneof![Just(0.0_f32), 0.01_f32..1.0]),
    );
    let skin = skin.prop_map(|(joints, weights)| Skin { joints, weights });
    (3_usize..500).prop_flat_map(move |count| {
        (
            prop::collection::vec(skin.clone(), count),
            prop::collection::vec(0_u32..4, count),
            prop::collection::vec(any::<bool>(), count),
            prop::collection::vec(prop::array::uniform3(0..count), 1..300),
        )
    })
}

fn mesh((skins, parts, _, tris): &Told) -> SewnMesh {
    let vertex = |i: usize| Vertex {
        at: [float(i) * 0.01, float(i % 7) * 0.1, float(i % 11) * 0.1],
        normal: [0.0, 1.0, 0.0],
        uv: [float(i), 0.0],
        colour: [255; 4],
    };
    SewnMesh {
        vertices: (0..skins.len()).map(vertex).collect(),
        skins: skins.clone(),
        indices: tris.iter().flatten().map(|corner| index(*corner)).collect(),
        fur: vec![0.0; skins.len()],
        parts: parts.clone(),
        ..SewnMesh::default()
    }
}

fn pulled(cut: &Cut, skin: &Skin) -> Vec<(Option<Pull>, u32)> {
    let own = skin.joints.into_iter().zip(skin.weights);
    let own = own.filter(|(_, share)| *share > 0.0);
    own.map(|(joint, share)| (cut.pulls.get(usize::from(joint)).copied(), share.to_bits()))
        .collect()
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_cut_loses_no_triangle_and_no_pull_of_any_mesh(told in told(), grain in 0.01_f32..0.5) {
        let (mesh, moves) = (mesh(&told), &told.2);
        let own = Cloth { mesh: &mesh, grips: &[], moves };
        let cuts = own.cut(grain);
        prop_assert_eq!(cuts.is_empty(), !moves.contains(&true));
        if cuts.is_empty() {
            return Ok(());
        }
        let all = cuts.iter().flat_map(|cut| triangles(&cut.vertices, &cut.indices));
        let mut all: Vec<_> = all.collect();
        let mut whole = triangles(&mesh.vertices, &mesh.indices);
        all.sort();
        whole.sort();
        prop_assert!(all == whole, "other triangles");
        for cut in &cuts {
            prop_assert!(cut.joints() <= MOST, "{} joints", cut.joints());
            prop_assert_eq!(cut.vertices.len(), cut.skins.len());
            for (vertex, skin) in cut.vertices.iter().zip(&cut.skins) {
                let corner = index(crate::count::whole(vertex.uv[0], 500));
                let was = mesh.skins.get(slot(corner)).copied().unwrap_or_default();
                let shares = was.weights.into_iter().filter(|share| *share > 0.0);
                let alone = own.moves(corner);
                let shares = shares.map(|share| if alone { 1.0_f32 } else { share }.to_bits());
                let wanted = own.pulls(corner).into_iter().map(Some).zip(shares);
                prop_assert_eq!(pulled(cut, skin), wanted.collect::<Vec<_>>());
            }
        }
    }
}
