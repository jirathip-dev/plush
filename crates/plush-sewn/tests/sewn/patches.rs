use loom_render::{Mat4, Touchable, Vec3};
use plush_sewn::pattern::{Bone, Build, Piece, Snout};
use plush_sewn::{Fabric, Garment, Outfit, Place, Probe, Surface};

use super::places::{at_rest, plush};
use super::{idle, plain};
use crate::baked;

#[test]
fn a_host_names_its_own_patch_on_a_shoe_and_on_a_sewn_on_piece() {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let button = Vec3::new(0.12, 0.10, 0.28);
    let pattern = plush(&Build::default(), Snout::default(), 0.21, 0.13);
    let pattern =
        pattern
            .with([Piece::ball(Bone::Hips, button, Vec3::splat(0.08))
                .loose(Fabric::TIN.dyed([0.2; 3]))]);
    let toy = baked::dressed(&pattern, &Outfit::default().with(Garment::boots(felt)));
    let toe = Probe::new(Bone::Foot, Vec3::ZERO, Vec3::Z);
    for near in [true, false] {
        let surface = toy.surface(near);
        let surface = surface
            .marked("left toe", toe.left())
            .marked("button", Probe::new(Bone::Hips, button, Vec3::Z))
            .marked("nowhere", Probe::new(Bone::Foot, Vec3::Y * 9.0, Vec3::Y))
            .marked("broken", Probe::new(Bone::Foot, Vec3::NAN, Vec3::Y));
        let gone = ["nowhere", "broken"].map(|name| surface.named(name));
        assert_eq!(gone, [None, None]);
        let (at, sole) = (
            at_rest(&surface, "left toe"),
            at_rest(&surface, Place::LeftSole),
        );
        assert!(at.z > sole.z + 0.03 && at.x < 0.0, "{at} {sole}");
        let front = Vec3::from(pattern.rig.hips) + button + Vec3::Z * 0.04;
        let off = at_rest(&surface, "button").distance(front);
        let most = if near { 0.002 } else { 0.007 };
        assert!(off < most, "near={near}: {off} off the button");

        let patch = surface.around("left toe", 0.06);
        assert!(surface.around("nowhere", 1.0).is_none());
        let Some(patch) = patch else {
            unreachable!("no toe near={near}")
        };
        assert_eq!(patch.named("left toe"), surface.named("left toe"));
        assert_eq!(patch.named(Place::Nose.name()), None);
        let mut palette = toy.palette(&idle(), &plain());
        let host = Mat4::from_translation(Vec3::Y * 0.5) * Mat4::from_rotation_y(0.4);
        let before = spots(&patch, &surface, &palette);
        for joint in &mut palette {
            *joint = host * *joint;
        }
        let after = spots(&patch, &surface, &palette);
        for (was, now) in before.iter().zip(&after) {
            let off = host.transform_point3(*was).distance(*now);
            assert!(off < 1e-5, "the host's own change is lost by {off}");
        }
        assert_eq!(after[0], after[1], "the patch bends as the whole does");
    }
}

fn spots(patch: &Touchable, whole: &Surface, palette: &[Mat4]) -> [Vec3; 2] {
    let spot = whole.named("left toe");
    [patch, &whole.touchable()].map(|thing| {
        let posed = thing.pose(Mat4::IDENTITY, palette);
        let at = spot.and_then(|spot| posed?.at(spot));
        at.map_or(Vec3::NAN, |spot| spot.at)
    })
}
