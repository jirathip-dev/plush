use loom_render::Vec3;
use plush_sewn::pattern::{Bone, Hair, Piece};
use plush_sewn::{Fabric, Pattern, Sewn, dye};

use crate::toys;

pub const HEAD: Vec3 = Vec3::new(0.60, 0.56, 0.55);

pub fn person(hair: Hair) -> Pattern {
    let mut all = toys::all().into_iter();
    let found = all.find(|(name, _)| *name == "person");
    let plain = || plush_sewn::pattern::Build::default().pattern(plain());
    found
        .map_or_else(plain, |(_, pattern)| pattern)
        .haired(hair)
}

fn plain() -> plush_sewn::Stuff {
    Fabric::VINYL.dyed(dye(0x0033_66aa))
}

fn hair_of(toy: &Sewn, near: bool) -> Vec<Vec3> {
    let blue = |c: &[u8; 4]| c[2] > c[0].saturating_add(20);
    let meshes = toy.meshes(near).iter().flat_map(|mesh| &mesh.vertices);
    meshes
        .filter(|v| blue(&v.colour))
        .map(|v| Vec3::from(v.at))
        .collect()
}

#[test]
fn hair_covers_the_crown_and_leaves_the_face_free() {
    for hair in [
        Hair::short(plain()),
        Hair::bob(plain()),
        Hair::swept(plain()),
    ] {
        let toy = Sewn::new(&person(hair));
        for near in [true, false] {
            let hair = hair_of(&toy, near);
            let eye = toy.eye_height();
            assert!(hair.len() > 60, "{near}: {}", hair.len());
            assert!(hair.iter().any(|p| p.y > toy.height() - 0.05));
            let before = |p: &&Vec3| p.z > 0.2 && p.x.abs() < 0.18 && p.y < eye + 0.04;
            let over = hair.iter().filter(before).count();
            assert_eq!(over, 0, "{near}: hair over the face");
        }
    }
}

#[test]
fn a_bun_and_a_tail_stand_out_behind() {
    let back = |hair: Hair| {
        let toy = Sewn::new(&person(hair));
        hair_of(&toy, true).iter().fold(0.0_f32, |z, p| z.min(p.z))
    };
    let own = back(Hair::swept(plain()));
    assert!(back(Hair::swept(plain()).bun(HEAD, 0.26)) < own - 0.06);
    assert!(back(Hair::swept(plain()).tail(HEAD, 0.42)) < own - 0.10);
}

#[test]
fn broken_hair_is_still_finite() {
    let lost = Piece::ball(
        Bone::Head,
        Vec3::splat(f32::NAN),
        Vec3::splat(f32::INFINITY),
    );
    let hair = Hair {
        thick: f32::NAN,
        line: f32::INFINITY,
        part: [f32::NAN, f32::NEG_INFINITY],
        ..Hair::short(plain()).with([lost])
    };
    let toy = Sewn::new(&person(hair));
    let all = toy.meshes(true).iter().flat_map(|mesh| &mesh.vertices);
    assert!(all.into_iter().all(|v| Vec3::from(v.at).is_finite()));
}
