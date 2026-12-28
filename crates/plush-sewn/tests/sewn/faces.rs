use loom_render::Vec3;
use plush_loom::{Expression, Face, Look, Portrait, Talk, portrait_pose};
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

const BEFORE: [(&str, [f32; 9]); 8] = [
    (
        "shaggy",
        [
            3.920, 11.135, 12.332, 5.412, 12.263, 6.558, 6.915, 13.393, 2.564,
        ],
    ),
    (
        "velvet",
        [
            3.166, 6.393, 7.330, 4.376, 7.511, 5.391, 4.108, 7.490, 2.089,
        ],
    ),
    (
        "knitted",
        [
            4.815, 11.324, 12.855, 6.296, 12.782, 8.203, 7.627, 13.488, 3.438,
        ],
    ),
    (
        "wide",
        [
            4.681, 17.486, 19.121, 5.704, 19.563, 9.384, 11.417, 22.604, 3.546,
        ],
    ),
    (
        "winged",
        [
            4.609, 11.247, 12.447, 6.119, 13.521, 7.872, 6.986, 13.459, 3.095,
        ],
    ),
    (
        "spiny",
        [
            4.074, 11.857, 13.002, 5.504, 13.253, 6.885, 7.362, 14.249, 2.703,
        ],
    ),
    (
        "person",
        [
            4.185, 9.549, 13.178, 5.666, 10.431, 7.254, 7.902, 11.122, 2.969,
        ],
    ),
    (
        "robot",
        [
            4.524, 8.950, 10.870, 6.049, 10.705, 7.821, 6.518, 10.526, 3.034,
        ],
    ),
];

fn stirred(toy: &Sewn, face: Face) -> f32 {
    let all = Solid::of(toy.meshes(true), |_| true);
    let [a, b] = [Face::default(), face].map(|face| {
        let look = Look { face, ..plain() };
        all.posed(&toy.palette(&idle(), &look))
    });
    let far = a.at.iter().zip(&b.at).map(|(a, b)| a.distance(*b));
    far.sum::<f32>() / toy.height()
}
#[test]
fn set_faces_and_talk_look_as_they_did_before_they_were_controls() {
    let told = |talk: Talk| talk.face(Face::default(), 0.5);
    let faces = [
        Expression::Focused.face(),
        Expression::Happy.face(),
        Expression::Alert.face(),
        Expression::Tired.face(),
        Expression::Strain.face(),
        Expression::Sleepy.face(),
        told(Talk::Plead),
        told(Talk::Laugh),
        told(Talk::Think),
    ];
    for ((name, pattern), (known, was)) in toys::all().into_iter().zip(BEFORE) {
        assert_eq!(name, known);
        let toy = Sewn::new(&pattern);
        for (face, was) in faces.into_iter().zip(was) {
            let now = stirred(&toy, face);
            let folded = matches!(name, "wide" | "robot") && face.smile.left < 0.0;
            let most = if folded { 0.012 } else { 0.002 };
            assert!((now / was - 1.0).abs() < most, "{name}: {now} not {was}");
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
