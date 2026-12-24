use loom_render::Vec3;
use plush_sewn::pattern::{Build, Wings};
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Sewn};

use super::garments;
use super::solid::Solid;
use crate::toys;

const LEFT: f32 = 0.4;

/// How far the sides of the boxes round two solids lie apart, at most.
pub fn apart(near: &Solid, far: &Solid) -> f32 {
    let ((low, high), (far_low, far_high)) = (near.box_of(), far.box_of());
    let off = (low - far_low).abs().max((high - far_high).abs());
    off.max_element()
}

fn largest(toy: &Sewn, near: bool, keep: impl Fn(Fabric) -> bool) -> Solid {
    let pieces = Solid::of(toy.meshes(near), keep).pieces();
    pieces.into_iter().next().unwrap_or_default()
}

fn limbs(build: Build, [arm, leg]: [f32; 2]) -> Build {
    Build {
        arm: [build.arm[0], arm, arm],
        leg: [build.leg[0], leg, leg],
        ..build
    }
}

/// Bodies on limbs far thinner than a cell of the far mesh, from the usual size to a giant's.
pub fn builds() -> Vec<(&'static str, Pattern)> {
    let usual = Build::default();
    let tall = Build {
        head: Vec3::splat(0.8),
        torso: Vec3::new(0.8, 1.2, 0.6),
        arm: [0.8, 0.07, 0.07],
        leg: [0.8, 0.09, 0.09],
        ..usual
    };
    let giant = Build {
        head: Vec3::splat(3.0),
        torso: Vec3::new(3.0, 4.0, 2.6),
        arm: [2.5, 0.02, 0.02],
        leg: [2.0, 0.02, 0.02],
        foot: Vec3::splat(0.05),
        ..usual
    };
    let builds = [
        ("slim", limbs(usual, [0.045; 2])),
        ("slimmer", limbs(usual, [0.03; 2])),
        ("slimmest", limbs(usual, [0.02; 2])),
        ("tall", tall),
        ("tall and slimmest", limbs(tall, [0.02; 2])),
        ("giant", giant),
    ];
    let felt = Fabric::FELT.dyed([0.5; 3]);
    builds
        .map(|(name, build)| (name, build.pattern(felt)))
        .to_vec()
}

#[test]
fn sleeves_and_trouser_legs_stay_whole_on_thin_limbs() {
    let cuts = [
        Garment::tunic(Fabric::METAL.dyed([0.5; 3])).sleeved(1.0),
        Garment::trousers(Fabric::METAL.dyed([0.5; 3])),
    ];
    for (name, pattern) in builds() {
        for (wears, cut) in ["tunic", "trousers"].iter().zip(cuts) {
            let toy = Sewn::dressed(&pattern, &Outfit::default().with(cut));
            let own = |near| largest(&toy, near, |fabric| fabric == Fabric::METAL);
            let (near, far) = (own(true), own(false));
            assert!(near.box_of().0.cmplt(Vec3::MAX).all(), "{name} {wears}");
            let off = apart(&near, &far) / toy.height();
            assert!(off < 0.06, "{name} {wears}: {off} apart");
        }
    }
}

fn area(cloth: &Solid) -> f32 {
    let tris = cloth.tris.iter().map(|tri| cloth.corners(tri));
    tris.map(|[a, b, c]| (b - a).cross(c - a).length() * 0.5)
        .sum()
}

#[test]
fn no_garment_goes_missing_far_away() {
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all().into_iter().chain(builds()) {
            scope.spawn(move || {
                for worn in garments::all() {
                    let toy = Sewn::dressed(&pattern, &Outfit::default().with(worn.garment));
                    let [near, far] = [true, false]
                        .map(|near| area(&Solid::of(toy.meshes(near), |own| own == Fabric::METAL)));
                    let share = far / near;
                    assert!(share > LEFT, "{name} {}: {share} is left", worn.name);
                }
            });
        }
    });
}

#[test]
fn a_small_toy_on_very_long_limbs_keeps_its_close_body() {
    let usual = Build::default();
    let small = Build {
        head: usual.head * 0.33,
        torso: usual.torso * 0.33,
        arm: usual.arm.map(|size| size * 0.33),
        leg: usual.leg.map(|size| size * 0.33),
        foot: usual.foot * 0.33,
        ..usual
    };
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let arms = Build {
        arm: [5.0, 0.035, 0.035],
        ..small
    };
    let wings = small.pattern(felt).wings(&Wings {
        span: 5.0,
        chord: 0.5,
        thick: 0.05,
        feathers: 3,
        stuff: felt,
    });
    std::thread::scope(|scope| {
        for (name, pattern) in [("arms", arms.pattern(felt)), ("wings", wings)] {
            scope.spawn(move || {
                let toy = Sewn::new(&pattern);
                let [near, far] = [true, false].map(|near| largest(&toy, near, |_| true));
                assert!(near.tris.len() > 4_000, "{name}: {}", near.tris.len());
                let (low, high) = near.box_of();
                assert!(high.x - low.x > 7.0, "{name}: from {low} to {high}");
                let off = apart(&near, &far);
                assert!(off < 0.1, "{name}: {off} apart");
            });
        }
    });
}
