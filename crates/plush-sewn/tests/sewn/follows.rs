use loom_render::{Figure, Gpu, Instance, Mat4, Skin, Vec3, Vertex};
use plush_sewn::{Fabrics, Follower, Outfit, Place, Sewn};
use plushspec::{SoftField, SoftFrame, SoftMotion, SoftPlace};

use super::pressed::{SECONDS, named};
use super::{idle, needed, plain};
use crate::{outfits, toys};

type Own<'a> = (&'a Vertex, &'a Skin, u32);

fn whole(toy: &Sewn, near: bool) -> impl Iterator<Item = Own<'_>> {
    let meshes = toy.meshes(near).iter();
    meshes.flat_map(|mesh| {
        let own = mesh.vertices.iter().zip(&mesh.skins);
        let own = own.zip(mesh.parts.iter().copied());
        own.map(|((vertex, skin), part)| (vertex, skin, part))
    })
}

/// A dent made by hand, `deep` metres into the skin at `at` and `wide` across from its middle.
pub fn dented(at: Vec3, out: Vec3, wide: f32, deep: f32) -> SoftMotion {
    let grain = wide * 0.25;
    let on = |axis: f32| {
        let all = (-60..=60_i16).map(move |i| (i32::from(i), f32::from(i) * grain));
        all.filter(move |(_, own)| (own - axis).abs() < wide)
    };
    let mut moved = Vec::new();
    for (i, x) in on(at.x) {
        for (j, y) in on(at.y) {
            for (k, z) in on(at.z) {
                let off = Vec3::new(x, y, z).distance(at) / wide;
                let share = (1.0 - off).max(0.0).powi(2) * (1.0 + 2.0 * off);
                let by = (out * (-deep * share)).to_array();
                let on = [i, j, k];
                moved.push(SoftPlace { on, by });
            }
        }
    }
    filmed("dent", grain, vec![pushed(moved), SoftFrame::default()])
}

pub fn filmed(id: &str, grain: f32, frames: Vec<SoftFrame>) -> SoftMotion {
    SoftMotion {
        frames,
        ..needed(SoftMotion::new(id, SECONDS, grain))
    }
}

pub fn pushed(moved: Vec<SoftPlace>) -> SoftFrame {
    SoftFrame {
        moved,
        ..SoftFrame::default()
    }
}

fn posed(toy: &Sewn, follower: &Follower, frame: &SoftFrame) -> Vec<Vertex> {
    let bent = follower.bent(toy, frame, &idle(), &plain());
    follower.vertices(toy, &bent)
}

fn both(toy: &Sewn, motion: &SoftMotion, near: bool) -> [Vec<Vertex>; 2] {
    let follower = toy.follower(motion, near);
    let calm = SoftFrame::default();
    let dent = motion.frames.first().unwrap_or(&calm);
    [&calm, dent].map(|frame| posed(toy, &follower, frame))
}

/// Every test toy, bare and in an outfit.
pub fn cast() -> impl Iterator<Item = (String, Sewn)> {
    let outfits = outfits::all().into_iter().cycle();
    let dressed = toys::all().into_iter().zip(outfits);
    dressed.flat_map(|((name, pattern), (wears, outfit))| {
        let bare = Sewn::dressed(&pattern, &Outfit::default());
        let worn = Sewn::dressed(&pattern, &outfit);
        [
            (name.to_owned(), bare),
            (format!("{name} in {wears}"), worn),
        ]
    })
}

#[test]
fn with_no_pressure_a_toy_is_exactly_as_it_is_today() {
    let mut gpu = needed(Gpu::recording((64, 64)));
    let mut fabrics = Fabrics::default();
    for (name, toy) in cast() {
        let (at, out) = named(&toy, Place::Belly);
        let motion = dented(at, out, 0.2 * toy.height(), 0.05 * toy.height());
        let shown = toy.upload(&mut gpu.device, &mut fabrics);
        for near in [true, false] {
            let follower = toy.follower(&motion, near);
            let patches = follower.upload(&mut gpu.device, &shown);
            let look = plain();
            let palette = if near {
                toy.palette(&idle(), &look)
            } else {
                toy.far_palette(&idle(), &look)
            };
            let at = Instance::new(Mat4::IDENTITY, [1.0; 4]);
            let today: Vec<Figure> = shown.figures(&palette, at, near).collect();
            let mut told = Vec::new();
            for frame in &motion.frames {
                let bent = follower.bent(&toy, frame, &idle(), &look);
                assert_eq!(bent.palette, palette, "{name}");
                let figures = patches.figures(&shown, &bent, at);
                assert!(figures.iter().all(|own| own.worn.is_empty()), "{name}");
                let figures = figures.into_iter().map(|own| own.figure);
                told.push(figures.collect::<Vec<Figure>>());
            }
            assert_eq!(told.pop().as_ref(), Some(&today), "{name}");
            let dented = told.pop().unwrap_or_default();
            assert!(dented.len() >= today.len() && dented != today, "{name}");
            assert!(dented.iter().all(|own| own.palette.len() <= 256), "{name}");
            patches.free(&mut gpu.device);
        }
        shown.free(&mut gpu.device);
    }
}

#[test]
fn skin_follows_the_soft_shape_under_it_and_the_rest_stays() {
    for (name, toy) in cast() {
        let (at, out) = named(&toy, Place::Belly);
        let motion = dented(at, out, 0.2 * toy.height(), 0.05 * toy.height());
        let calm = SoftFrame::default();
        let field = SoftField::new(motion.grain, &motion.frames.first().unwrap_or(&calm).moved);
        let hips = toy.palette(&idle(), &plain());
        let hips = hips.first().copied().unwrap_or_default();
        for near in [true, false] {
            let [before, after] = both(&toy, &motion, near);
            let parts = whole(&toy, near).filter(|(_, _, part)| *part > 0);
            let parts: Vec<Vec3> = parts.map(|(own, ..)| own.at.into()).collect();
            let soft = |at: Vec3| {
                let mut near = parts.iter().map(|own| own.distance(at));
                near.all(|off| off > 0.05 * toy.height())
            };
            let (mut told, mut still) = (0, 0);
            for ((rest, skin, part), (was, is)) in whole(&toy, near).zip(before.iter().zip(&after))
            {
                let went = Vec3::from(is.at) - Vec3::from(was.at);
                if !field.reaches(rest.at) && part == 0 {
                    assert!(went.length() < 0.005 * toy.height(), "{name}: {went}");
                    still += usize::from(went == Vec3::ZERO);
                }
                let own = Vec3::from(rest.at);
                let on_hips = skin.joints.first() == Some(&0) && skin.weights.first() == Some(&1.0);
                if on_hips && own.distance(at) < 0.09 * toy.height() && soft(own) {
                    let by = hips.transform_vector3(field.at(rest.at).into());
                    assert!(went.distance(by) < 1e-5, "{name}: {went} and not {by}");
                    told += 1;
                }
            }
            assert!(told > 3 && still > 400, "{name}: {told} and {still}");
        }
    }
}

#[test]
fn a_dented_skin_faces_the_way_that_its_triangles_do() {
    for (name, toy) in cast().step_by(2) {
        let (at, out) = named(&toy, Place::Back);
        let motion = dented(at, out, 0.18 * toy.height(), 0.05 * toy.height());
        let [_, after] = both(&toy, &motion, true);
        let mut first = 0;
        let (mut off, mut seen) = (0.0, 0.0);
        for mesh in toy.meshes(true) {
            let own = after.get(first..first + mesh.vertices.len());
            let own = own.unwrap_or_default();
            first += mesh.vertices.len();
            let (tris, _) = mesh.indices.as_chunks::<3>();
            for tri in tris {
                let corner = |i: u32| {
                    let i = usize::try_from(i).unwrap_or(usize::MAX);
                    own.get(i).zip(mesh.vertices.get(i))
                };
                let [Some(a), Some(b), Some(c)] = tri.map(corner) else {
                    continue;
                };
                let near = Vec3::from(a.1.at).distance(at);
                if near > 0.16 * toy.height() || mesh.parts.iter().any(|part| *part > 0) {
                    continue;
                }
                let [pa, pb, pc] = [a, b, c].map(|(own, _)| Vec3::from(own.at));
                let face = (pb - pa).cross(pc - pa);
                let faces = [a, b, c].map(|(own, _)| Vec3::from(own.normal));
                let mean = faces.iter().sum::<Vec3>().normalize_or_zero();
                off += face.normalize_or(mean).dot(mean) * face.length();
                seen += face.length();
            }
        }
        assert!(seen <= 0.0 || off / seen > 0.95, "{name}: {}", off / seen);
    }
}

type Went = ((u32, Skin), Vec3, Vec3);

fn nearest_of_sorted(skin: &[&Went], (_, was, is): &Went) -> Option<(f32, f32)> {
    let (left, right) = skin.split_at(skin.partition_point(|own| own.1.x < was.x));
    let mut best: Option<(f32, f32)> = None;
    let mut look = |(_, a, to): &Went| {
        let ends = best.is_some_and(|(off, _)| (a.x - was.x).abs() > off);
        if !ends && best.is_none_or(|(off, _)| a.distance(*was) < off) {
            best = Some((a.distance(*was), to.distance(*is)));
        }
        !ends
    };
    let _ = left.iter().rev().all(|own| look(own));
    let _ = right.iter().all(|own| look(own));
    best
}

fn strained(toy: &Sewn, [before, after]: &[Vec<Vertex>; 2], stirred: &mut usize) -> [f32; 2] {
    let last = whole(toy, true).map(|(_, _, part)| part).max();
    let (mut bent, mut left) = (0.0_f32, 0.0_f32);
    let all: Vec<Went> = whole(toy, true)
        .zip(before.iter().zip(after))
        .map(|((_, skin, part), (was, is))| ((part, *skin), Vec3::from(was.at), Vec3::from(is.at)))
        .collect();
    let mut skin: Vec<_> = all.iter().filter(|((part, _), ..)| *part == 0).collect();
    skin.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
    for part in 1..=last.unwrap_or(0) {
        let own: Vec<_> = all
            .iter()
            .filter(|((number, _), ..)| *number == part)
            .collect();
        let far = |(_, was, is): &&Went| was.distance(*is);
        if own.iter().map(far).fold(0.0, f32::max) < 1e-4 {
            continue;
        }
        *stirred += 1;
        for (joints, a, to_a) in own.iter().step_by(5) {
            for (_, b, to_b) in own.iter().step_by(3).filter(|(own, ..)| own == joints) {
                bent = bent.max((a.distance(*b) - to_a.distance(*to_b)).abs());
            }
        }
        let sewn = own.iter().filter_map(|own| nearest_of_sorted(&skin, own));
        let sewn = sewn.min_by(|a, b| a.0.total_cmp(&b.0));
        left = left.max(sewn.map_or(0.0, |(was, is)| (was - is).abs()));
    }
    [bent, left]
}

#[test]
fn eyes_noses_and_buttons_stay_stiff_and_stay_on() {
    let mut stirred = 0;
    for (name, toy) in cast() {
        let eye = Vec3::Y * toy.eye_height();
        let places = [Place::Nose, Place::Belly, Place::LeftCheek];
        let surface = toy.surface(true);
        for place in places {
            if surface.named(place).is_none() {
                continue;
            }
            let (at, out) = named(&toy, place);
            for (wide, side) in [(0.10, 0.0), (0.22, 0.05)] {
                let at = at.lerp(eye.with_x(at.x).with_z(at.z), side);
                let motion = dented(at, out, wide * toy.height(), 0.035 * toy.height());
                let [bent, left] = strained(&toy, &both(&toy, &motion, true), &mut stirred);
                let unit = toy.height();
                assert!(bent < 1e-4 * unit, "{name} {place:?}: bent by {bent}");
                assert!(left < 0.006 * unit, "{name} {place:?}: {left} off");
            }
        }
    }
    assert!(stirred > 60, "only {stirred} parts moved");
}

#[test]
fn a_frame_is_read_alone_and_in_any_order() {
    let toy = Sewn::new(&toys::all().remove(1).1);
    let mut motion = SoftMotion {
        frames: Vec::new(),
        ..dented(Vec3::ZERO, Vec3::Z, 0.2, 0.05)
    };
    for (place, deep) in [
        (Place::Belly, 0.05),
        (Place::Nose, 0.03),
        (Place::Back, 0.04),
    ] {
        let (at, out) = named(&toy, place);
        motion.frames.extend(dented(at, out, 0.2, deep).frames);
    }
    let follower = toy.follower(&motion, true);
    let there = motion.frames.iter();
    let there: Vec<_> = there.map(|frame| posed(&toy, &follower, frame)).collect();
    let back = motion.frames.iter().rev();
    let back: Vec<_> = back.map(|frame| posed(&toy, &follower, frame)).collect();
    assert!(there.iter().eq(back.iter().rev()));
    let json = motion.to_json().unwrap_or_default();
    let read = needed(SoftMotion::from_json_str(&json));
    let alone = SoftMotion {
        frames: read.frames.get(2..3).unwrap_or_default().to_vec(),
        ..read
    };
    let own = toy.follower(&alone, true);
    let own = alone.frames.first().map(|frame| posed(&toy, &own, frame));
    assert_eq!(own.as_ref(), there.get(2));
}
