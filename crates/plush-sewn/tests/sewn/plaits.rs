use loom_render::Vec3;
use plush_sewn::pattern::{Bone, Build, Form, Hair, Human, Piece};
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Sewn, SewnMesh, Stuff};

use super::people::{HEAD, person};
use super::solid::Solid;
use crate::outfits;

fn dyed() -> Stuff {
    Fabric::VINYL.dyed([0.0, 0.0, 0.9])
}

fn blue([r, g, b, _]: [u8; 4]) -> bool {
    b > r.saturating_add(20) && b > g.saturating_add(20)
}

fn locks(toy: &Sewn, near: bool) -> Vec<Solid> {
    Solid::dyed(toy.meshes(near), blue).pieces()
}

fn deep(deep: f32, plait: Piece) -> Pattern {
    let usual = Build::default();
    let build = Build {
        head: HEAD,
        torso: usual.torso.with_z(deep),
        ..usual
    };
    let skin = Fabric::VINYL.dyed([0.8, 0.6, 0.5]);
    let hair = Hair::short(dyed()).with([plait]);
    build.pattern(skin).human(&Human::default()).haired(hair)
}

#[test]
fn a_plait_cut_off_from_the_head_is_left_out_though_it_lies_on_the_back() {
    let root = Vec3::new(0.0, 0.1, -0.36);
    let metal = Fabric::METAL.dyed([0.0, 0.9, 0.0]);
    let [helm, hood] = [Garment::helm(metal), Garment::hood(metal)];
    for (depth, falls) in [(0.6, 0.0), (0.8, 0.0), (0.8, -0.1), (1.0, -0.1)] {
        let to = Vec3::new(0.0, -0.6, falls);
        let pattern = deep(depth, Piece::bar(Bone::Head, root, to, [0.07, 0.05]));
        for near in [true, false] {
            let hangs = |outfit: &Outfit| {
                let toy = Sewn::dressed(&pattern, outfit);
                let boxes = locks(&toy, near).into_iter().map(|lock| lock.box_of());
                let hung = boxes.filter(|(low, _)| low.y - toy.eye_height() < -0.2);
                hung.map(|(low, high)| high.x - low.x).collect::<Vec<_>>()
            };
            let name = format!("{depth} {falls} near={near}");
            assert_eq!(hangs(&Outfit::default()).len(), 1, "{name}");
            let hooded = hangs(&Outfit::default().with(hood));
            assert!(hooded.is_empty(), "{name} under a hood: {hooded:?}");
            let helmed = hangs(&Outfit::default().with(helm));
            let loose = helmed.iter().any(|wide| *wide < 0.5);
            assert!(!loose, "{name} off the nape's hair: {helmed:?}");
        }
    }
}

fn one_piece(name: &str, hair: Hair, long: f32) {
    let toy = Sewn::new(&person(hair));
    for near in [true, false] {
        let pieces = locks(&toy, near);
        let tris: Vec<usize> = pieces.iter().map(|piece| piece.tris.len()).collect();
        assert_eq!(tris.len(), 1, "{name} near={near}: {tris:?}");
        let low = pieces.first().map_or(0.0, |all| all.box_of().0.y);
        let ends = low - toy.eye_height();
        assert!(ends < -long, "{name} near={near}: ends at {ends}");
    }
}

#[test]
fn a_thin_lock_stays_in_one_piece_near_and_far() {
    let root = Vec3::new(0.0, 0.05, -0.27);
    let falls = [Vec3::new(0.0, -0.6, -0.15), Vec3::new(0.13, -0.6, -0.23)];
    let hang = |round: f32| {
        for (to, comb) in falls.iter().flat_map(|to| [(*to, 0.011), (*to, 0.04)]) {
            let bar = Piece::bar(Bone::Head, root, to, [round; 2]);
            let own = Hair {
                comb,
                ..Hair::short(dyed())
            };
            let name = format!("{round} {to} comb {comb}");
            one_piece(&name, own.clone().with([bar]), 0.45);
            one_piece(&format!("{name} flat"), own.with([bar.flat(0.3)]), 0.45);
        }
    };
    std::thread::scope(|scope| {
        for round in [0.04, 0.03, 0.025, 0.02, 0.015, 0.002] {
            scope.spawn(move || hang(round));
        }
    });
}

#[test]
fn a_hollow_in_a_thin_lock_does_not_cut_it_and_one_elsewhere_stays() {
    let root = Vec3::new(0.0, 0.05, -0.27);
    let bar = Piece::bar(Bone::Head, root, Vec3::new(0.0, -0.6, -0.15), [0.02; 2]);
    let hole = Piece::ball(Bone::Head, root + bar_middle(bar), Vec3::splat(0.05)).hollow();
    one_piece("hollow", Hair::short(dyed()).with([bar, hole]), 0.45);
    let dent = Piece::ball(Bone::Head, Vec3::Y * 0.36, Vec3::splat(0.24)).hollow();
    let high = |locks: Vec<Piece>| {
        let toy = Sewn::new(&person(Hair::short(dyed()).with(locks)));
        [true, false].map(|near| Solid::dyed(toy.meshes(near), blue).box_of().1.y)
    };
    let (whole, dented) = (high(vec![bar]), high(vec![bar, dent]));
    assert!(whole[0] > dented[0] + 0.005, "{whole:?} {dented:?}");
    assert!(whole[1] > dented[1] + 0.005, "{whole:?} {dented:?}");
}

#[test]
fn a_hollow_beside_a_thin_lock_but_clear_of_it_still_dents_the_hair() {
    let out = Vec3::new(0.22, -0.03, -0.20).normalize();
    let root = Vec3::new(0.0, 0.05, -0.27);
    let away = |locks: Vec<Piece>| {
        let toy = Sewn::new(&person(Hair::short(dyed()).with(locks)));
        [true, false].map(|near| {
            let hair = Solid::dyed(toy.meshes(near), blue);
            let from = Vec3::Y * toy.eye_height() + out * 2.0;
            hair.met(from, -out).map_or(f32::NAN, |(on, _)| 2.0 - on)
        })
    };
    let bare = away(Vec::new())[0];
    let dent = Piece::ball(Bone::Head, out * (bare + 0.075), Vec3::splat(0.2));
    let dent = dent.blend(0.01).hollow();
    let alone = away(vec![dent]);
    for round in [0.02, 0.03] {
        let bar = Piece::bar(Bone::Head, root, Vec3::new(0.0, -0.6, -0.15), [round; 2]);
        let (whole, dented) = (away(vec![bar]), away(vec![bar, dent]));
        for ((whole, dented), alone) in whole.iter().zip(dented).zip(alone) {
            assert!(*whole > dented + 0.01, "{round}: {whole} {dented}");
            assert!((dented - alone).abs() < 1e-3, "{round}: {dented} {alone}");
        }
    }
}

fn bar_middle(bar: Piece) -> Vec3 {
    match bar.form {
        Form::Bar { to, .. } => to * 0.5,
        _ => Vec3::ZERO,
    }
}

#[test]
fn a_toy_with_big_hair_keeps_within_its_budget() {
    let at = Vec3::new(0.0, 0.2, -0.1);
    let round = |wide: f32| {
        let lock = Piece::ball(Bone::Head, at, Vec3::splat(wide));
        (format!("{wide}"), Hair::short(dyed()).with([lock]))
    };
    let mut hairs: Vec<_> = [0.85, 1.0, 2.0].map(round).to_vec();
    hairs.push(("bob".to_owned(), Hair::bob(dyed()).tail(HEAD, 0.9)));
    hairs.push(("long".to_owned(), Hair::bob(dyed()).tail(HEAD, 1.6)));
    let mut worn = outfits::all();
    worn.retain(|(name, _)| *name == "plate");
    worn.push(("bare", Outfit::default()));
    worn.push(("everything", super::body::everything(0.0)));
    std::thread::scope(|scope| {
        for (name, hair) in &hairs {
            for (wears, outfit) in &worn {
                scope.spawn(move || {
                    let toy = Sewn::dressed(&person(hair.clone()), outfit);
                    let meshes = toy.meshes(true).iter();
                    let near: usize = meshes.map(SewnMesh::triangles).sum();
                    assert!(near <= 25_000, "{name} {wears}: {near}");
                });
            }
        }
    });
}
