use plush_sewn::Sewn;

use super::dents::beside;
use super::solid::Solid;
use super::{motions, plain};
use crate::baked;
use crate::{outfits, toys};

const FLIPS: f32 = 0.055;
const STRETCH: f32 = 6.5;

#[test]
fn a_body_bends_through_every_motion_without_tearing() {
    for (name, pattern) in toys::all() {
        let toy = baked::bare(&pattern);
        let body = Solid::of(toy.meshes(true), |_| true).pieces();
        let body = body.first().cloned().unwrap_or_default();
        let (flips, stretch) = worst(name, &toy, &body, &motions(&pattern));
        assert!(flips < FLIPS, "{name}: {flips} of the triangles flip");
        assert!(stretch < STRETCH, "{name}: edges stretch {stretch}");
    }
}

#[test]
fn clothes_hang_through_every_motion_without_tearing() {
    let worn = outfits::all();
    beside(
        toys::all().into_iter().enumerate(),
        |(i, (name, pattern))| {
            for (wears, outfit) in worn.iter().cycle().skip(i).take(2) {
                let toy = baked::dressed(&pattern, outfit);
                let all = Solid::of(toy.meshes(false), |_| true);
                let (flips, stretch) =
                    worst(&format!("{name} {wears}"), &toy, &all, &motions(&pattern));
                assert!(
                    flips < FLIPS,
                    "{name} {wears}: {flips} of the triangles flip"
                );
                assert!(stretch < STRETCH, "{name} {wears}: edges stretch {stretch}");
            }
        },
    );
}

fn worst(
    name: &str,
    toy: &Sewn,
    solid: &Solid,
    motions: &[(String, plushspec::PlushRigPose)],
) -> (f32, f32) {
    let mut most = (0.0_f32, 0.0_f32);
    for (motion, pose) in motions {
        let palette = toy.palette(pose, &plain());
        assert!(
            palette.iter().all(loom_render::Mat4::is_finite),
            "{name} {motion}"
        );
        let (flips, stretch) = solid.torn(&solid.posed(&palette), &solid.motions(&palette));
        most = (most.0.max(flips), most.1.max(stretch));
    }
    most
}
