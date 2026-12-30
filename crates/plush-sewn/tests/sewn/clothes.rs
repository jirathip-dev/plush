use loom_render::{Skin, Vec3};
use plush_sewn::{Fabric, Outfit, Pattern};

use super::dents::beside;
use super::garments::{self, Marks, Worn};
use super::near::Near;
use super::solid::Solid;
use super::{motions, plain};
use crate::baked;
use crate::toys;

const POKES: f32 = 0.075;
const SHOWS: f32 = 0.03;

fn poking(body: &Solid, cloth: &Solid, most: f32) -> f32 {
    let near = Near::of(cloth);
    let pokes = |(p, normal): &(&Vec3, Vec3)| {
        near.any(**p, |[a, b, c]| {
            let out = (*b - *a).cross(*c - *a);
            if out.dot(*normal) < 0.0 {
                return false;
            }
            let out = out.normalize_or(Vec3::Y);
            let ahead = (**p - *a).dot(out);
            let over = [(a, b), (b, c), (c, a)]
                .iter()
                .all(|(from, to)| (**to - **from).cross(**p - **from).dot(out) >= 0.0);
            over && ahead > most && ahead < most * 5.0 && out.dot(*normal) > 0.5
        })
    };
    let count = body.at.iter().zip(body.normals()).filter(pokes).count();
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
        / f32::from(u16::try_from(body.at.len()).unwrap_or(u16::MAX))
}

fn shown(body: &Solid, cloth: &Solid, worn: &Worn, marks: &Marks, tall: f32) -> f32 {
    let bends = |skin: &Skin| {
        let pulls = skin.joints.iter().zip(skin.weights);
        let own = pulls.filter(|(joint, _)| worn.on.contains(&u16::from(**joint)));
        own.map(|(_, weight)| weight).sum::<f32>() > 0.6
    };
    let skin = body.at.iter().zip(body.normals()).zip(&body.skins);
    let part =
        skin.filter(|((p, out), skin)| out.y > -0.7 && bends(skin) && (worn.part)(marks, **p));
    let (mut all, mut bare) = (0_u16, 0_u16);
    for ((p, out), _) in part {
        all += 1;
        let sight = out.with_y(out.y.max(0.0)).normalize_or(Vec3::Y);
        let from = *p - sight * 0.012 * tall;
        let over = cloth
            .crossings(from, sight)
            .any(|on| on > 0.0 && on < 0.4 * tall);
        bare += u16::from(!over);
    }
    assert!(all > 5, "{}: only {all} corners to cover", worn.name);
    f32::from(bare) / f32::from(all)
}

fn fits(name: &str, pattern: &Pattern) {
    let toy = baked::bare(pattern);
    let naked = Solid::of(toy.meshes(true), |_| true).pieces();
    let naked = naked.into_iter().next().unwrap_or_default();
    let whole = naked.tris.len();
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
        let bare = shown(&naked, &cloth, &worn, &marks, toy.height());
        assert!(bare < SHOWS, "{name} {wears}: {bare} of its part shows");
        let mut worst = 0.0_f32;
        for (_, pose) in &seen {
            let palette = toy.palette(pose, &plain());
            let share = poking(
                &body.posed(&palette),
                &cloth.posed(&palette),
                0.012 * toy.height(),
            );
            worst = worst.max(share);
        }
        assert!(worst < POKES, "{name} {wears}: {worst} pokes through");
    }
}

#[test]
fn every_garment_covers_its_part_of_every_body_and_no_body_pokes_through() {
    beside(toys::all(), |(name, pattern)| fits(name, &pattern));
}
