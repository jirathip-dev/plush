use loom_render::{Mat4, Vec3};

use crate::articulated::PartShape;
use crate::{BodyShape, Layer, Lump};

/// Simple generated equipment, sized to the wearer. Each fits the layer it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gear {
    Cap,
    Helm,
    Vest,
    Pauldrons,
    Cloak,
    Pack,
    Belt,
    Shield,
    Staff,
    Host,
}

/// Which colour a piece takes from the host's palette for its layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    Main,
    Trim,
}

/// One posed piece of generated equipment, drawn as an [`crate::ArticulatedPart`] is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornPart {
    pub layer: Layer,
    pub tone: Tone,
    pub shape: PartShape,
    pub local: Mat4,
    pub size: Vec3,
}

type Piece = (Tone, Lump, PartShape);

fn ball(tone: Tone, at: Vec3, size: Vec3) -> Piece {
    (tone, Lump { at, size }, PartShape::Ellipsoid)
}

fn block(tone: Tone, at: Vec3, size: Vec3) -> Piece {
    (tone, Lump { at, size }, PartShape::RoundedBox)
}

impl Gear {
    pub(crate) fn pieces(self, body: &BodyShape) -> Vec<Piece> {
        use Tone::{Main, Trim};
        let (skull, hat, torso) = (body.head.skull, body.head.hat, body.torso.size);
        let v = Vec3::new;
        match self {
            Self::Cap => vec![
                ball(Main, v(0.0, 0.02, 0.0), skull * v(0.80, 0.36, 0.80)),
                ball(Trim, v(0.0, -0.02, 0.0), skull * v(0.98, 0.10, 0.98)),
            ],
            Self::Helm => vec![
                ball(
                    Main,
                    v(0.0, skull.y * 0.28 - hat.y, -hat.z),
                    skull * v(1.05, 0.62, 1.05),
                ),
                block(
                    Trim,
                    v(0.0, skull.y * 0.58 - hat.y, -hat.z),
                    skull * v(0.08, 0.16, 0.70),
                ),
            ],
            Self::Vest => vest(body),
            Self::Pauldrons => {
                let round = body.arm.size.x;
                vec![
                    ball(Main, v(0.0, 0.0, 0.0), v(1.5, 0.95, 1.5) * round),
                    ball(Trim, v(0.0, -0.18 * round, 0.0), v(1.6, 0.35, 1.6) * round),
                ]
            }
            Self::Cloak => cloak(torso),
            Self::Pack => {
                let (at, size) = (v(0.0, -0.12, -0.10), torso * v(0.60, 0.46, 0.34));
                let flap = v(0.0, size.y * 0.32, -0.02);
                vec![
                    block(Main, at, size),
                    block(Trim, at + flap, size * v(1.06, 0.40, 1.06)),
                ]
            }
            Self::Belt => belt(body),
            Self::Shield => vec![
                ball(Main, v(0.0, 0.0, 0.10), v(0.54, 0.60, 0.10)),
                ball(Trim, v(0.0, 0.0, 0.14), v(0.18, 0.18, 0.12)),
            ],
            Self::Staff => vec![
                block(Main, v(0.0, 0.0, 0.0), v(0.06, 0.06, 1.30)),
                ball(Trim, v(0.0, 0.0, 0.70), Vec3::splat(0.16)),
            ],
            Self::Host => Vec::new(),
        }
    }
}

fn depth(body: &BodyShape) -> (f32, f32) {
    let half = body.torso.size.z * 0.5;
    (half.max(body.belly.at.z + body.belly.size.z * 0.5), half)
}

fn cloak(torso: Vec3) -> Vec<Piece> {
    let fall = |down: f32, size: Vec3| {
        let at = Vec3::new(0.0, -torso.y * down, -0.05);
        ball(Tone::Main, at, torso * size)
    };
    let collar = Vec3::new(0.80, 0.16, 0.22);
    vec![
        ball(Tone::Trim, Vec3::Z * 0.02, torso * collar),
        fall(0.30, Vec3::new(0.94, 0.72, 0.18)),
        fall(0.56, Vec3::new(1.06, 0.56, 0.18)),
    ]
}

fn vest(body: &BodyShape) -> Vec<Piece> {
    let torso = body.torso.size;
    let (front, back) = depth(body);
    let up = 0.35_f32;
    let socket = Vec3::new(0.0, torso.y * 0.5 * up, back * (1.0 - up * up).sqrt());
    let at = Vec3::new(0.0, torso.y * 0.08, (front - back) * 0.5) - socket;
    let size = Vec3::new(torso.x * 1.06, torso.y * 0.80, (front + back) * 1.06);
    let badge = Vec3::new(0.0, 0.0, at.z + size.z * 0.48);
    let round = torso.x * 0.20;
    vec![
        ball(Tone::Main, at, size),
        ball(Tone::Trim, badge, Vec3::new(round, round, 0.08)),
    ]
}

fn belt(body: &BodyShape) -> Vec<Piece> {
    let torso = body.torso.size;
    let (front, back) = depth(body);
    let band = Vec3::new(torso.x * 0.96, torso.y * 0.16, front + back);
    let mid = Vec3::new(0.0, 0.0, (front - back) * 0.5);
    let buckle = Vec3::new(0.0, 0.0, front);
    vec![
        ball(Tone::Main, mid, band),
        block(Tone::Trim, buckle, Vec3::new(0.13, 0.11, 0.05)),
    ]
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_gear;
}
