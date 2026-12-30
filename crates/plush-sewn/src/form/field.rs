mod kept;

use loom_render::{Mat4, Vec3};

use crate::count::{float, noise};
use crate::doll::Lathed;
use crate::form::joints::Frames;
use crate::form::solid::{Solid, ellipsoid, placed};
use crate::pattern::{Area, Bone, Pattern, Piece};
pub(crate) use kept::Kept;
use kept::Solids;

const FAR: f32 = 1e3;

#[derive(Clone, Debug)]
pub(crate) struct Field {
    solids: Solids,
    parts: Vec<(Bone, Vec<Solid>)>,
    frames: Vec<(Bone, Mat4)>,
    pub(crate) unit: f32,
}

pub(crate) fn joined(a: f32, b: f32, soft: f32) -> f32 {
    let h = (soft - (a - b).abs()).max(0.0) / soft.max(1e-5);
    a.min(b) - h * h * soft * 0.25
}

pub(crate) fn gathered<'a>(
    d: f32,
    solids: impl Iterator<Item = &'a Solid>,
    p: Vec3,
    more: f32,
) -> f32 {
    solids.fold(d, |d, solid| {
        solid.joined_to(d, p, solid.piece.blend + more)
    })
}

fn parts(solids: &[Solid]) -> Vec<(Bone, Vec<Solid>)> {
    let own = |bone: Bone| {
        let own = solids.iter().filter(move |solid| {
            let piece = &solid.piece;
            piece.bone == bone && !piece.loose && !piece.hollow
        });
        (bone, own.copied().collect())
    };
    Bone::ALL.map(own).to_vec()
}

pub(crate) fn unit(pattern: &Pattern, rest: &Frames) -> f32 {
    let high = rest.origin(Bone::Head, false).y + pattern.skull().y * 0.5;
    (high / 1.45).clamp(0.05, 20.0)
}

impl Field {
    pub(crate) fn new(pattern: &Pattern, rest: &Frames) -> Self {
        let solid = |piece: &Piece| Solid::new(*piece, rest.bone(piece.bone, true) * placed(piece));
        let sound = pattern.pieces.iter().filter(|piece| piece.sound());
        let solids: Vec<Solid> = sound.map(solid).collect();
        Self {
            parts: parts(&solids),
            solids: Solids::new(solids),
            frames: Bone::ALL.map(|bone| (bone, rest.bone(bone, true))).to_vec(),
            unit: unit(pattern, rest),
        }
    }

    pub(crate) fn stout(&self, least: f32) -> Self {
        let stouter = self.solids.all.iter().map(|solid| solid.stouter(least));
        let mut solids: Vec<Solid> = stouter.collect();
        let both = self.solids.all.iter().zip(&solids);
        let grown = both.filter(|(was, now)| was.piece != now.piece);
        let grown: Vec<Bone> = grown.map(|(was, _)| was.piece.bone).collect();
        solids.retain(|Solid { piece, .. }| !(piece.hollow && grown.contains(&piece.bone)));
        Self {
            parts: parts(&solids),
            solids: Solids::new(solids),
            frames: self.frames.clone(),
            unit: self.unit,
        }
    }

    pub(crate) fn some(&self, p: Vec3, more: f32, keep: impl Fn(&Piece) -> bool) -> f32 {
        let kept = self.solids.all.iter().filter(|solid| keep(&solid.piece));
        gathered(FAR, kept, p, more)
    }

    pub(crate) fn distance(&self, p: Vec3) -> f32 {
        self.sewn(p, 0.0, Kept::body)
    }
    pub(crate) fn sewn(&self, p: Vec3, more: f32, pick: impl Fn(&Kept) -> u64) -> f32 {
        self.solids.met(FAR, p, |blend| blend + more, pick)
    }
    pub(crate) fn off(&self, p: Vec3, pick: impl Fn(&Kept) -> u64) -> f32 {
        self.solids.met(FAR, p, |_| 0.0, pick)
    }

    pub(crate) fn from(&self, p: Vec3, keep: impl Fn(&Piece) -> bool) -> f32 {
        let kept = self.solids.all.iter().filter(|solid| keep(&solid.piece));
        kept.filter(|solid| !solid.piece.hollow)
            .fold(FAR, |d, solid| solid.met(d, p, 0.0))
    }

    pub(crate) fn part(&self, bone: Bone, p: Vec3, least: f32) -> f32 {
        let own = self.parts.iter().find(|(own, _)| *own == bone);
        let solids = own.iter().flat_map(|(_, solids)| solids);
        solids.fold(least, |d, solid| solid.met(d, p, 0.0))
    }

    pub(crate) fn seam(&self, p: Vec3, own: impl Fn(Bone) -> bool) -> f32 {
        let here = self.off(p, |kept| kept.solid(kept.that(&own)));
        here - self.off(p, |kept| kept.solid(!kept.that(&own)))
    }

    pub(crate) fn frame(&self, bone: Bone) -> Mat4 {
        let found = self.frames.iter().find(|(own, _)| *own == bone);
        found.map_or(Mat4::IDENTITY, |(_, frame)| *frame)
    }

    pub(crate) fn bounds(&self) -> [Vec3; 2] {
        self.bounds_of(|_| true)
    }

    pub(crate) fn bounds_of(&self, keep: impl Fn(&Piece) -> bool) -> [Vec3; 2] {
        let start = [Vec3::splat(FAR), Vec3::splat(-FAR)];
        let whole = |solid: &&Solid| !solid.piece.hollow && keep(&solid.piece);
        let solid = self.solids.all.iter().filter(whole);
        let [low, high] = solid.fold(start, |[low, high], solid| {
            let [a, b] = solid.around();
            [low.min(a), high.max(b)]
        });
        if low.cmple(high).all() {
            [low, high]
        } else {
            [Vec3::splat(-0.1), Vec3::splat(0.1)]
        }
    }

    pub(crate) fn top(&self) -> f32 {
        let whole = self.solids.all.iter().filter(|solid| !solid.piece.hollow);
        let high = |solid: &Solid| {
            if solid.piece.loose {
                Lathed::new(&solid.piece, &solid.world, self.unit).along(Vec3::Y)
            } else {
                solid.along(Vec3::Y)
            }
        };
        whole.map(high).fold(0.0, f32::max)
    }

    pub(crate) fn area(&self, area: &Area, p: Vec3) -> f32 {
        let on = |bone: Bone, mirror: bool| {
            let p = if mirror { p.with_x(p.x.abs()) } else { p };
            self.frame(bone).inverse().transform_point3(p)
        };
        match area {
            Area::Bone(bone) => self.seam(p, |own| own == *bone),
            Area::Blob { bone, at, size } => {
                let mirror = bone.paired() || at.x > 1e-4;
                let half = (*size * 0.5).max(Vec3::splat(1e-3));
                let own = bone.whole();
                let within = self.seam(p, |bone| bone.whole() == own);
                ellipsoid(on(*bone, mirror) - *at, half).max(within)
            }
            Area::Stripes {
                bone,
                along,
                gap,
                share,
            } => {
                let q = on(*bone, bone.paired());
                let bend = (noise(q * 9.0 / self.unit) - 0.5) * 0.35;
                let turns = q.dot(along.normalize_or(Vec3::Y)) / gap.max(1e-3) + bend;
                let off = (turns - turns.round()).abs() - share.clamp(0.0, 1.0) * 0.5;
                (off * gap).max(self.seam(p, |own| own == *bone))
            }
            Area::Spots { bone, gap, share } => {
                let q = on(*bone, false) / gap.max(1e-3);
                let off = spot(q) - share.clamp(0.0, 1.0) * 0.5;
                (off * gap).max(self.seam(p, |own| own == *bone))
            }
            Area::Both(a, b) => self.area(a, p).max(self.area(b, p)),
            Area::Less(a, b) => self.area(a, p).max(-self.area(b, p)),
        }
    }
}

fn spot(q: Vec3) -> f32 {
    let base = q.floor() - 1.0;
    let near = (0..27_usize).map(|i| {
        let [x, y, z] = [i % 3, (i / 3) % 3, i / 9].map(float);
        let cell = base + Vec3::new(x, y, z);
        let own = |salt: f32| noise((cell + salt) * 7.0);
        let at = cell + Vec3::new(own(0.3), own(11.3), own(23.3));
        (q - at).length() * (0.8 + 0.6 * own(31.3))
    });
    near.fold(FAR, f32::min)
}

pub(crate) fn slope(p: Vec3, h: f32, field: impl Fn(Vec3) -> f32) -> Vec3 {
    let d = |o: Vec3| field(p + o) - field(p - o);
    Vec3::new(d(Vec3::X * h), d(Vec3::Y * h), d(Vec3::Z * h)).normalize_or(Vec3::Y)
}

pub(crate) fn hit(from: Vec3, ray: Vec3, long: f32, field: impl Fn(Vec3) -> f32) -> Option<Vec3> {
    const STEPS: usize = 96;
    let at = |i: usize| from + ray * (long * float(i) / float(STEPS));
    let inside = (0..=STEPS).find(|&i| field(at(i)) < 0.0)?;
    let mut ends = [at(inside.saturating_sub(1)), at(inside)];
    for _ in 0..14 {
        let mid = (ends[0] + ends[1]) * 0.5;
        ends = if field(mid) < 0.0 {
            [ends[0], mid]
        } else {
            [mid, ends[1]]
        };
    }
    Some(ends[1])
}

#[cfg(test)]
mod areas;
#[cfg(test)]
mod tests;
