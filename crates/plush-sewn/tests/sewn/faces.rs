use loom_render::Vec3;
use plush_loom::{Expression, Look, Portrait, portrait_pose};
use plush_sewn::Sewn;

use super::solid::Solid;
use super::{idle, plain};
use crate::toys;

fn moved(toy: &Sewn, from: Expression, to: Expression) -> f32 {
    let all = Solid::of(toy.meshes(true), |_| true);
    let [a, b] = [from, to].map(|kind| {
        let look = Look {
            face: kind.face(),
            ..plain()
        };
        all.posed(&toy.palette(&idle(), &look))
    });
    let far = a.at.iter().zip(&b.at).map(|(a, b)| a.distance(*b));
    far.fold(0.0, f32::max)
}

#[test]
fn a_face_shows_each_expression_and_stays_still_otherwise() {
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        assert!(moved(&toy, Expression::Happy, Expression::Happy) < 1e-6);
        for kind in [Expression::Happy, Expression::Focused, Expression::Sleepy] {
            let far = moved(&toy, Expression::Neutral, kind) / toy.height();
            assert!((0.004..0.2).contains(&far), "{name} {kind:?}: {far}");
        }
    }
}

#[test]
fn a_portrait_holds_the_head_and_a_hosts_hat_fits_it() {
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        let pose = portrait_pose(Expression::Happy);
        let shape = pattern.shape();
        let portrait = Portrait::of(&shape, &pose, 0.5, 1.0);
        let palette = toy.palette(&pose, &plain());
        let body = Solid::of(toy.meshes(false), |_| true).posed(&palette);
        let ahead = (portrait.target - portrait.eye).normalize_or(Vec3::Z);
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(ahead);
        let sockets = toy.sockets(&pose);
        let brow = sockets.head.transform_point3(Vec3::ZERO).y - 0.3 * shape.head.skull.y;
        for p in body.at.iter().filter(|p| p.y > brow) {
            let to = *p - portrait.eye;
            let deep = to.dot(ahead) * 0.25_f32.tan();
            let off = to.dot(right).abs().max(to.dot(up).abs()) / deep;
            assert!(off < 1.0, "{name}: {p} is out of the picture by {off}");
        }
        let wide = sockets.head.transform_vector3(Vec3::X).length();
        assert!((wide - shape.head.skull.x).abs() < 1e-3, "{name}: {wide}");
    }
}
