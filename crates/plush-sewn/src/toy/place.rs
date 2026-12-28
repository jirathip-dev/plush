use loom_render::{Vec2, Vec3};

use super::Probe;
use super::half::{bulk, exposed, half, shown, sideways};
use super::probe::met;
use super::tip::{end, sewn_to, tip};
use crate::count::slot as slot_of;
use crate::doll::Doll;
use crate::form::field::hit;
use crate::form::solid::{Solid, placed};
use crate::form::weigh::ANKLE;
use crate::needle::goods::SewnMesh;
use crate::pattern::{Bone, Form, Pattern, Piece};

const PROUD: f32 = 1.02;
const BALL: [f32; 5] = [0.20, 0.25, 0.30, 0.35, 0.40];

/// A place every toy has if its pattern has that part. The nose is its tip, or that of a beak or snout without one; the cheeks are where the blush is, or would be; a palm is the side of the paw that holds, a sole is under the ball of the foot, clear of the bend of the ankle, and an ear is its tip, or the outside of one at the side of the head. Left and right are those of `arm_l` and `arm_r` in a pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Place {
    Nose,
    LeftCheek,
    RightCheek,
    LeftPalm,
    RightPalm,
    LeftSole,
    RightSole,
    Belly,
    Back,
    LeftEar,
    RightEar,
    TailTip,
}

impl Place {
    pub const ALL: [Self; 12] = [
        Self::Nose,
        Self::LeftCheek,
        Self::RightCheek,
        Self::LeftPalm,
        Self::RightPalm,
        Self::LeftSole,
        Self::RightSole,
        Self::Belly,
        Self::Back,
        Self::LeftEar,
        Self::RightEar,
        Self::TailTip,
    ];

    /// What loom's `Touchable::named` knows it by.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nose => "nose",
            Self::LeftCheek => "left cheek",
            Self::RightCheek => "right cheek",
            Self::LeftPalm => "left palm",
            Self::RightPalm => "right palm",
            Self::LeftSole => "left sole",
            Self::RightSole => "right sole",
            Self::Belly => "belly",
            Self::Back => "back",
            Self::LeftEar => "left ear",
            Self::RightEar => "right ear",
            Self::TailTip => "tail tip",
        }
    }

    pub(super) fn probes(doll: &Doll) -> impl Iterator<Item = (Self, Probe, Option<f32>)> {
        let sides = [false, true].map(|left| half(doll, left));
        Self::ALL.into_iter().filter_map(move |place| {
            let [right, left] = &sides;
            let Some(twin) = place.twin() else {
                let (probe, most) = place.probe(right)?;
                return Some((place, probe, most));
            };
            let (probe, most) = twin.probe(left)?;
            Some((place, probe.left(), most))
        })
    }

    const fn twin(self) -> Option<Self> {
        match self {
            Self::LeftCheek => Some(Self::RightCheek),
            Self::LeftPalm => Some(Self::RightPalm),
            Self::LeftSole => Some(Self::RightSole),
            Self::LeftEar => Some(Self::RightEar),
            _ => None,
        }
    }

    fn probe(self, doll: &Doll) -> Option<(Probe, Option<f32>)> {
        let shape = &doll.tape.shape;
        let trunk = |up: f32, way: Vec3| {
            let torso = bulk(doll, Bone::Hips, shape.torso);
            let at = torso.at + Vec3::Y * (torso.size.y * up);
            Some(Probe::new(Bone::Hips, at, way))
        };
        if !shown(doll, self.part()) {
            return None;
        }
        let probe = match self {
            Self::TailTip => return ended(doll, Bone::Tail, Vec3::NEG_Z),
            Self::LeftEar | Self::RightEar if shown(doll, Bone::Ear) => {
                return ended(doll, Bone::Ear, Vec3::Y);
            }
            Self::LeftEar | Self::RightEar => side_ear(doll),
            Self::Nose => nose(doll),
            Self::LeftCheek | Self::RightCheek => Some(cheek(&doll.pattern)),
            Self::LeftPalm | Self::RightPalm => Some(Probe::new(Bone::Fore, shape.paw.at, Vec3::Z)),
            Self::LeftSole | Self::RightSole => Some(sole(doll)),
            Self::Belly => trunk(0.0, Vec3::Z),
            Self::Back => trunk(0.15, Vec3::NEG_Z),
        };
        Some((probe?, None))
    }

    const fn part(self) -> Bone {
        match self {
            Self::Nose | Self::LeftCheek | Self::RightCheek | Self::LeftEar | Self::RightEar => {
                Bone::Head
            }
            Self::LeftPalm | Self::RightPalm => Bone::Fore,
            Self::LeftSole | Self::RightSole => Bone::Foot,
            Self::Belly | Self::Back => Bone::Hips,
            Self::TailTip => Bone::Tail,
        }
    }
}

impl AsRef<str> for Place {
    fn as_ref(&self) -> &str {
        self.name()
    }
}

fn ended(doll: &Doll, bone: Bone, usual: Vec3) -> Option<(Probe, Option<f32>)> {
    let (probe, most) = tip(doll, bone, usual)?;
    Some((probe, Some(most)))
}

fn sole(doll: &Doll) -> Probe {
    let foot = bulk(doll, Bone::Foot, doll.tape.shape.foot);
    let frame = doll.rest.bone(Bone::Foot, true);
    let ahead = |share: f32| foot.at + Vec3::Z * (foot.size.z * share);
    let follows = |share: &f32| {
        let low = 0.5 * (1.0 - 4.0 * share * share).sqrt();
        let under = ahead(*share) - Vec3::Y * (foot.size.y * low);
        let own = |bone| bone == Bone::Foot;
        doll.field.seam(frame.transform_point3(under), own) < -ANKLE * doll.field.unit
    };
    let [.., last] = BALL;
    let share = BALL.into_iter().find(follows).unwrap_or(last);
    Probe::new(Bone::Foot, ahead(share), Vec3::NEG_Y)
}

pub(super) fn soles(doll: &Doll, drawn: &[SewnMesh]) -> [Vec3; 2] {
    let mut soles = [Vec3::ZERO; 2];
    for (place, probe, _) in Place::probes(doll) {
        let slot = match place {
            Place::LeftSole => &mut soles[0],
            Place::RightSole => &mut soles[1],
            _ => continue,
        };
        let Some([from, way]) = probe.ray(&doll.rest) else {
            continue;
        };
        let limb = probe.limb();
        let on = |mesh: &SewnMesh| {
            let (tris, _) = mesh.indices.as_chunks::<3>();
            let far = tris.iter().filter_map(|tri| {
                let at = |corner: u32| {
                    mesh.vertices
                        .get(slot_of(corner))
                        .map(|own| Vec3::from(own.at))
                };
                let [a, b, c] = tri.map(at);
                let (far, _) = met([a?, b?, c?], [from, way])?;
                let skin = mesh.skins.get(slot_of(tri[0]))?;
                limb.has(usize::from(skin.joints[0])).then_some(far)
            });
            far.fold(0.0, f32::max)
        };
        let far = drawn.iter().map(on).fold(0.0, f32::max);
        let foot = doll.rest.bone(Bone::Foot, place == Place::RightSole);
        *slot = foot.inverse().transform_point3(from + way * far);
    }
    soles
}

fn side_ear(doll: &Doll) -> Option<Probe> {
    let pattern = &doll.pattern;
    let (head, skull) = (pattern.head()?, pattern.skull());
    let middle = Solid::new(*head, placed(head)).middle();
    let level = |piece: &&Piece| {
        let round = matches!(piece.form, Form::Ball(_) | Form::Block { .. });
        let off = piece.at - middle;
        round && off.x > 0.4 * skull.x && off.y.abs() < 0.35 * skull.y
    };
    let reach = |piece: &Piece| Solid::new(*piece, placed(piece)).along(Vec3::X);
    let sides = sewn_to(pattern, Bone::Head).filter(level);
    let ears = sides.filter_map(|piece| Some((piece, sideways(doll, piece)?)));
    let (ear, way) = ears.max_by(|(a, _), (b, _)| reach(a).total_cmp(&reach(b)))?;
    Some(Probe::new(Bone::Head, ear.at, way))
}

fn cheek(pattern: &Pattern) -> Probe {
    let skull = pattern.skull();
    let blush = pattern.face.blush.map(|blush| blush.at);
    let at = blush.unwrap_or_else(|| Vec2::new(0.34 * skull.x, -0.12 * skull.y));
    Probe::new(Bone::Head, at.extend(0.0), Vec3::Z)
}

fn nose(doll: &Doll) -> Option<Probe> {
    if let Some(nose) = doll.mask.nose {
        let head = doll.rest.bone(Bone::Head, false).inverse();
        let at = head.transform_point3(nose.at);
        return Some(Probe::new(Bone::Head, at, Vec3::Z));
    }
    let (head, skull) = (doll.pattern.head()?, doll.pattern.skull());
    let ahead = |piece: &Piece| Solid::new(*piece, placed(piece)).along(Vec3::Z);
    let own = Solid::new(*head, placed(head));
    let front = ahead(head) + 0.5 * (PROUD - 1.0) * skull.z;
    let middle = |piece: &&Piece| {
        let off = piece.at - own.middle();
        let level = !piece.pair && piece.at.x.abs() < 1e-3 && off.y.abs() < 0.5 * skull.y;
        let proud = ahead(piece) > front || juts(piece, &own, skull);
        level && proud && exposed(doll, piece, |other| other != *piece)
    };
    let proud = sewn_to(&doll.pattern, Bone::Head).skip(1).filter(middle);
    let piece = proud.max_by(|a, b| ahead(a).total_cmp(&ahead(b)))?;
    let [at, way] = forward(piece);
    Some(Probe::new(Bone::Head, at, way))
}

fn forward(piece: &Piece) -> [Vec3; 2] {
    let [at, along] = end(piece);
    let along = along.normalize_or(Vec3::Z);
    [at, if along.z > 0.0 { along } else { Vec3::Z }]
}

fn juts(piece: &Piece, head: &Solid, skull: Vec3) -> bool {
    let own = Solid::new(*piece, placed(piece));
    let [at, way] = forward(piece);
    let long = own.around().map(|corner| corner.distance(at));
    let out = hit(at, way, long[0].max(long[1]), |p| -own.distance(p));
    out.is_some_and(|out| {
        let off = (out - head.middle()) / skull;
        off.z > 0.5 * off.y.abs() && head.distance(out) > 0.5 * (PROUD - 1.0) * skull.z
    })
}
