use crate::sdf::{LightingInput, Vec3, aces_film, evaluate_plush_lighting};

use super::any_finite;

const MAX_RADIANCE: f32 = 256.0;

fn unit_power(base: f32, _exponent: f32) -> f32 {
    assert!(base >= 0.0 && base <= 1.0);
    let out: f32 = kani::any();
    kani::assume(out >= 0.0 && out <= 1.0);
    out
}

fn unit_film(radiance: f32) -> f32 {
    assert!(radiance >= 0.0 && radiance <= MAX_RADIANCE);
    any_finite(0.0, 1.0)
}

fn near_unit(_v: Vec3) -> Vec3 {
    let bound = 1.0 + 1e-5;
    Vec3::new(
        any_finite(-bound, bound),
        any_finite(-bound, bound),
        any_finite(-bound, bound),
    )
}

fn any_level() -> f32 {
    any_finite(0.0, 4.0)
}

fn any_share() -> f32 {
    any_finite(0.0, 1.0)
}

fn any_color() -> Vec3 {
    Vec3::new(any_level(), any_level(), any_level())
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::stub(f32::powf, unit_power)]
#[kani::stub(aces_film, unit_film)]
#[kani::stub(Vec3::normalize, near_unit)]
fn lighting_srgb_unit_interval() {
    let dir = Vec3::new(0.0, 0.0, 1.0);
    let lit = evaluate_plush_lighting(&LightingInput {
        normal: dir,
        light_dir: dir,
        view_dir: dir,
        albedo_linear: any_color(),
        key_color: any_color(),
        ambient_color: any_color(),
        rim_color: any_color(),
        wrap: any_share(),
        rim_strength: any_level(),
        fuzz: any_share(),
        ao: any_share(),
    });
    let unit = |c: f32| c >= 0.0 && c <= 1.0;
    assert!(unit(lit.srgb.x) && unit(lit.srgb.y) && unit(lit.srgb.z));
}

#[kani::proof]
#[kani::unwind(2)]
fn aces_film_unit_for_every_lit_radiance() {
    let y = aces_film(any_finite(0.0, MAX_RADIANCE));
    assert!(y >= 0.0 && y <= 1.0);
}
