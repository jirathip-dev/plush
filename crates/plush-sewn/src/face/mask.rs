use loom_render::{Mat4, Vec2, Vec3};

use crate::count::{finite, float, mirrored, mix, step};
use crate::face::lips::{DROPS, Lips, lip_columns, lips, parting};
use crate::form::field::{Field, hit};
use crate::form::joints::BODY;
use crate::pattern::FaceMarks;
use crate::pattern::{Bone, Piece};
use plush_loom::Look;

pub(crate) const FACE: usize = 10 + COLUMNS * ROWS;
const CLOSED: f32 = 22.0;
const POINTS: usize = 13;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Anchor {
    pub(crate) at: Vec3,
    pub(crate) out: Vec3,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mask {
    pub(crate) marks: FaceMarks,
    pub(crate) eye: Anchor,
    pub(crate) brow: Vec<Anchor>,
    pub(crate) nose: Option<Anchor>,
    pub(crate) lips: Option<Lips>,
    unit: f32,
}

pub(super) const COLUMNS: usize = 5;
pub(crate) const ROWS: usize = 4;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Part {
    Eye,
    Upper,
    Lower,
    Brow,
    Corner,
    Lip(usize, usize),
}

pub(crate) fn part(part: Part, right: bool) -> usize {
    let side = usize::from(right);
    BODY + match part {
        Part::Eye => side,
        Part::Upper => 2 + side,
        Part::Lower => 4 + side,
        Part::Brow => 6 + side,
        Part::Corner => 8 + side,
        Part::Lip(column, row) => 10 + column.min(COLUMNS - 1) * ROWS + row.clamp(1, ROWS) - 1,
    }
}

fn about(at: Vec3, turn: Mat4) -> Mat4 {
    Mat4::from_translation(at) * turn * Mat4::from_translation(-at)
}

pub(crate) fn mirrored_anchor(anchor: Anchor, right: bool) -> Anchor {
    if right {
        anchor
    } else {
        Anchor {
            at: mirrored(anchor.at),
            out: mirrored(anchor.out),
        }
    }
}

pub(crate) fn axes(anchor: Anchor) -> [Vec3; 3] {
    let aside = Vec3::Y.cross(anchor.out).normalize_or(Vec3::X);
    [aside, anchor.out.cross(aside), anchor.out]
}

impl Mask {
    pub(crate) fn new(marks: &FaceMarks, field: &Field) -> Self {
        let head = field.frame(Bone::Head).w_axis.truncate();
        let on = |piece: &Piece| matches!(piece.bone, Bone::Head | Bone::Jaw) && !piece.loose;
        let face = |p: Vec3| field.some(p, 0.0, on);
        let find = |at: Vec2| {
            let from = head + Vec3::new(finite(at.x, 0.0), finite(at.y, 0.0), 1.6 * field.unit);
            let at =
                hit(from, Vec3::NEG_Z, 2.2 * field.unit, face).unwrap_or(head + at.extend(0.0));
            let out = crate::form::field::slope(at, 0.02 * field.unit, face);
            Anchor { at, out }
        };
        let row = |from: Vec2, to: Vec2, bow: f32| {
            let places = (0..POINTS).map(|i| {
                let t = float(i) / float(POINTS - 1);
                from.lerp(to, t) + Vec2::Y * (bow * 4.0 * t * (1.0 - t))
            });
            places.map(find).collect::<Vec<_>>()
        };
        let brow = marks.brow.map_or_else(Vec::new, |brow| {
            let half = Vec2::X * brow.length * 0.5;
            let drop = Vec2::Y * brow.drop * 0.5;
            row(brow.at - half + drop, brow.at + half - drop, brow.arch)
        });
        let seen = find(marks.eye.at);
        let out = (seen.out + Vec3::Z * 0.45).normalize_or(Vec3::Z);
        let eye = Anchor {
            at: seen.at - out * (marks.eye.size * 0.10),
            out,
        };
        let lips = marks.mouth.map(|mouth| {
            let half = Vec2::new(mouth.width * 0.5, 0.0);
            let corner = Vec2::Y * mouth.smile;
            let curve = row(
                mouth.at - half + corner,
                mouth.at + half + corner,
                -mouth.smile,
            );
            let cleft = if mouth.cleft > 0.0 {
                row(mouth.at + Vec2::Y * mouth.cleft, mouth.at, 0.0)
            } else {
                Vec::new()
            };
            lips(&mouth, curve, cleft, &find)
        });
        Self {
            marks: *marks,
            eye,
            brow,
            nose: marks.nose.map(|nose| find(nose.at)),
            lips,
            unit: field.unit,
        }
    }

    pub(crate) fn bare(&self, p: Vec3) -> f32 {
        let hung = p - Vec3::Y * (0.015 * self.unit);
        self.clear(p).min(self.clear(hung))
    }

    fn clear(&self, p: Vec3) -> f32 {
        let p = p.with_x(p.x.abs());
        let eye = &self.marks.eye;
        let backing = eye.backing.map_or(1.0, |(_, size)| size);
        let mut d = p.distance(self.eye.at) - eye.size * 0.5 * backing;
        if let Some((nose, mark)) = self.nose.zip(self.marks.nose) {
            d = d.min(p.distance(nose.at) - mark.size.x.max(mark.size.y) * 0.5);
        }
        let lips = self
            .lips
            .iter()
            .flat_map(|lips| lips.curve.iter().chain(&lips.cleft));
        for anchor in lips.chain(&self.brow) {
            d = d.min(p.distance(anchor.at) - 0.004 * self.unit);
        }
        for drop in self.lips.iter().flat_map(|lips| &lips.drops) {
            let near = drop.iter().take(DROPS * 2 / 3);
            d = near.fold(d, |d, at| d.min(p.distance(*at)));
        }
        step(0.002, 0.026, d / self.unit)
    }

    pub(crate) fn palette(&self, head: Mat4, look: &Look) -> [Mat4; FACE] {
        let face = look.face;
        let wide = finite(face.eye, 1.0).clamp(0.0, 1.6);
        let blink = finite(look.idle.blink, 0.0).clamp(0.0, 1.0);
        let brow = finite(face.brow, 0.0).clamp(-0.6, 0.6);
        let mouth = finite(face.mouth, 0.0).clamp(0.0, 1.3);
        let cheer = step(0.0, 0.15, brow) * step(0.0, 0.4, mouth);
        let open = mix(wide.min(1.0), wide.clamp(0.94, 1.0), cheer) * (1.0 - blink);
        let mut joints = [head; FACE];
        let mut set = |which: Part, right: bool, own: Mat4| {
            if let Some(slot) = joints.get_mut(part(which, right) - BODY) {
                *slot = head * own;
            }
        };
        for right in [false, true] {
            let side = if right { 1.0 } else { -1.0 };
            let eye = mirrored_anchor(self.eye, right);
            let grown = 1.0 + 0.5 * (wide.max(1.0) - 1.0);
            set(
                Part::Eye,
                right,
                about(eye.at, Mat4::from_scale(Vec3::splat(grown))),
            );
            let less = 1.0 - (1.0 - wide.min(1.0)) * mix(0.12, 0.85, cheer);
            let less = less.min(mix(0.88, 1.0, open));
            set(
                Part::Upper,
                right,
                self.lid(eye, mix(CLOSED, -88.0, open), open, grown),
            );
            set(
                Part::Lower,
                right,
                self.lid(eye, mix(CLOSED, 88.0, less), less, grown),
            );
            let middle = self.brow.get(POINTS / 2).copied().unwrap_or(self.eye);
            let middle = mirrored_anchor(middle, right);
            let (tilt, rise) = scowl(brow, wide);
            let turn = Mat4::from_axis_angle(middle.out, side * tilt);
            let lift = Mat4::from_translation(axes(middle)[1] * (rise * self.unit));
            set(Part::Brow, right, lift * about(middle.at, turn));
            if let Some(lips) = &self.lips {
                let sad = step(1.0, 1.15, wide) * step(0.0, -0.3, brow);
                let pull = Vec3::Y * (lips.lift * (0.8 * cheer - sad));
                set(Part::Corner, right, Mat4::from_translation(pull));
            }
        }
        if let Some(lips) = &self.lips {
            for (column, u) in lip_columns().enumerate() {
                for row in 1..=ROWS {
                    let far = mouth * float(row) / float(ROWS) * parting(u);
                    let pull = lips.drop(column, far);
                    set(Part::Lip(column, row), false, Mat4::from_translation(pull));
                }
            }
        }
        joints
    }

    fn lid(&self, eye: Anchor, degrees: f32, open: f32, grown: f32) -> Mat4 {
        let [aside, up, out] = axes(eye);
        let frame = Mat4::from_cols(
            aside.extend(0.0),
            up.extend(0.0),
            out.extend(0.0),
            eye.at.extend(1.0),
        );
        let deep = Mat4::from_scale(Vec3::new(1.0, 1.0, self.depth()));
        let shrink = grown * mix(1.0, 0.78, step(0.86, 1.0, open));
        let turn =
            Mat4::from_rotation_x(degrees.to_radians()) * Mat4::from_scale(Vec3::splat(shrink));
        frame * deep * turn * deep.inverse() * frame.inverse()
    }

    pub(crate) fn depth(&self) -> f32 {
        match self.marks.eye.kind {
            crate::pattern::EyeKind::Bead => 0.82,
            crate::pattern::EyeKind::Button => 0.42,
            crate::pattern::EyeKind::Painted => 0.22,
        }
    }

    pub(crate) fn narrow(&self) -> f32 {
        match self.marks.eye.kind {
            crate::pattern::EyeKind::Painted => 0.74,
            _ => 1.0,
        }
    }
}

fn scowl(brow: f32, wide: f32) -> (f32, f32) {
    if brow < 0.0 {
        let frown = mix(1.3, -1.1, step(0.72, 1.1, wide));
        (
            -brow * frown,
            brow * mix(0.07, -0.06, step(0.72, 1.1, wide)),
        )
    } else {
        (-brow * 0.45, brow * 0.16)
    }
}
