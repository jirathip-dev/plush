use loom_render::Vec3;
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Sewn, Stuff};

use super::solid::Solid;
use super::{idle, plain};
use crate::toys;

pub type Cut = fn(Stuff) -> Garment;

const INNER: f32 = 0.08;

const RINGS: u16 = 14;
const SPOKES: u16 = 24;

fn first_met(outer: &Solid, inner: &Solid) -> (u16, u16) {
    let (low, high) = outer.box_of();
    let middle = (low + high) * 0.5;
    let far = (high - low).length();
    let (mut met, mut wrong) = (0_u16, 0_u16);
    for ring in 0..RINGS {
        let up = (f32::from(ring) + 0.5) / f32::from(RINGS);
        for spoke in 0..SPOKES {
            let turn = (f32::from(spoke) + 0.5) / f32::from(SPOKES) * std::f32::consts::TAU;
            let along = Vec3::new(-turn.sin(), 0.0, -turn.cos());
            let from = middle.with_y(low.y + (high.y - low.y) * up) - along * far;
            let near = |solid: &Solid| {
                let on = solid.crossings(from, along).filter(|on| *on < far);
                on.fold(f32::MAX, f32::min)
            };
            let own = near(outer);
            if own < f32::MAX {
                met += 1;
                wrong += u16::from(near(inner) < own);
            }
        }
    }
    (met, wrong)
}

/// Garments worn one over the other: a name, the inner cut and the outer.
pub fn pairs() -> Vec<(&'static str, Cut, Cut)> {
    vec![
        ("coat, breastplate", Garment::coat, Garment::breastplate),
        ("hood, breastplate", Garment::hood, Garment::breastplate),
        ("robe, breastplate", Garment::robe, Garment::breastplate),
        ("tunic, breastplate", Garment::tunic, Garment::breastplate),
        ("hood, helm", Garment::hood, Garment::helm),
        ("hood, coat", Garment::hood, Garment::coat),
        ("tunic, coat", Garment::tunic, Garment::coat),
        ("coat, hood", Garment::coat, Garment::hood),
        ("coat, belt", Garment::coat, Garment::belt),
        ("trousers, boots", Garment::trousers, Garment::boots),
    ]
}

fn dressed(pattern: &Pattern, inner: Cut, outer: Cut) -> [Solid; 2] {
    let [under, over] = [Fabric::CLOTH, Fabric::METAL].map(|fabric| fabric.dyed([0.5; 3]));
    let outfit = Outfit::default().with(inner(under)).with(outer(over));
    let toy = Sewn::dressed(pattern, &outfit);
    [Fabric::CLOTH, Fabric::METAL].map(|own| Solid::of(toy.meshes(true), |fabric| fabric == own))
}

#[test]
fn a_later_garment_lies_over_an_earlier_one_stiff_or_soft() {
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            scope.spawn(move || {
                for (wears, inner, outer) in pairs() {
                    let [inner, outer] = dressed(&pattern, inner, outer);
                    let (met, wrong) = first_met(&outer, &inner);
                    let share = f32::from(wrong) / f32::from(met.max(1));
                    assert!(met > 50 && !inner.tris.is_empty(), "{name} {wears}: {met}");
                    assert!(share < INNER, "{name} {wears}: {share} inside out");
                }
            });
        }
    });
}

fn lowest(pattern: &Pattern, outfit: &Outfit) -> f32 {
    let toy = Sewn::dressed(pattern, outfit);
    let palette = toy.palette(&idle(), &plain());
    assert!(palette.len() <= 256, "{} joints", palette.len());
    assert_eq!(toy.unhung(), []);
    let cape = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL);
    cape.posed(&palette).box_of().0.y / toy.height()
}

#[test]
fn a_cape_hangs_as_low_over_a_full_outfit_as_alone() {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let cape = Garment::cape(Fabric::METAL.dyed([0.5; 3]));
    let full = [Garment::tunic, Garment::skirt, Garment::coat].map(|cut| cut(felt));
    let full = full.into_iter().fold(Outfit::default(), Outfit::with);
    for (name, pattern) in toys::all() {
        let alone = lowest(&pattern, &Outfit::default().with(cape));
        let over = lowest(&pattern, &full.clone().with(cape));
        assert!((alone - over).abs() < 0.03, "{name}: {alone} alone, {over}");
    }
}

#[test]
fn a_toy_names_the_garments_it_has_no_joints_to_hang() {
    let Some((_, pattern)) = toys::all().pop() else {
        return;
    };
    let skirt = |i: u8| {
        let own = Garment::skirt(Fabric::FELT.dyed([0.5; 3]));
        own.long(f32::from(i) * 0.05)
    };
    let many = (1..=11).map(skirt).fold(Outfit::default(), Outfit::with);
    let toy = Sewn::dressed(&pattern, &many);
    assert_eq!(toy.unhung(), [skirt(1), skirt(2)]);
    assert!(toy.palette(&idle(), &plain()).len() <= 256);
}
