use loom_render::Vec3;
use plush_sewn::pattern::{Bone, Hair, Piece};
use plush_sewn::{Fabric, Garment, Outfit, Prop, Sewn, Stuff};

use super::broken::broken;
use super::dents::beside;
use super::people::{HEAD, person};
use super::solid::{Solid, away};
use super::{motions, plain};
use crate::baked;

pub fn dyed() -> Stuff {
    Fabric::VINYL.dyed([0.0, 0.0, 0.9])
}

fn cuts() -> Vec<(String, Hair)> {
    let cuts = [
        ("short", Hair::short(dyed())),
        ("bob", Hair::bob(dyed())),
        ("swept", Hair::swept(dyed())),
    ];
    let with = |(name, hair): (&str, Hair)| {
        let knot = Piece::ball(Bone::Head, Vec3::Y * 0.36, Vec3::splat(0.2));
        [
            (name.to_owned(), hair.clone()),
            (format!("{name} and a bun"), hair.clone().bun(HEAD, 0.26)),
            (format!("{name} and a tail"), hair.clone().tail(HEAD, 0.42)),
            (
                format!("{name} and a long tail"),
                hair.clone().tail(HEAD, 0.9),
            ),
            (format!("{name} and a top knot"), hair.with([knot])),
        ]
    };
    cuts.into_iter().flat_map(with).collect()
}

fn wide() -> Vec<(String, Hair)> {
    let lock = |name: &str, at: Vec3, size: f32| {
        let lock = Piece::ball(Bone::Head, at, Vec3::splat(size));
        (name.to_owned(), Hair::short(dyed()).with([lock]))
    };
    vec![
        lock("a big round", Vec3::new(0.0, 0.2, -0.1), 0.95),
        lock("bunches", Vec3::new(0.40, 0.20, 0.0), 0.32),
        lock("a high bun", Vec3::new(0.0, 0.20, -0.42), 0.36),
    ]
}

pub fn blue([r, g, b, _]: [u8; 4]) -> bool {
    b > r.saturating_add(20) && b > g.saturating_add(20)
}

fn green([r, g, b, _]: [u8; 4]) -> bool {
    g > r.saturating_add(20) && g > b.saturating_add(20)
}

fn metal() -> Stuff {
    Fabric::METAL.dyed([0.0, 0.9, 0.0])
}

fn outside(p: Vec3, over: &Solid, middle: Vec3) -> f32 {
    let to = middle - p;
    let between = over.crossings(p, to.normalize());
    let between = between.filter(|on| *on > 0.0 && *on < to.length());
    between.fold(0.0, f32::max)
}

const HEM: f32 = 0.012;

#[test]
fn no_hair_lies_outside_a_helm_or_a_hood() {
    beside(cuts(), |(name, hair)| {
        for garment in [Garment::helm(metal()), Garment::hood(metal())] {
            let toy = baked::dressed(&person(hair.clone()), &Outfit::default().with(garment));
            let middle = Vec3::Y * toy.eye_height();
            for near in [true, false] {
                let [hair, over] = [blue, green].map(|is| Solid::dyed(toy.meshes(near), is));
                assert!(!hair.at.is_empty() && over.tris.len() > 300, "{name}");
                let out = hair.at.iter().map(|p| outside(*p, &over, middle));
                let out = out.fold(0.0, f32::max);
                assert!(out < HEM, "{name} {garment:?} near={near}: {out} outside");
            }
        }
    });
}

#[test]
fn no_hair_comes_out_of_a_hood_as_the_toy_moves() {
    beside(
        [Hair::bob(dyed()), Hair::swept(dyed()).bun(HEAD, 0.26)],
        |hair| {
            let pattern = person(hair);
            let toy = baked::dressed(&pattern, &Outfit::default().with(Garment::hood(metal())));
            let [hair, over] = [blue, green].map(|is| Solid::dyed(toy.meshes(true), is));
            for (name, pose) in motions(&pattern) {
                let palette = toy.palette(&pose, &plain());
                let Some(head) = hair.motions(&palette).first().copied() else {
                    return;
                };
                let middle = head.transform_point3(Vec3::Y * toy.eye_height());
                let (hair, over) = (hair.posed(&palette), over.posed(&palette));
                let out = hair.at.iter().map(|p| outside(*p, &over, middle));
                let out = out.fold(0.0, f32::max);
                assert!(out < HEM, "{name}: {out} outside");
            }
        },
    );
}

#[test]
fn no_hair_comes_through_a_tall_hat() {
    let outfit = Outfit::default().bearing(Prop::tall_hat(metal(), metal()));
    for (name, hair) in cuts().into_iter().chain(wide()) {
        let toy = baked::dressed(&person(hair), &outfit);
        for near in [true, false] {
            let [hair, hat] = [blue, green].map(|is| Solid::dyed(toy.meshes(near), is));
            assert!(hair.at.len() > 60 && hat.tris.len() > 100, "{name}");
            let through = |p: &&Vec3| {
                let mut under = hat.crossings(**p, Vec3::NEG_Y).peekable();
                under.peek().is_some() && under.all(|on| on > 0.0)
            };
            let through = hair.at.iter().filter(through).count();
            assert_eq!(through, 0, "{name} near={near}");
        }
    }
}

#[test]
fn a_tall_hat_leaves_the_hair_outside_its_brim_as_it_was() {
    let outfit = |size: f32| {
        let hat = Prop::tall_hat(metal(), metal()).sized(size);
        Outfit::default().bearing(hat)
    };
    for (name, hair) in wide() {
        let pattern = person(hair);
        let bare = baked::bare(&pattern);
        for size in [0.5, 1.0] {
            let toy = baked::dressed(&pattern, &outfit(size));
            for (near, edge) in [(true, 0.12), (false, 0.20)] {
                let was = Solid::dyed(bare.meshes(near), blue);
                let now = Solid::dyed(toy.meshes(near), blue);
                let hat = Solid::dyed(toy.meshes(near), green);
                let low = hat.box_of().0;
                let clear = |p: &&Vec3| {
                    let mut hat = hat.at.iter();
                    hat.all(|on| (**p - *on).with_y(0.0).length() > edge)
                };
                let clear: Vec<_> = was.at.iter().filter(clear).collect();
                let high = clear.iter().filter(|p| p.y > low.y).count();
                assert!(high > 8, "{name} {size} near={near}: {high}");
                for p in clear.iter().step_by(clear.len().div_ceil(300)) {
                    let off = now.tris.iter().map(|tri| away(**p, now.corners(tri)));
                    let off = off.fold(f32::MAX, f32::min);
                    assert!(
                        off < 0.004,
                        "{name} {size} near={near}: {p} is off by {off}"
                    );
                }
            }
        }
    }
}

fn same(a: &Sewn, b: &Sewn) -> bool {
    [true, false]
        .iter()
        .all(|near| a.meshes(*near) == b.meshes(*near))
}

#[test]
fn a_lock_with_a_number_that_is_not_finite_is_left_out_alone() {
    let bun = || Hair::short(dyed()).bun(HEAD, 0.26);
    let toy = |lock: Piece| baked::bare(&person(bun().with([lock])));
    let own = baked::bare(&person(bun()));
    let lock = Piece::ball(Bone::Head, Vec3::new(0.0, 0.3, 0.1), Vec3::splat(0.2));
    assert!(!same(&toy(lock), &own));
    for lock in broken(lock) {
        assert!(same(&toy(lock), &own), "{lock:?}");
    }
}

#[test]
fn a_lock_is_flat_or_hollow_as_any_piece_is() {
    let high = |lock: Piece| {
        let toy = baked::bare(&person(Hair::short(dyed()).with([lock])));
        let hair = Solid::dyed(toy.meshes(true), blue);
        let (low, high) = hair.box_of();
        (high - low, toy.height(), high.y)
    };
    let lock = Piece::ball(Bone::Head, Vec3::Y * 0.36, Vec3::splat(0.24)).blend(0.0);
    let bare = high(lock.blend(f32::NAN));
    let turned = lock.turned(Vec3::X * 90.0);
    let (full, flat, hollow) = (high(turned), high(turned.flat(0.3)), high(lock.hollow()));
    assert!(full.2 > flat.2 + 0.05, "{full:?} {flat:?}");
    assert!(flat.2 > bare.2 + 0.01, "{flat:?} {bare:?}");
    assert!(hollow.2 < bare.2 - 0.005, "{hollow:?} {bare:?}");
    for (_, height, top) in [full, flat, bare] {
        assert!((height - top).abs() < 0.02, "{height} {top}");
    }
}

#[test]
fn a_helm_leaves_out_a_plait_it_cuts_off_and_keeps_one_tied_below_it() {
    let helm = Outfit::default().with(Garment::helm(metal()));
    let round = [0.07, 0.05];
    let high = Vec3::new(0.0, 0.1, -0.36);
    let low = Vec3::new(0.0, -0.17, -0.22);
    for (root, kept) in [(high, false), (low, true)] {
        let plait = Piece::bar(Bone::Head, root, Vec3::new(0.0, -0.6, -0.1), round);
        let pattern = person(Hair::short(dyed()).with([plait]));
        for near in [true, false] {
            let hangs = |outfit: &Outfit| {
                let toy = baked::dressed(&pattern, outfit);
                let (low, _) = Solid::dyed(toy.meshes(near), blue).box_of();
                low.y - toy.eye_height() < -0.45
            };
            assert!(hangs(&Outfit::default()), "{root} near={near}");
            assert_eq!(hangs(&helm), kept, "{root} near={near}");
        }
    }
}
