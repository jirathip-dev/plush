use std::collections::BTreeMap;
use std::panic::resume_unwind;
use std::thread::ScopedJoinHandle;

use loom_render::{Mat4, Posed, Spot, Touchable, Vec3, Vertex};
use plush_sewn::pattern::Build;
use plush_sewn::{Fabric, Place, Sewn, Surface};
use plushspec::{PlushSpecError, SoftFrame, SoftLate, SoftMotion, SoftPlace};

use super::follows::{cast, dented, pushed};
use super::pressed::SECONDS;
use super::{idle, needed, plain};
use crate::baked;

const DEEP: f32 = 0.03;

type Named = (Place, Spot, Vec3, Vec3);

fn places(surface: &Surface, skin: &Touchable) -> Vec<Named> {
    let posed = skin.pose(Mat4::IDENTITY, &[]);
    let own = |place: Place| {
        let spot = surface.named(place)?;
        let out = posed.as_ref()?.at(spot)?.faces;
        Some((place, spot, surface.at_rest(place)?, out))
    };
    Place::ALL.into_iter().filter_map(own).collect()
}

fn everywhere(tall: f32, places: &[Named]) -> SoftMotion {
    let mut all: BTreeMap<[i32; 3], Vec3> = BTreeMap::new();
    for (_, _, at, out) in places {
        let own = dented(*at, *out, 0.12 * tall, DEEP * tall);
        for SoftPlace { on, by } in own.frames.into_iter().flat_map(|frame| frame.moved) {
            let most = all.entry(on).or_default();
            if Vec3::from(by).length() > most.length() {
                *most = by.into();
            }
        }
    }
    let moved = all.into_iter();
    let moved = moved.map(|(on, by)| SoftPlace {
        on,
        by: by.to_array(),
    });
    SoftMotion {
        frames: vec![SoftFrame::default(), pushed(moved.collect())],
        ..dented(Vec3::ZERO, Vec3::Z, 0.12 * tall, 0.0)
    }
}

fn triangles(toy: &Sewn, near: bool) -> Vec<[usize; 3]> {
    let mut first = 0;
    let mut all = Vec::new();
    for mesh in toy.meshes(near) {
        let (tris, _) = mesh.indices.as_chunks::<3>();
        let own = |i: u32| first + usize::try_from(i).unwrap_or(usize::MAX);
        all.extend(tris.iter().map(|tri| tri.map(own)));
        first += mesh.vertices.len();
    }
    all
}

fn drawn(tris: &[[usize; 3]], all: &[Vertex], spot: Spot) -> Option<Vec3> {
    let tri = tris.get(usize::try_from(spot.triangle).ok()?)?;
    let [Some(a), Some(b), Some(c)] = tri.map(|i| all.get(i)) else {
        return None;
    };
    let [a, b, c] = [a, b, c].map(|own| Vec3::from(own.at).as_dvec3());
    let [to_b, to_c] = spot.share;
    Some((a + (b - a) * to_b + (c - a) * to_c).as_vec3())
}

fn dent(name: &str, toy: &Sewn, near: bool) -> usize {
    let surface = toy.surface(near);
    let skin = surface.touchable();
    let places = places(&surface, &skin);
    let motion = everywhere(toy.height(), &places);
    let follower = toy.follower(&motion, near);
    let tris = triangles(toy, near);
    let part = surface.around(Place::Belly, 0.05 * toy.height());
    let told = motion.frames.iter().map(|frame| {
        let bent = follower.bent(toy, frame, &idle(), &plain());
        let all = follower.vertices(toy, &bent);
        let posed = skin.bent(Mat4::IDENTITY, &all);
        let posed = posed.unwrap_or_else(|| unreachable!("{name}: other vertices"));
        let part = part.as_ref().and_then(|own| own.bent(Mat4::IDENTITY, &all));
        assert!(part.is_none(), "{name}: a part takes the whole");
        let still = skin.pose(Mat4::IDENTITY, &bent.palette);
        let own = places.iter().map(|(place, spot, ..)| {
            let at = |posed: &Posed| posed.at(*spot).map_or(Vec3::NAN, |own| own.at);
            let own = at(&posed);
            let want = drawn(&tris, &all, *spot).unwrap_or(Vec3::NAN);
            let off = own.distance(want);
            assert!(off < 1e-5, "{name} {near} {place:?}: {off} off");
            own.distance(still.as_ref().map_or(Vec3::NAN, at))
        });
        own.collect::<Vec<f32>>()
    });
    let told: Vec<_> = told.collect();
    let [calm, dented] = told.as_slice() else {
        unreachable!("two frames");
    };
    for ((place, ..), (calm, went)) in places.iter().zip(calm.iter().zip(dented)) {
        assert!(*calm < 1e-5, "{name} {near} {place:?}: {calm} off its pose");
        let went = went / (DEEP * toy.height());
        assert!(went > 0.05, "{name} {near} {place:?}: {went} of its dent");
    }
    places.len()
}

/// What `own` makes of each of `all`, side by side. One that fails fails them all.
pub fn beside<T: Send, O: Send>(
    all: impl IntoIterator<Item = T>,
    own: impl Fn(T) -> O + Sync,
) -> Vec<O> {
    let own = &own;
    std::thread::scope(|scope| {
        let all = all.into_iter();
        let all: Vec<_> = all.map(|one| scope.spawn(move || own(one))).collect();
        let told = all.into_iter().map(ScopedJoinHandle::join);
        told.map(|own| own.unwrap_or_else(|why| resume_unwind(why)))
            .collect()
    })
}

const AT_ONCE: usize = 8;

/// What `own` makes of each number from 0 to `last`, worked out side by side and told in order.
pub fn moments<O: Send>(last: u16, own: impl Fn(u16) -> O + Sync) -> Vec<O> {
    let all: Vec<u16> = (0..=last).collect();
    let parts = all.chunks(all.len().div_ceil(AT_ONCE));
    let told = beside(parts, |part| {
        part.iter().map(|i| own(*i)).collect::<Vec<O>>()
    });
    told.into_iter().flatten().collect()
}

#[test]
fn moments_are_all_told_once_and_in_order() {
    for last in [0, 1, 7, 8, 9, 600] {
        assert!(moments(last, |i| i).into_iter().eq(0..=last), "{last}");
    }
}

#[test]
#[should_panic(expected = "the third fails")]
fn one_failure_among_many_side_by_side_is_told() {
    beside(1..=8, |i| assert!(i != 3, "the third fails"));
}

#[test]
fn every_named_place_is_touched_where_the_dented_skin_has_it() {
    let told = beside(cast(), |(name, toy)| {
        [true, false].map(|near| dent(&name, &toy, near))
    });
    let told: usize = told.into_iter().flatten().sum();
    assert!(told > 250, "only {told} places");
}

#[test]
fn a_very_fine_grain_loses_no_motion_on_either_side() {
    let toy = baked::bare(&Build::default().pattern(Fabric::VELVET.dyed([0.5; 3])));
    let grain = 1e-5;
    let mut recorder = needed(toy.recorder("fine", SECONDS, grain));
    let palette = toy.palette(&idle(), &plain());
    let by = Vec3::new(0.01, 0.02, -0.01);
    let went: Vec<_> = recorder.places().map(|at| [at, at + by]).collect();
    recorder.frame(&palette, SoftLate::default(), &went);
    let motion = recorder.done();
    let calm = SoftFrame::default();
    let pushed = motion.frames.first().unwrap_or(&calm);
    let mut far = [0_u32; 2];
    for near in [true, false] {
        let follower = toy.follower(&motion, near);
        let [was, is] = [&calm, pushed].map(|frame| {
            let bent = follower.bent(&toy, frame, &idle(), &plain());
            follower.vertices(&toy, &bent)
        });
        let rest = toy.meshes(near).iter().flat_map(|mesh| &mesh.vertices);
        for (rest, (was, is)) in rest.zip(was.iter().zip(&is)) {
            let went = Vec3::from(is.at) - Vec3::from(was.at);
            let off = went.distance(by);
            assert!(off < 0.002, "{:?} went {went}", rest.at);
            let most = 32_768.0 * grain;
            for (far, side) in far.iter_mut().zip([1.0, -1.0]) {
                *far += u32::from(rest.at.iter().any(|x| x * side > most));
            }
        }
    }
    assert!(far.iter().all(|far| *far > 100), "{far:?} further out");
}

#[test]
fn a_recorder_refuses_steps_that_no_file_can_tell() {
    let toy = baked::bare(&Build::default().pattern(Fabric::VELVET.dyed([0.5; 3])));
    for (seconds, grain) in [
        (0.0, 0.1),
        (f32::NAN, 0.1),
        (SECONDS, 0.0),
        (SECONDS, -0.1),
        (SECONDS, 1e-10),
        (SECONDS, 1e-40),
    ] {
        let got = toy.recorder("own", seconds, grain);
        let refused = matches!(got, Err(PlushSpecError::MotionNotSound { .. }));
        assert!(refused, "{seconds} and {grain}");
    }
}
