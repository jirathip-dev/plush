use std::borrow::Cow;

use loom_render::Vec3;

use super::tip::{end, sewn_to};
use crate::count::{float, mirrored};
use crate::doll::Doll;
use crate::form::field::{Field, hit, slope};
use crate::form::solid::{Solid, placed};
use crate::form::tape::Tape;
use crate::pattern::{Bone, Form, Piece};
use plush_loom::Lump;

const PROUD: f32 = 0.005;
const NEAR: f32 = 1e-3;

fn flipped(piece: &Piece) -> Piece {
    let turn = piece.turn * Vec3::new(1.0, -1.0, -1.0);
    let form = match piece.form {
        Form::Bar { to, from, end } => Form::Bar {
            to: mirrored(to),
            from,
            end,
        },
        Form::Pin { to, from, end } => Form::Pin {
            to: mirrored(to),
            from,
            end,
        },
        form => form,
    };
    Piece {
        at: mirrored(piece.at),
        turn,
        form,
        ..*piece
    }
}

fn on_left(piece: &Piece) -> Option<Piece> {
    if piece.pair {
        Some(*piece)
    } else {
        (!piece.bone.paired()).then(|| flipped(piece))
    }
}

pub(super) fn half(doll: &Doll, left: bool) -> Cow<'_, Doll> {
    let drawn = |piece: &&Piece| {
        let whole = piece.loose && !piece.hollow && piece.sound();
        !whole || !doll.sinks(piece, !(left && piece.pair))
    };
    let own = doll.pattern.pieces.iter().filter(drawn);
    let pieces: Vec<Piece> = if left {
        own.filter_map(on_left).collect()
    } else {
        own.copied().collect()
    };
    if pieces == doll.pattern.pieces {
        return Cow::Borrowed(doll);
    }
    let mut own = doll.clone();
    own.pattern.pieces = pieces;
    own.field = Field::new(&own.pattern, &own.rest);
    own.tape = Tape::new(&own.pattern, &own.field);
    Cow::Owned(own)
}

fn proud(
    field: &Field,
    piece: &Piece,
    others: impl Fn(&Piece) -> bool,
) -> impl Fn(Vec3, Vec3) -> Option<Vec3> {
    let own = Solid::new(*piece, field.frame(piece.bone) * placed(piece));
    move |from, way| {
        let long = own.along(way) - from.dot(way) + NEAR * field.unit;
        let out = hit(from, way, long, |p| -own.distance(p))?;
        (field.some(out, 0.0, &others) > PROUD * field.unit).then_some(out)
    }
}

fn bared(
    doll: &Doll,
    piece: &Piece,
    others: impl Fn(&Piece) -> bool,
) -> impl Iterator<Item = Vec3> {
    let field = &doll.field;
    let frame = field.frame(piece.bone);
    let [last, _] = end(piece);
    let starts = [piece.at, piece.at.midpoint(last), last];
    let mut starts = starts.map(|at| frame.transform_point3(at)).to_vec();
    starts.dedup();
    let around = (0..27_usize).map(|i| {
        let [x, y, z] = [i % 3, (i / 3) % 3, i / 9].map(|n| float(n) - 1.0);
        Vec3::new(x, y, z).normalize_or_zero()
    });
    let around: Vec<Vec3> = around.filter(|way| *way != Vec3::ZERO).collect();
    starts.into_iter().flat_map(move |from| {
        let nearest = slope(from, NEAR * field.unit, |p| field.some(p, 0.0, &others));
        let ways = std::iter::once(nearest).chain(around.clone());
        let proud = proud(field, piece, &others);
        let bare = |way: &Vec3| {
            let whole = |p: Vec3| field.some(p, 0.0, |_| true);
            proud(from, *way).is_some_and(|out| whole(out) < NEAR * field.unit)
        };
        ways.filter(bare).collect::<Vec<_>>()
    })
}

pub(super) fn sideways(doll: &Doll, piece: &Piece) -> Option<Vec3> {
    let others = |other: &Piece| other != piece;
    let frame = doll.field.frame(piece.bone);
    let ways = bared(doll, piece, others);
    let most = ways.max_by(|a, b| a.x.total_cmp(&b.x))?;
    let from = frame.transform_point3(piece.at);
    let side = proud(&doll.field, piece, others)(from, Vec3::X);
    let way = side.map_or(most, |_| Vec3::X);
    Some(frame.inverse().transform_vector3(way))
}

pub(super) fn exposed(doll: &Doll, piece: &Piece, others: impl Fn(&Piece) -> bool) -> bool {
    bared(doll, piece, others).next().is_some()
}

pub(super) fn bulk(doll: &Doll, bone: Bone, whole: Lump) -> Lump {
    let own = sewn_to(&doll.pattern, bone).filter(|piece| !piece.loose);
    let mut kept: Vec<Piece> = own.copied().collect();
    let mut least_first = kept.clone();
    least_first.sort_by(|a, b| a.form.reach().1.total_cmp(&b.form.reach().1));
    for piece in least_first {
        let covers = |other: &Piece| other.bone != bone || kept.contains(other);
        if !exposed(doll, &piece, |other| *other != piece && covers(other)) {
            kept.retain(|other| *other != piece);
        }
    }
    if kept.is_empty() {
        return whole;
    }
    doll.pattern.lump(|piece| kept.contains(piece))
}

pub(super) fn shown(doll: &Doll, bone: Bone) -> bool {
    let mut own = sewn_to(&doll.pattern, bone);
    own.any(|piece| exposed(doll, piece, |other| other.bone != bone))
}
