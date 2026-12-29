use std::f64::consts::PI;

use plushspec::SoftPlace;

use super::*;

const NEAR: [f64; 10] = [0.0, 1e-9, 1e-7, 1e-6, 1e-5, 5e-4, 1e-3, 1e-2, 0.1, 1.0];

fn ways() -> Vec<Vec3> {
    let on = [-1.0, 0.0, 0.3, 1.0];
    let all = on.map(|x| on.map(|y| on.map(|z| Vec3::new(x, y, z))));
    let all = all.as_flattened().as_flattened().iter();
    all.filter_map(|way| way.try_normalize()).collect()
}

fn rigid(turn: Mat4) -> bool {
    let own = [Vec3::X, Vec3::Y, Vec3::Z].map(|way| turn.transform_vector3(way));
    let [x, y, z] = own;
    let square = [x.dot(y), y.dot(z), z.dot(x)];
    own.iter().all(|own| (own.length() - 1.0).abs() < 1e-6)
        && square.iter().all(|off| off.abs() < 1e-6)
        && x.cross(y).dot(z) > 0.9
        && turn.w_axis == Mat4::IDENTITY.w_axis
}

#[test]
fn a_turn_is_rigid_and_ends_where_it_should_however_near_to_a_half_one() {
    for from in ways() {
        for axis in ways() {
            let Some(aside) = axis.cross(from).try_normalize() else {
                continue;
            };
            for near in NEAR {
                for angle in [near, PI - near, PI + near] {
                    let (sin, cos) = angle.sin_cos();
                    let to = from.as_dvec3() * cos + aside.as_dvec3() * sin;
                    let to = to.as_vec3();
                    let turn = turned(from, to);
                    assert!(rigid(turn), "{from} by {angle}: {turn}");
                    let off = turn.transform_vector3(from).distance(to);
                    assert!(off < 1e-6, "{from} by {angle}: {off} off");
                }
            }
        }
    }
}

#[test]
fn an_opposite_way_is_a_half_turn_and_the_same_way_none() {
    for from in ways() {
        for long in [1.0, 0.3, 7.0] {
            let half = turned(from, from * -long);
            assert!(rigid(half), "{from}: {half}");
            assert!(half.transform_vector3(from).distance(-from) < 1e-6);
            let none = turned(from, from * long);
            assert!(none.abs_diff_eq(Mat4::IDENTITY, 1e-6), "{from}: {none}");
        }
        assert_eq!(turned(from, from), Mat4::IDENTITY, "{from}");
        assert_eq!(turned(from, Vec3::ZERO), Mat4::IDENTITY);
        assert_eq!(turned(Vec3::ZERO, from), Mat4::IDENTITY);
    }
}

#[test]
fn a_turn_goes_the_shortest_way() {
    let turn = turned(Vec3::Y, Vec3::new(0.0, -1.0, 5e-4));
    let still = turn.transform_vector3(Vec3::X);
    assert!(still.distance(Vec3::X) < 1e-6, "{still}");
    let turn = turned(Vec3::Y, Vec3::Z);
    assert!(turn.abs_diff_eq(Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2), 1e-6));
}

#[test]
fn a_part_turns_about_its_own_middle_though_that_stays_where_it_is() {
    let both = [-1, 0, 1];
    let all = both.map(|x| both.map(|y| both.map(|z| [x, y, z])));
    let all = all.as_flattened().as_flattened().iter();
    let moved: Vec<_> = all
        .map(|on| {
            let [x, y, _] = SoftPlace::rest(*on, 1.0);
            let by = [-2.0 * x, -2.0 * y, 0.0];
            SoftPlace { on: *on, by }
        })
        .collect();
    let part = |at: Vec3| {
        let mut own = Stiff::default();
        (own.seat, own.middle, own.out) = (vec![at], at, Vec3::Y);
        own
    };
    let parts = [part(Vec3::ZERO), part(Vec3::X * 5.0)];
    let dent = Dent::new(SoftField::new(1.0, &moved), 1.0, &parts);
    let [turned, still] = dent.parts[..] else {
        unreachable!("two parts")
    };
    assert!(rigid(turned), "{turned}");
    let out = turned.transform_vector3(Vec3::Y);
    assert!(out.distance(Vec3::NEG_Y) < 1e-6, "{out}");
    assert_eq!(still, Mat4::IDENTITY);
}
