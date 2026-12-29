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

    pub(super) fn tip(&self, dir: Vec3) -> Vec3 {
        let world = self.into.inverse();
        let thin = Vec3::new(1.0, 1.0, self.piece.flat);
        let own = world.transpose().transform_vector3(dir) * thin;
        world.transform_point3(self.piece.form.tip(own) * thin)
    }
}

impl Form {
    fn tip(self, v: Vec3) -> Vec3 {
        let ahead = v.normalize_or_zero();
        match self.hull() {
            Self::Ball(size) => size * 0.5 * (size * v).normalize_or_zero(),
            Self::Bar { to, from, end } | Self::Pin { to, from, end } => {
                let (near, far) = (ahead * from, to + ahead * end);
                if far.dot(v) > near.dot(v) { far } else { near }
            }
            Self::Block { size, round } => {
                let flat = (size * 0.5 - Vec3::splat(round)).max(Vec3::ZERO);
                flat.copysign(v) + ahead * round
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

    #[cfg(not(target_family = "wasm"))]
    mod property_meets;

    fn lone(at: Vec3, form: Form) -> Piece {
        Piece {
            pair: false,
            ..Piece::new(Bone::Head, at, form)
        }
    }

    fn sewn(piece: Piece) -> Solid {
        Solid::new(piece, placed(&piece))
    }

    #[test]
    fn a_pair_meets_a_hollow_on_either_side() {
        let ball = |x: f32| lone(Vec3::X * x, Form::Ball(Vec3::splat(0.2)));
        let hollow = |x: f32| ball(x).blend(0.0).hollow();
        let pair = |piece| Piece {
            pair: true,
            ..piece
        };
        let meets = |own, hollow| sewn(own).meets(&sewn(hollow));
        assert!(meets(ball(0.5), hollow(0.55)));
        assert!(!meets(ball(0.5), hollow(-0.55)));
        assert!(meets(pair(ball(0.5)), hollow(-0.55)));
        assert!(meets(ball(-0.5), pair(hollow(0.55))));
        assert!(meets(pair(ball(0.5)), pair(hollow(0.55))));
        assert!(!meets(pair(ball(0.5)), pair(hollow(0.9))));
    }

    #[test]
    fn two_solids_just_a_blend_apart_still_meet() {
        let ball = |x: f32| lone(Vec3::X * x, Form::Ball(Vec3::splat(2.0)));
        let hollow = ball(4.0).blend(2.0).hollow();
        assert!(sewn(ball(0.0)).meets(&sewn(hollow)));
        assert!(!sewn(ball(-0.01)).meets(&sewn(hollow)));
    }

    #[test]
    fn a_tip_is_a_point_of_the_skin_that_no_plane_cuts_off() {
        let to = Vec3::new(0.2, -0.3, 0.1);
        let forms = [
            Form::Ball(Vec3::new(0.4, 0.6, 0.8)),
            Form::Bar {
                to,
                from: 0.1,
                end: 0.04,
            },
            Form::Pin {
                to,
                from: 0.1,
                end: 0.04,
            },
            Form::Block {
                size: Vec3::new(0.4, 0.6, 0.8),
                round: 0.05,
            },
        ];
        for (form, flat) in forms
            .into_iter()
            .flat_map(|form| [(form, 1.0), (form, 0.4)])
        {
            let own = lone(Vec3::splat(0.3), form).turned(Vec3::new(20.0, 40.0, -30.0));
            let own = sewn(own.flat(flat));
            for i in (0..40_u16).map(f32::from) {
                let part = |salt: f32| noise(Vec3::new(i, salt, 0.4) * 5.3) - 0.5;
                let dir = Vec3::new(part(0.2), part(7.1), part(13.4)) * 3.0;
                let tip = own.tip(dir);
                assert!(
                    (tip.dot(dir) - own.along(dir)).abs() < 1e-5,
                    "{form:?} {dir}"
                );
                assert!(own.distance(tip).abs() < 1e-5, "{form:?} {dir}");
            }
        }
        let even = Form::Bar {
            to: Vec3::Y,
            from: 0.1,
            end: 0.1,
        };
        assert_eq!(even.tip(Vec3::X), Vec3::X * 0.1);
    }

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
            let pin = Form::Pin {
                to: any(i, 1.6),
                from: 0.05,
                end: 0.02,
            };
            let block = Form::Block {
                size: any(i, 0.8).abs() + 0.05,
                round: 0.02,
            };
            for form in [bar, pin, block] {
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
        assert!((150..1650).contains(&met), "{met}");
    }
}
