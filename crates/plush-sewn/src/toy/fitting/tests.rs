use loom_render::{Mat4, Skin, Vec3};

use super::drawn;
use super::dressed::Dressed;
use super::hems::{Under, held, spread};
use super::net::{Net, Skinned, Tri, normals};
use crate::count::{float, index};

#[cfg(not(target_family = "wasm"))]
mod property_fitting;

const SIDE: usize = 13;
const TRUNK: usize = 0;
const SHIRT: usize = 20;
const LEFT_ARM: usize = 6;

fn moved(joint: usize, by: Vec3) -> Vec<Mat4> {
    let mut palette = vec![Mat4::IDENTITY; joint + 1];
    palette.extend([Mat4::IDENTITY; 4]);
    if let Some(own) = palette.get_mut(joint) {
        *own = Mat4::from_translation(by);
    }
    palette
}

fn sheet(low: Vec3, joint: usize) -> Skinned {
    let step = 1.0 / float(SIDE - 1);
    let all = (0..SIDE).flat_map(|x| (0..SIDE).map(move |z| [x, z]));
    let at = all.map(|[x, z]| low + Vec3::new(float(x), 0.0, float(z)) * step);
    let cells = (0..SIDE - 1).flat_map(|x| (0..SIDE - 1).map(move |z| x * SIDE + z));
    let tris = cells.flat_map(|a| {
        let [a, b, c, d] = [a, a + 1, a + SIDE, a + SIDE + 1].map(index);
        [[a, b, c], [b, d, c]]
    });
    Skinned {
        at: at.collect(),
        skins: vec![Skin::rigid(u8::try_from(joint).unwrap_or(0)); SIDE * SIDE],
        tris: tris.collect(),
    }
}

fn dressed(cloth: &[Skinned], drawn: bool, hem: f32) -> Dressed {
    let body = sheet(Vec3::ZERO, TRUNK);
    let mut own = Dressed::new(body, vec![drawn; SIDE * SIDE], 1.0);
    for (garment, sheet) in cloth.iter().enumerate() {
        let first = index(own.cloth.at.len());
        own.cloth.at.extend(&sheet.at);
        own.cloth.skins.extend(&sheet.skins);
        let tris = sheet
            .tris
            .iter()
            .map(|tri| tri.map(|corner| corner + first));
        own.cloth.tris.extend(tris);
        own.garments.resize(own.cloth.tris.len(), garment);
    }
    own.ready(hem)
}

fn over(x: f32, y: f32) -> Skinned {
    sheet(Vec3::new(x, y, 0.0), SHIRT)
}

#[test]
fn cloth_that_lies_on_the_body_fits_and_cloth_that_leaves_it_does_not() {
    let own = dressed(&[over(0.0, 0.02)], true, 0.0);
    let fit = own.fit(&[]);
    assert_eq!([fit.poking, fit.bare, fit.covered], [0.0, 0.0, 1.0]);
    let told = |by: Vec3| {
        let fit = own.fit(&moved(SHIRT, by));
        [fit.poking, fit.bare]
    };
    assert_eq!(told(Vec3::Y * 0.1), [0.0, 0.0], "loose");
    assert_eq!(told(Vec3::Y * 0.2), [0.0, 1.0], "gone");
    assert_eq!(told(Vec3::Y * -0.025), [0.0, 0.0], "pressed");
    assert_eq!(told(Vec3::Y * -0.05), [1.0, 0.0], "through");
    assert_eq!(told(Vec3::Y * -0.2), [0.0, 1.0], "far through");
}

#[test]
fn skin_that_is_not_drawn_can_come_bare_but_never_through() {
    let own = dressed(&[over(0.0, 0.02)], false, 0.0);
    let through = own.fit(&moved(SHIRT, Vec3::Y * -0.05));
    assert_eq!([through.poking, through.bare], [0.0, 0.0]);
    let gone = own.fit(&moved(SHIRT, Vec3::Y * 0.3));
    assert_eq!([gone.poking, gone.bare], [0.0, 1.0]);
}

#[test]
fn a_hidden_corner_is_drawn_with_any_triangle_that_is_not_all_hidden() {
    let tris = [[0, 1, 2], [2, 1, 3], [3, 4, 5]];
    let told = |hidden: [bool; 7]| drawn(&tris, &hidden);
    let part = told([true, true, true, false, true, true, false]);
    assert_eq!(part, [false, true, true, true, true, true, false]);
    assert_eq!(told([true; 7]), [false; 7]);
    let all = told([false; 7]);
    assert_eq!(all, [true, true, true, true, true, true, false]);
}

#[test]
fn cloth_covers_only_the_limb_it_is_worn_on() {
    let sleeve = sheet(Vec3::Y * 0.02, LEFT_ARM);
    assert_eq!(dressed(&[sleeve], true, 0.0).fit(&[]).covered, 0.0);
}

#[test]
fn what_is_near_a_hem_is_left_out_and_what_was_never_covered_too() {
    let half = |hem| dressed(&[over(0.5, 0.02)], true, hem);
    let covered = |hem| half(hem).fit(&[]).covered * float(SIDE);
    for (hem, rows) in [(0.0, 7.0), (0.1, 6.0), (0.2, 5.0), (2.0, 0.0)] {
        assert!(
            (covered(hem) - rows).abs() < 1e-3,
            "{hem}: {}",
            covered(hem)
        );
    }
    let slides = moved(SHIRT, Vec3::X / 12.0);
    let [near, kept] = [0.0, 0.1].map(|hem| half(hem).fit(&slides).bare);
    assert!(
        (near - 1.0 / 7.0).abs() < 1e-3 && kept == 0.0,
        "{near} {kept}"
    );
}

#[test]
fn a_narrow_gap_between_two_garments_is_bare_and_a_wide_one_is_on_purpose() {
    let two = |gap: f32| [over(-0.5 - gap, 0.02), over(0.5, 0.02)];
    let bare = |gap, hem| dressed(&two(gap), true, hem).fit(&[]).bare;
    assert!(bare(0.15, 0.1) > 0.05);
    assert_eq!(bare(0.15, 0.05), 0.0);
    assert_eq!(bare(0.4, 0.1), 0.0);
    let beside = bare(0.3, 0.2);
    assert!(
        (beside - 1.0 / 7.0).abs() < 1e-3,
        "beside bare skin: {beside}"
    );
    let one = |at: f32| Under {
        cloth: (at - 0.5).abs() > 0.1,
        close: if (at - 0.5).abs() > 0.1 {
            vec![3]
        } else {
            Vec::new()
        },
    };
    let Skinned { at, tris, .. } = sheet(Vec3::ZERO, TRUNK);
    let slit: Vec<Under> = at.iter().map(|p| one(p.x)).collect();
    let held = held(&at, &tris, &slit, 0.15);
    let mut middle = at.iter().zip(held).filter(|(p, _)| (p.x - 0.5).abs() < 0.2);
    assert!(middle.all(|(_, held)| !held), "a slit in one garment");
}

#[test]
fn a_toy_in_nothing_is_told_as_nothing() {
    let own = dressed(&[], true, 0.05).fit(&[]);
    assert_eq!([own.poking, own.bare, own.covered], [0.0; 3]);
    let none = Dressed::default().ready(0.05).fit(&[]);
    assert_eq!([none.poking, none.bare, none.covered], [0.0; 3]);
}
