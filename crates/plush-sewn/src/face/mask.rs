use loom_render::{Vec2, Vec3};

use crate::count::{finite, float, mirrored, step};
use crate::face::brows::{Climb, Forehead};
use crate::face::lips::{DROPS, Lips, lips};
use crate::form::field::{Field, hit};
use crate::form::joints::BODY;
use crate::pattern::{Bone, EyeKind, EyeMark, FaceMarks, MouthMark, Piece};
use crate::stuff::Fabric;

pub(crate) const FACE: usize = 12 + COLUMNS * ROWS;
const POINTS: usize = 13;
const PROUD: f32 = 0.55;
pub(super) const DISC: f32 = 0.34;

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
    pub(super) glide: [Vec3; 4],
    pub(super) climb: Climb,
    pub(super) unit: f32,
}

pub(super) const COLUMNS: usize = 5;
pub(crate) const ROWS: usize = 4;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Part {
    Eye,
    Behind,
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
        Part::Behind => 10 + side,
        Part::Upper => 2 + side,
        Part::Lower => 4 + side,
        Part::Brow => 6 + side,
        Part::Corner => 8 + side,
        Part::Lip(column, row) => 12 + column.min(COLUMNS - 1) * ROWS + row.clamp(1, ROWS) - 1,
    }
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
    pub(crate) fn new(
        marks: &FaceMarks,
        field: &Field,
        body: Fabric,
        hair: impl Fn(Vec3) -> f32,
    ) -> Self {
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
        let brow = marks.brow.map_or_else(Vec::new, |brow| {
            let half = Vec2::X * brow.length * 0.5;
            let drop = Vec2::Y * brow.drop * 0.5;
            row(
                [brow.at - half + drop, brow.at + half - drop],
                brow.arch,
                &find,
            )
        });
        let seen = find(marks.eye.at);
        let out = (seen.out + Vec3::Z * 0.45).normalize_or(Vec3::Z);
        let eye = Anchor {
            at: seen.at + out * (raised(&marks.eye) - marks.eye.size * 0.10),
            out,
        };
        let lips = marks.mouth.map(|mouth| sewn_lips(&mouth, &find));
        let forehead = Forehead {
            unit: field.unit,
            pile: standing(body) * field.unit,
            face: &face,
            hair: &|p: Vec3| hair(p).min(hair(mirrored(p))),
            find: &|p: Vec3| find((p - head).truncate()),
        };
        Self {
            marks: *marks,
            glide: glide(&marks.eye, seen, &find),
            eye,
            climb: Climb::new(&brow, marks.brow, &forehead),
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
        let mut d = p.distance(self.disc(self.eye)) - eye.size * 0.5 * backing;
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

    pub(super) fn disc(&self, eye: Anchor) -> Vec3 {
        eye.at - eye.out * raised(&self.marks.eye)
    }

    pub(crate) fn depth(&self) -> f32 {
        match self.marks.eye.kind {
            EyeKind::Bead => 0.82,
            EyeKind::Button => 0.42,
            EyeKind::Painted => 0.22,
        }
    }

    pub(crate) fn narrow(&self) -> f32 {
        match self.marks.eye.kind {
            EyeKind::Painted => 0.74,
            _ => 1.0,
        }
    }
}

fn row([from, to]: [Vec2; 2], bow: f32, find: &impl Fn(Vec2) -> Anchor) -> Vec<Anchor> {
    let places = (0..POINTS).map(|i| {
        let t = float(i) / float(POINTS - 1);
        from.lerp(to, t) + Vec2::Y * (bow * 4.0 * t * (1.0 - t))
    });
    places.map(find).collect()
}

fn sewn_lips(mouth: &MouthMark, find: &impl Fn(Vec2) -> Anchor) -> Lips {
    let half = Vec2::new(mouth.width * 0.5, 0.0);
    let corner = Vec2::Y * mouth.smile;
    let ends = [mouth.at - half + corner, mouth.at + half + corner];
    let cleft = if mouth.cleft > 0.0 {
        row([mouth.at + Vec2::Y * mouth.cleft, mouth.at], 0.0, find)
    } else {
        Vec::new()
    };
    lips(mouth, row(ends, -mouth.smile, find), cleft, find)
}

fn raised(mark: &EyeMark) -> f32 {
    match (mark.kind, mark.backing) {
        (EyeKind::Painted, Some(_)) => mark.size * 0.5 * DISC,
        _ => 0.0,
    }
}

fn standing(body: Fabric) -> f32 {
    body.weave().pile.map_or(0.0, |pile| pile.length * PROUD)
}

fn glide(mark: &EyeMark, seen: Anchor, find: &impl Fn(Vec2) -> Anchor) -> [Vec3; 4] {
    let far = match (mark.kind, mark.backing) {
        (EyeKind::Painted, _) => 0.0,
        (_, Some((_, wide))) => (wide - 1.0).clamp(0.16, 0.5) * 0.42,
        _ => 0.34,
    };
    let far = far * mark.size;
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|way| {
        let by = way * (far * if way.y == 0.0 { 1.0 } else { 0.8 });
        let deep = find(mark.at + by).at.z - seen.at.z;
        by.extend(deep.clamp(-far, far))
    })
}
