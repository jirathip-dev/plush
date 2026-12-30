use loom_render::Vec3;
use plush_sewn::Fabric;
use plush_sewn::pattern::{Bone, Build, Form, Piece};

use super::solid::Solid;
use crate::baked;

#[test]
fn a_flat_loose_crest_is_baked_as_high_as_the_toy_says() {
    let (to, from, end) = (Vec3::new(0.0, 0.2, -0.1), 0.02, 0.02);
    let blue = Fabric::TIN.dyed([0.0, 0.0, 1.0]);
    for form in [Form::Pin { to, from, end }, Form::Bar { to, from, end }] {
        let crest = Piece::new(Bone::Head, Vec3::Y * 0.365, form)
            .turned(Vec3::X * 90.0)
            .flat(0.5)
            .loose(blue);
        let pattern = Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]));
        let pattern = pattern.with([crest]);
        let root = Vec3::from(pattern.rig.hips).y + Vec3::from(pattern.rig.head).y;
        let toy = baked::bare(&pattern);
        let told = [root + pattern.shape().head.top, toy.height()];
        for near in [true, false] {
            let own = Solid::dyed(toy.meshes(near), |colour| colour == [0, 0, 255, 255]);
            let (_, high) = own.box_of();
            for top in told {
                let over = top - high.y;
                assert!((-1e-5..5e-3).contains(&over), "{form:?} {near}: {over}");
            }
        }
    }
}
