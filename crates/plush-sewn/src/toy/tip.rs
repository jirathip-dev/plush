use loom_render::Vec3;

use super::Probe;
use super::half::exposed;
use crate::doll::Doll;
use crate::form::field::{hit, slope};
use crate::form::solid::{Solid, placed};
use crate::pattern::{Bone, Form, Pattern, Piece};

const JOINED: f32 = 1e-3;
const CLEAR: f32 = 0.02;

#[derive(Clone, Copy, Debug)]
struct End {
    at: Vec3,
    along: Vec3,
    reach: f32,
    seen: bool,
}

#[derive(Clone, Copy, Debug)]
struct Way {
    out: Vec3,
    most: Option<f32>,
}

pub(super) fn sewn_to(pattern: &Pattern, bone: Bone) -> impl Iterator<Item = &Piece> {
    let whole = move |piece: &&Piece| piece.bone == bone && !piece.hollow && piece.sound();
    pattern.pieces.iter().filter(whole)
}

pub(super) fn end(piece: &Piece) -> [Vec3; 2] {
    let to = match piece.form {
        Form::Bar { to, .. } | Form::Pin { to, .. } => to,
        Form::Ball(_) | Form::Block { .. } => Vec3::ZERO,
    };
    let own = placed(piece);
    let to = to * Vec3::new(1.0, 1.0, piece.flat);
    [own.transform_point3(to), own.transform_vector3(to)]
}

fn last(pattern: &Pattern, bone: Bone, bare: impl Fn(&Piece) -> bool) -> Option<End> {
    let mut ends: Vec<End> = Vec::new();
    for piece in sewn_to(pattern, bone) {
        let [at, along] = end(piece);
        let on = |before: &&End| before.at.distance(piece.at) < JOINED;
        let (reach, before, joined) = match ends.iter().rev().find(on) {
            Some(before) => (before.reach + along.length(), before.along, before.seen),
            None => (at.length(), Vec3::ZERO, false),
        };
        let along = if along == Vec3::ZERO { before } else { along };
        let seen = joined || bare(piece);
        ends.push(End {
            at,
            along,
            reach,
            seen,
        });
    }
    let seen = ends.into_iter().filter(|end| end.seen);
    seen.max_by(|a, b| a.reach.total_cmp(&b.reach))
}

fn way(doll: &Doll, bone: Bone, at: Vec3, out: Vec3) -> Way {
    let field = &doll.field;
    let whole = |p: Vec3| field.some(p, 0.0, |_| true);
    let left = hit(at, out, field.unit, |p| -whole(p));
    let left = left.unwrap_or(at + out * field.unit);
    let met = hit(left, out, field.unit, whole);
    let (skin, next) = (left.distance(at), met.map(|met| met.distance(at)));
    let frame = field.frame(bone);
    let own = sewn_to(&doll.pattern, bone).map(|piece| Solid::new(*piece, frame * placed(piece)));
    let own = own.filter(|solid| solid.distance(at) < JOINED);
    let own = own.map(|solid| solid.along(out) - at.dot(out));
    let most = next.map_or(f32::INFINITY, |next| f32::midpoint(skin, next));
    let clear = CLEAR * field.unit;
    let open = skin < own.fold(0.0, f32::max) + clear && most > skin + clear;
    let most = open.then_some(most);
    Way { out, most }
}

pub(super) fn tip(doll: &Doll, bone: Bone, usual: Vec3) -> Option<(Probe, f32)> {
    let alone = |piece: &Piece| exposed(doll, piece, |other| other != piece);
    let off = |piece: &Piece| exposed(doll, piece, |other| other.bone != bone);
    let end = last(&doll.pattern, bone, alone);
    let end = end.or_else(|| last(&doll.pattern, bone, off))?;
    let frame = doll.field.frame(bone);
    let at = frame.transform_point3(end.at);
    let ahead = end.along.normalize_or(end.at.normalize_or(usual));
    let ahead = way(doll, bone, at, frame.transform_vector3(ahead));
    let best = if ahead.most.is_some() {
        ahead
    } else {
        let own = |piece: &Piece| piece.bone == bone && self::end(piece)[0] == end.at;
        let others = |p: Vec3| doll.field.from(p, |piece| !own(piece));
        way(doll, bone, at, slope(at, JOINED * doll.field.unit, others))
    };
    let out = frame.inverse().transform_vector3(best.out);
    Some((Probe::new(bone, end.at, out), best.most.unwrap_or(0.0)))
}
