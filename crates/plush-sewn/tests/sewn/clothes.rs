use loom_render::Skin;
use plush_sewn::toy::Fitting;
use plush_sewn::{Fabric, Outfit, Pattern};

use super::dents::beside;
use super::garments::{self, Marks, Worn};
use super::motions;
use super::solid::Solid;
use crate::baked;
use crate::toys;

const POKES: f32 = 0.025;
const SOLES: f32 = 0.11;
const SHOWS: f32 = 0.03;
const BARE: f32 = 0.09;
const SWINGS: f32 = 0.16;

fn shown(fitting: &Fitting, worn: &Worn, marks: &Marks) -> f32 {
    let bends = |skin: &Skin| {
        let pulls = skin.joints.iter().zip(skin.weights);
        let own = pulls.filter(|(joint, _)| worn.on.contains(&u16::from(**joint)));
        own.map(|(_, weight)| weight).sum::<f32>() > 0.6
    };
    let part = fitting.at_rest();
    let part = part.filter(|(p, skin, _)| bends(skin) && (worn.part)(marks, *p));
    let (mut all, mut bare) = (0_u16, 0_u16);
    for (_, _, covered) in part {
        all += 1;
        bare += u16::from(!covered);
    }
    assert!(all > 5, "{}: only {all} corners to cover", worn.name);
    f32::from(bare) / f32::from(all)
}

fn fits(name: &str, pattern: &Pattern) {
    let toy = baked::bare(pattern);
    let naked = Solid::of(toy.meshes(true), |_| true).pieces();
    let whole = naked.first().map_or(0, |body| body.tris.len());
    let marks = Marks::of(pattern, toy.eye_height());
    let mut seen = motions(pattern);
    seen.retain(|(motion, _)| {
        ["idle", "Cast", "Greet", "walk 0.7", "seat 0"].contains(&motion.as_str())
    });
    for worn in garments::all() {
        let wears = worn.name;
        let toy = baked::dressed(pattern, &Outfit::default().with(worn.garment));
        let cloth = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL);
        let body = Solid::of(toy.meshes(true), |fabric| fabric != Fabric::METAL);
        assert!(cloth.tris.len() > 100, "{name} {wears}");
        let left = body.pieces().iter().map(|piece| piece.tris.len()).max();
        assert!(
            !worn.hides || left < Some(whole - whole / 50),
            "{name} {wears} hides nothing"
        );
        let fitting = toy.fitting(0.03);
        let bare = shown(&fitting, &worn, &marks);
        assert!(bare < SHOWS, "{name} {wears}: {bare} of its part shows");
        let pokes = if wears == "boots" { SOLES } else { POKES };
        let swings = ["skirt", "cape", "coat"].contains(&wears);
        let most = if swings { SWINGS } else { BARE };
        for (motion, pose) in &seen {
            let fit = fitting.fit(pose);
            assert!(fit.covered > 0.0, "{name} {wears}: nothing to judge");
            assert!(
                fit.poking < pokes && fit.bare < most,
                "{name} {wears}, {motion}: {fit:?}"
            );
        }
    }
}

#[test]
fn every_garment_covers_its_part_of_every_body_and_no_body_pokes_through() {
    beside(toys::all(), |(name, pattern)| fits(name, &pattern));
}
