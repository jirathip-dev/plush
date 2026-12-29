use loom_render::{Mat4, Skin, Vec3};
use plush_sewn::pattern::Wings;
use plush_sewn::toy::{Stride, seated};
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Sewn};
use plushspec::PlushRigPose;

use super::solid::Solid;
use super::{idle, plain};
use crate::toys;

const HEAD: u8 = 1;
const NECK: [u8; 3] = [20, 21, 22];
const FEET: [u8; 2] = [14, 15];
const WINGS: [u8; 4] = [16, 17, 18, 19];
const RAYS: u16 = 18;
const ROWS: usize = 4;

const STANDS_OFF: f32 = 0.027;
const THROUGH: f32 = 0.035;

fn poses(pattern: &Pattern) -> Vec<(String, PlushRigPose)> {
    let (shape, base) = (pattern.shape(), idle());
    let stride = Stride::of(pattern);
    let mut all = vec![("standing".to_owned(), base.clone())];
    for part in [0.02, 0.55, 1.3] {
        let pose = stride.pose(&base, stride.step * part, 1.0);
        all.push((format!("walking {part}"), pose));
    }
    for part in [0.0, 0.4] {
        let pose = seated(&shape, &base, part * shape.rig.hips[1]);
        all.push((format!("seated {part}"), pose));
    }
    all
}

fn pull(skin: &Skin, on: impl Fn(u8) -> bool) -> f32 {
    let pulls = skin.joints.iter().zip(skin.weights);
    pulls
        .filter(|(joint, _)| on(**joint))
        .map(|(_, weight)| weight)
        .sum()
}

fn towards(turn: f32, up: f32) -> Vec3 {
    let (turn, up) = (turn.to_radians(), up.to_radians());
    Vec3::new(turn.sin() * up.cos(), up.sin(), turn.cos() * up.cos())
}

fn share(part: u16, all: u16) -> f32 {
    f32::from(part) / f32::from(all.max(1))
}

fn gape(hood: &Solid, body: &Solid, eye: Vec3, skull: Vec3, look: Vec3) -> f32 {
    let aside = Vec3::Y.cross(look).normalize_or(Vec3::X);
    let middle = eye - Vec3::Z * 0.1 * skull.z;
    let (mut met, mut inside) = (0_u16, 0_u16);
    for i in 0..RAYS * RAYS {
        let at = |n: u16| (f32::from(n) + 0.5) / f32::from(RAYS) - 0.5;
        let off = aside * at(i % RAYS) * 1.3 * skull.x + Vec3::Y * at(i / RAYS) * 0.6 * skull.y;
        let from = eye + off + look * 5.0 * skull.x;
        let Some((on, facing)) = hood.met(from, -look) else {
            continue;
        };
        if body.met(from, -look).is_none_or(|(near, _)| near > on) {
            met += 1;
            inside += u16::from(facing.dot(from - look * on - middle) < 0.0);
        }
    }
    assert!(met > 20, "only {met} rays meet the hood");
    share(inside, met)
}

fn stands_off(hood: &Solid, body: &Solid) -> f32 {
    let head = |joint| joint == HEAD || NECK.contains(&joint);
    let on = hood.at.iter().zip(&hood.skins);
    let on = on.filter(|(_, skin)| pull(skin, head) < 0.3);
    let near = |p: &Vec3| {
        let all = body.at.iter().map(|q| p.distance(*q));
        all.fold(f32::MAX, f32::min)
    };
    let mut off: Vec<f32> = on.map(|(p, _)| near(p)).collect();
    off.sort_by(f32::total_cmp);
    off.get(off.len() * 9 / 10).copied().unwrap_or(f32::MAX)
}

fn hooded(name: &str, pattern: &Pattern, under: &Outfit) {
    let hood = Garment::hood(Fabric::METAL.dyed([0.5; 3]));
    let toy = Sewn::dressed(pattern, &under.clone().with(hood));
    let hood = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL);
    let body = Solid::of(toy.meshes(true), |fabric| fabric != Fabric::METAL);
    let skull = pattern.shape().head.skull;
    let raised_eyes = name == "wide";
    let most = if raised_eyes { 0.10 } else { 0.04 };
    let wears = under.garments.len();
    for (motion, pose) in poses(pattern) {
        let palette = toy.palette(&pose, &plain());
        let (hood, body) = (hood.posed(&palette), body.posed(&palette));
        let head = palette.get(usize::from(HEAD)).copied();
        let head = head.unwrap_or(Mat4::IDENTITY);
        let eye = head.transform_point3(Vec3::Y * toy.eye_height());
        for turn in [-50.0, 50.0] {
            let shows = gape(&hood, &body, eye, skull, towards(turn, 0.0));
            assert!(
                shows < most,
                "{name} {motion} over {wears}: {shows} gapes at {turn}"
            );
        }
        if wears == 0 {
            let off = stands_off(&hood, &body) / toy.height();
            assert!(off < STANDS_OFF, "{name} {motion}: {off} off the shoulders");
        }
    }
}

#[test]
fn bug_100_a_hood_lies_close_round_the_face_and_on_the_shoulders() {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let layers = [Garment::tunic, Garment::belt, Garment::cape].map(|cut| cut(felt));
    let layers = layers.into_iter().fold(Outfit::default(), Outfit::with);
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            let layers = &layers;
            scope.spawn(move || {
                hooded(name, &pattern, &Outfit::default());
                hooded(name, &pattern, layers);
            });
        }
    });
}

#[test]
fn bug_100_a_long_robe_hides_the_feet_of_a_seated_toy_from_the_front() {
    let robe = Garment::robe(Fabric::METAL.dyed([0.5; 3]));
    for (name, pattern) in toys::all() {
        let toy = Sewn::dressed(&pattern, &Outfit::default().with(robe));
        let cloth = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL);
        let body = Solid::of(toy.meshes(true), |fabric| fabric != Fabric::METAL);
        let on = |skin: &Skin| pull(skin, |joint| FEET.contains(&joint)) > 0.6;
        for (motion, pose) in poses(&pattern) {
            let palette = toy.palette(&pose, &plain());
            let (cloth, body) = (cloth.posed(&palette), body.posed(&palette));
            let feet = body.at.iter().zip(&body.skins);
            let feet = feet.filter(|(_, skin)| on(skin));
            let (mut all, mut bare) = (0_u16, 0_u16);
            for (p, _) in feet.step_by(7) {
                for turn in [-40.0, 0.0, 40.0] {
                    all += 1;
                    bare += u16::from(cloth.met(*p, towards(turn, 15.0)).is_none());
                }
            }
            let bare = share(bare, all);
            let slim_and_long_footed = name == "velvet";
            let most = match (motion.starts_with("seated"), slim_and_long_footed) {
                (true, false) => 0.05,
                (true, true) => 0.40,
                (false, _) => 0.50,
            };
            assert!(all > 20 && bare < most, "{name} {motion}: {bare} shows");
        }
    }
}

fn winged(pattern: Pattern) -> Pattern {
    let tall = Sewn::new(&pattern).height();
    pattern.wings(&Wings {
        span: 0.45 * tall,
        chord: 0.2 * tall,
        thick: 0.05 * tall,
        feathers: 5,
        stuff: Fabric::FELT.dyed([0.5; 3]),
    })
}

fn crossed(toy: &Sewn, palette: &[Mat4], first: usize) -> (u16, u16) {
    let whole = Solid::of(toy.meshes(true), |_| true);
    let mut wings = whole.posed(palette);
    let flies = |skin: &Skin| pull(skin, |joint| WINGS.contains(&joint)) > 0.5;
    let on = |i: &usize| whole.skins.get(*i).is_some_and(flies);
    wings.tris.retain(|tri| tri.iter().all(on));
    assert!(wings.tris.len() > 100, "no wings");
    let hem = |joint: u8| {
        let row = usize::from(joint).checked_sub(first);
        row.is_some_and(|slot| slot % ROWS == ROWS - 1)
    };
    let (mut all, mut through) = (0_u16, 0_u16);
    for mesh in toy.meshes(true) {
        let long = mesh.coat.as_ref().map_or(0.0, |(coat, _)| coat.length);
        let corners = mesh.vertices.iter().zip(&mesh.skins);
        let corners = corners.filter(|(_, skin)| pull(skin, hem) > 0.5);
        for (vertex, skin) in corners.step_by(3) {
            let pulls = skin.joints.iter().zip(skin.weights);
            let by = pulls.fold(Mat4::ZERO, |sum, (joint, weight)| {
                let own = palette.get(usize::from(*joint)).copied();
                sum + own.unwrap_or(Mat4::IDENTITY) * weight
            });
            let from = by.transform_point3(Vec3::from(vertex.at));
            let along = by.transform_vector3(Vec3::from(vertex.normal));
            let mut on = wings.crossings(from, along.normalize_or(Vec3::Y));
            all += 1;
            through += u16::from(on.any(|on| on > 0.0 && on < long));
        }
    }
    (all, through)
}

#[test]
fn bug_100_no_trim_of_hanging_cloth_shows_through_a_folded_wing() {
    let [felt, wool] = [Fabric::FELT, Fabric::SHAGGY].map(|fabric| fabric.dyed([0.5; 3]));
    let cuts = [
        ("coat", Garment::coat(felt)),
        ("robe", Garment::robe(felt)),
        ("cape", Garment::cape(felt)),
    ];
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            scope.spawn(move || {
                let own = name == "winged";
                let pattern = if own { pattern } else { winged(pattern) };
                let first = Sewn::new(&pattern).palette(&idle(), &plain()).len();
                for (wears, garment) in cuts {
                    let outfit = Outfit::default().with(garment.trimmed(wool));
                    let toy = Sewn::dressed(&pattern, &outfit);
                    for (motion, pose) in poses(&pattern) {
                        let palette = toy.palette(&pose, &plain());
                        let (all, through) = crossed(&toy, &palette, first);
                        let part = share(through, all);
                        assert!(
                            all > 50 && part < THROUGH,
                            "{name} {wears} {motion}: {part} of {all} through a wing"
                        );
                    }
                }
            });
        }
    });
}
