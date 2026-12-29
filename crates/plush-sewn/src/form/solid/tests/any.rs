use super::*;
use crate::count::tests::any::vec3;
use proptest::prelude::*;

fn size() -> impl Strategy<Value = Vec3> {
    prop::array::uniform3(0.02_f32..1.0).prop_map(Vec3::from)
}

pub(super) fn rounds() -> impl Strategy<Value = [f32; 2]> {
    prop::array::uniform2(0.01_f32..0.4)
}

fn form() -> impl Strategy<Value = Form> {
    let block = (size(), 0.0_f32..=1.0).prop_map(|(size, round)| {
        let round = size.min_element() * 0.5 * round;
        Form::Block { size, round }
    });
    prop_oneof![
        size().prop_map(Form::Ball),
        (vec3(0.6), rounds()).prop_map(|(to, [from, end])| Form::Bar { to, from, end }),
        (vec3(0.6), rounds()).prop_map(|(to, [a, b])| Form::Pin {
            to,
            from: a.min(b),
            end: a.max(b),
        }),
        block,
    ]
}

pub(crate) fn piece() -> impl Strategy<Value = Piece> {
    let flat = prop_oneof![Just(1.0_f32), 0.2_f32..2.0];
    let own = (form(), vec3(0.5), vec3(180.0), flat, 0.0_f32..0.2);
    own.prop_map(|(form, at, turn, flat, blend)| {
        lone(at, form).turned(turn).flat(flat).blend(blend)
    })
}

pub(super) fn within(own: &Solid, (dir, far): (Vec3, f32)) -> Vec3 {
    own.middle + dir * (own.reach * far)
}

pub(crate) fn inside(own: &Solid, (dir, far): (Vec3, f32)) -> Vec3 {
    let (middle, _) = own.piece.form.reach();
    let middle = middle * Vec3::new(1.0, 1.0, own.piece.flat);
    let middle = own.into.inverse().transform_point3(middle);
    let shares = (0..24).map(|i| far * 0.75_f32.powi(i));
    let all = shares.map(|share| middle + dir * (own.reach * share));
    all.into_iter()
        .find(|p| own.distance(*p) < -1e-3)
        .unwrap_or(middle)
}
