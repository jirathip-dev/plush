use loom_render::{Mat4, Vec3};
use plush_loom::{Control, Expression, Face, Gaze, Look, Sides};
use plushspec::PlushRigPose;

use super::acted::{CAST, apart, most, only};
use super::{idle, plain};

#[test]
fn both_eyes_look_at_a_point_wherever_the_toy_stands() {
    for toy in CAST.iter() {
        let tall = toy.sewn.height();
        let from = Vec3::Y * toy.sewn.eye_height();
        let shifts = |point: Vec3, place: Mat4| {
            let gaze = Gaze::at(place.transform_point3(from + point * tall), &place);
            let face = Face::default().looking(gaze);
            let (rest, now) = (toy.shows(Face::default()), toy.shows(face));
            [false, true].map(|right| {
                let own = |p: &Vec3| (p.x > 0.0) == right;
                let pairs = toy.face.at.iter().zip(rest.iter().zip(&now));
                let own = pairs.filter(|(p, _)| own(p)).map(|(_, (a, b))| *b - *a);
                own.sum::<Vec3>()
            })
        };
        let home = Mat4::IDENTITY;
        for (point, way) in [
            (Vec3::new(4.0, 0.0, 4.0), Vec3::X),
            (Vec3::new(-4.0, 0.0, 4.0), Vec3::NEG_X),
            (Vec3::new(0.0, 4.0, 4.0), Vec3::Y),
            (Vec3::new(0.0, -4.0, 4.0), Vec3::NEG_Y),
        ] {
            let away =
                Mat4::from_translation(Vec3::new(3.0, 1.0, -7.0)) * Mat4::from_rotation_y(2.0);
            let (own, other) = (shifts(point, home), shifts(point, away));
            for (shift, moved) in own.iter().zip(other) {
                assert!(shift.dot(way) > 0.0, "{} {point}: {shift}", toy.name);
                assert!(
                    shift.distance(moved) < 0.02 * shift.length(),
                    "{}",
                    toy.name
                );
            }
        }
        let [left, right] = shifts(Vec3::Z * 0.6, home);
        assert!(
            left.x > 0.0 && right.x < 0.0,
            "{}: eyes do not meet",
            toy.name
        );
    }
}

#[test]
fn eyes_look_ahead_and_not_at_each_other_as_a_point_passes_behind() {
    let upright = PlushRigPose {
        view: 0.0,
        ..PlushRigPose::default()
    };
    for toy in CAST.iter() {
        let tall = toy.sewn.height();
        let drawn = |face: Face| {
            let look = Look { face, ..plain() };
            toy.face.posed(&toy.sewn.palette(&upright, &look)).at
        };
        let shows = |x: f32, z: f32| {
            let at = Vec3::new(x * tall, toy.sewn.eye_height(), z * tall);
            drawn(Face::default().looking(Gaze { at, pull: 1.0 }))
        };
        let rest = drawn(Face::default());
        let turned = |x: f32, z: f32| most(&apart(&rest, &shows(x, z), tall));
        let far = [1.0, 2.0, 10.0, 200.0].map(|z| turned(0.0, -z));
        assert!(far.is_sorted_by(|a, b| a > b), "{}: {far:?}", toy.name);
        assert!(far[3] < 0.02 * turned(1.0, 1.0), "{}: {far:?}", toy.name);
        for z in [1.0, 2.0, 10.0, 200.0] {
            let (behind, ahead) = (turned(0.0, -z), turned(0.0, z));
            assert!(
                behind < 1.5 * ahead + 1e-5,
                "{} at {z}: {behind}, {ahead} from the front",
                toy.name
            );
            let mut was = shows(-2.0 * z, -z);
            for i in -39..=40_i16 {
                let now = shows(f32::from(i) * 0.05 * z, -z);
                let leap = most(&apart(&was, &now, tall));
                assert!(leap < 0.006, "{} leaps {leap} at {z}", toy.name);
                was = now;
            }
        }
    }
}

#[test]
fn eyes_lead_and_come_back_to_the_middle_as_the_head_follows() {
    for toy in CAST.iter() {
        let point = Vec3::new(1.2, 1.0, 2.0) * toy.sewn.height();
        let gaze = Gaze::at(point, &Mat4::IDENTITY);
        let aside = |follow: f32| {
            let pose = gaze.followed(&toy.pattern.rig, &idle(), follow);
            let at = |face: Face| {
                let look = Look { face, ..plain() };
                toy.face.posed(&toy.sewn.palette(&pose, &look)).at
            };
            let (rest, now) = (at(Face::default()), at(Face::default().looking(gaze)));
            most(&apart(&rest, &now, toy.sewn.height()))
        };
        let (led, followed) = (aside(0.0), aside(1.0));
        assert!(led > 0.004, "{}: {led}", toy.name);
        assert!(followed < 0.5 * led, "{}: {followed} of {led}", toy.name);
    }
}

#[test]
fn a_performance_never_leaps() {
    let moods = [
        Expression::Sad.face(),
        Expression::Surprised.face(),
        Expression::Angry.face(),
        only(Control::Smile, Sides::both(1.0)),
        only(Control::Raise, Sides::both(1.0)),
        only(Control::Blink, Sides::both(1.0)),
        Expression::Sad.face(),
    ];
    let steps = 60_u16;
    for toy in CAST.iter() {
        let mut was = toy.shows(moods[0]);
        let mut go = |face: Face, what: &str| {
            let now = toy.shows(face);
            let far = most(&apart(&was, &now, toy.sewn.height()));
            assert!(far < 0.006, "{} leaps {far} in {what}", toy.name);
            was = now;
        };
        for pair in moods.windows(2) {
            let [from, to] =
                [pair.first(), pair.last()].map(|face| face.copied().unwrap_or_default());
            for i in 0..=steps {
                let t = f32::from(i) / f32::from(steps);
                go(from.toward(to, t), "a mood");
            }
        }
        for i in 0..=4 * steps {
            let turn = f32::from(i) / f32::from(4 * steps) * std::f32::consts::TAU;
            let point = Vec3::new(turn.sin(), 1.2, turn.cos()) * toy.sewn.height();
            let pull = f32::from(i.min(steps)) / f32::from(steps);
            go(moods[0].looking(Gaze { at: point, pull }), "a look round");
        }
    }
}
