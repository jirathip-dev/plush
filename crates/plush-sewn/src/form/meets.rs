use loom_render::Vec3;

use super::solid::Solid;
use crate::count::mirrored;
use crate::pattern::Form;

const TRIES: usize = 256;

impl Solid {
    pub(crate) fn meets(&self, hollow: &Self) -> bool {
        let both = self.piece.pair || hollow.piece.pair;
        let soft = hollow.piece.blend.max(0.0);
        !self.clears(hollow, soft, |v| v) || (both && !self.clears(hollow, soft, mirrored))
    }

    fn clears(&self, other: &Self, gap: f32, turn: impl Fn(Vec3) -> Vec3) -> bool {
        let mut between = self.middle - turn(other.middle);
        for _ in 0..TRIES {
            let next = self.tip(-between) - turn(other.tip(turn(between)));
            if next.dot(between) > gap * between.length() {
                return true;
            }
            let by = next - between;
            let share = -between.dot(by) / by.length_squared().max(1e-12);
            between += by * share.clamp(0.0, 1.0);
            if between.length() <= gap {
                return false;
            }
        }
        false
    }

    fn tip(&self, dir: Vec3) -> Vec3 {
        let world = self.into.inverse();
        let thin = Vec3::new(1.0, 1.0, self.piece.flat);
        let own = world.transpose().transform_vector3(dir) * thin;
        world.transform_point3(self.piece.form.tip(own) * thin)
    }
}

impl Form {
    fn tip(self, v: Vec3) -> Vec3 {
        let ahead = v.normalize_or_zero();
        match self {
            Self::Ball(size) => size * 0.5 * (size * 0.5 * v).normalize_or_zero(),
            Self::Bar { to, from, end } | Self::Pin { to, from, end } => {
                let (near, far) = (ahead * from, to + ahead * end);
                if far.dot(v) > near.dot(v) { far } else { near }
            }
            Self::Block { size, round } => {
                let flat = (size * 0.5 - Vec3::splat(round)).max(Vec3::ZERO);
                flat * v.signum() + ahead * round
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::count::noise;
    use crate::form::solid::placed;
    use crate::pattern::{Bone, Piece};

    #[test]
    fn a_hollow_meets_a_solid_only_if_it_comes_within_its_blend() {
        let any = |i: f32, wide: f32| {
            let part = |salt: f32| noise(Vec3::new(i, salt, i * 0.37) * 5.3) - 0.5;
            Vec3::new(part(0.2), part(7.1), part(13.4)) * wide
        };
        let mut met = 0_u16;
        for i in (0..600_u16).map(f32::from) {
            let bar = Form::Bar {
                to: any(i, 1.6),
                from: 0.02,
                end: 0.05,
            };
            let block = Form::Block {
                size: any(i, 0.8).abs() + 0.05,
                round: 0.02,
            };
            for form in [bar, block] {
                let own = Piece::new(Bone::Head, any(i + 0.3, 0.4), form).turned(any(i, 300.0));
                let own = Solid::new(Piece { pair: false, ..own }, placed(&own));
                let (at, round, soft) = (any(i + 0.6, 1.1), 0.08, 0.03);
                let ball = Piece::ball(Bone::Head, at, Vec3::splat(2.0 * round));
                let ball = Piece {
                    pair: false,
                    ..ball.blend(soft).hollow()
                };
                let gap = own.distance(at) - round - soft;
                let meets = own.meets(&Solid::new(ball, placed(&ball)));
                assert!(
                    gap.abs() < 1e-3 || meets == (gap < 0.0),
                    "{form:?} {at}: {gap}"
                );
                met += u16::from(meets);
            }
        }
        assert!((100..1100).contains(&met), "{met}");
    }
}
