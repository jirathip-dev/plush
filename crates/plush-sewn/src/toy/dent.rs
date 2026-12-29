use loom_render::{Mat4, Skin, Vec3, Vertex};
use plushspec::SoftField;

use super::fit;
use super::stiff::Stiff;
use crate::count::float;
use crate::face::FACE;
use crate::form::joints::BODY;

const FURTHEST: Vec3 = Vec3::splat(1e5);
const OPPOSITE: f64 = 1e-12;
const LEAST: f32 = 1e-4;
const SLIGHT: f64 = 1e-4;

pub(super) type Grip = Vec<(usize, f32)>;

#[derive(Clone, Debug)]
pub(super) struct Dent {
    field: SoftField,
    half: f32,
    parts: Vec<Mat4>,
}

pub(super) fn close(field: &SoftField, half: f32, at: Vec3) -> bool {
    let ways = [Vec3::X, Vec3::Y, Vec3::Z].map(|way| way * half);
    let around = ways.into_iter().flat_map(|way| [at + way, at - way]);
    let mut all = std::iter::once(at).chain(around);
    all.any(|at| field.reaches(at.to_array()))
}

fn bone(joint: u8) -> usize {
    usize::from(joint)
}

fn on_face(joint: u8) -> bool {
    (BODY..BODY + FACE).contains(&bone(joint))
}

pub(super) fn bent(skin: &Skin, joint: impl Fn(u8) -> Mat4) -> Mat4 {
    let pulls = skin.joints.into_iter().zip(skin.weights);
    let pulls = pulls.filter(|(_, share)| *share > 0.0);
    pulls.map(|(own, share)| joint(own) * share).sum()
}

fn turned(from: Vec3, to: Vec3) -> Mat4 {
    let [from, to] = [from, to].map(|way| way.as_dvec3().normalize_or_zero());
    let (across, cos) = (from.cross(to), from.dot(to));
    let axis = if across.length() > OPPOSITE {
        across.normalize()
    } else if cos < 0.0 {
        from.any_orthonormal_vector()
    } else {
        return Mat4::IDENTITY;
    };
    let column = |way: Vec3| {
        let way = way.as_dvec3();
        let own = way * cos + across.cross(way) + axis * (axis.dot(way) * (1.0 - cos));
        own.as_vec3().extend(0.0)
    };
    let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(column);
    Mat4::from_cols(x, y, z, Vec3::ZERO.extend(1.0))
}

impl Dent {
    pub(super) fn new(field: SoftField, grain: f32, stiff: &[Stiff]) -> Self {
        let mut own = Self {
            field,
            half: grain * 0.5,
            parts: Vec::new(),
        };
        own.parts = stiff.iter().map(|part| own.held(part)).collect();
        own
    }

    fn by(&self, at: Vec3) -> Vec3 {
        let by = Vec3::from(self.field.at(at.to_array()));
        by.clamp(-FURTHEST, FURTHEST)
    }

    fn across(&self, at: Vec3, way: Vec3) -> Vec3 {
        let off = way * self.half;
        way + (self.by(at + off) - self.by(at - off)) / (self.half * 2.0)
    }

    fn soft(&self, at: Vec3, out: Vec3) -> (Vec3, Vec3) {
        if !close(&self.field, self.half, at) {
            return (Vec3::ZERO, out);
        }
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|way| self.across(at, way));
        let faces = y.cross(z) * out.x + z.cross(x) * out.y + x.cross(y) * out.z;
        (self.by(at), faces.normalize_or(out))
    }

    fn held(&self, part: &Stiff) -> Mat4 {
        let seat = &part.seat;
        if !seat.iter().any(|at| close(&self.field, self.half, *at)) {
            return Mat4::IDENTITY;
        }
        let count = float(seat.len().max(1));
        let went: Vec<Vec3> = seat.iter().map(|at| self.by(*at)).collect();
        let by = went.iter().map(|by| *by / count).sum::<Vec3>();
        let offs = seat.iter().map(|at| *at - part.middle);
        let wide = offs.clone().map(|off| off.length_squared() / count);
        let whole = 1.0 / f64::from(wide.sum::<f32>().max(LEAST * LEAST));
        let seats = offs.zip(&went);
        let seats = seats.map(|(off, went)| ([off, off + (*went - by)], whole));
        let (x, y) = part.out.any_orthonormal_pair();
        let around = seat.iter().flat_map(|at| {
            let way = |way: Vec3| ([way, self.across(*at, way)], SLIGHT);
            [way(x), way(y)]
        });
        about(part.middle, by, fit::turn(seats.chain(around)))
    }

    pub(super) fn stiff(&self, part: usize, skin: &Skin, palette: &[Mat4]) -> Mat4 {
        let [own, under, still] = joints(skin, palette);
        let part = self.parts.get(part).copied().unwrap_or_default();
        if part == Mat4::IDENTITY {
            return own;
        }
        under * part * still
    }

    pub(super) fn vertex(
        &self,
        vertex: &Vertex,
        skin: &Skin,
        grip: &Grip,
        palette: &[Mat4],
    ) -> Mat4 {
        let (at, out) = (Vec3::from(vertex.at), Vec3::from(vertex.normal));
        let [own, under, still] = joints(skin, palette);
        let from = still.transform_point3(at);
        let (by, faces) = self.soft(at, out);
        let free = 1.0 - grip.iter().map(|(_, share)| share).sum::<f32>();
        let held = |part: &usize| self.parts.get(*part).copied().unwrap_or_default();
        let held = grip.iter().map(|(part, share)| held(part) * *share);
        let dent = about(from, by, turned(out, faces)) * free + held.sum::<Mat4>();
        if dent == Mat4::IDENTITY {
            return own;
        }
        under * dent * still
    }
}

fn about(at: Vec3, by: Vec3, turn: Mat4) -> Mat4 {
    if turn == Mat4::IDENTITY {
        return Mat4::from_translation(by);
    }
    Mat4::from_translation(at + by) * turn * Mat4::from_translation(-at)
}

fn joints(skin: &Skin, palette: &[Mat4]) -> [Mat4; 3] {
    let joint = |own: usize| palette.get(own).copied().unwrap_or(Mat4::IDENTITY);
    let own = bent(skin, |pull| joint(bone(pull)));
    let pulls = skin.joints.into_iter().zip(skin.weights);
    if !pulls
        .into_iter()
        .any(|(pull, share)| share > 0.0 && on_face(pull))
    {
        return [own, own, Mat4::IDENTITY];
    }
    let head = crate::form::joints::joint(crate::pattern::Bone::Head, false);
    let under = bent(skin, |pull| {
        joint(if on_face(pull) { head } else { bone(pull) })
    });
    [own, under, under.inverse() * own]
}

#[cfg(test)]
mod tests;
