use loom_render::Vec3;

use super::bone::Bone;
use super::marks::EyeKind;
use super::piece::Piece;
use super::{Pattern, on_skull};
use crate::count::finite;

/// What makes a round head a person's: a button nose, small ears at the sides and painted eyes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Human {
    /// The nose's full size, a share of the head's.
    pub nose: Vec3,
    /// How far under the middle of the head it sits, a share of the head's height.
    pub drop: f32,
    /// An ear's full size, a share of the head's.
    pub ears: Vec3,
}

impl Default for Human {
    fn default() -> Self {
        Self {
            nose: Vec3::new(0.115, 0.095, 0.13),
            drop: 0.085,
            ears: Vec3::new(0.10, 0.20, 0.15),
        }
    }
}

impl Pattern {
    /// Turns a plain head into a person's.
    #[must_use]
    pub fn human(mut self, human: &Human) -> Self {
        let skull = self.skull();
        let share = |v: Vec3| {
            let within = |x: f32| finite(x, 0.1).clamp(0.01, 1.0);
            Vec3::from(v.to_array().map(within)) * skull
        };
        let (nose, ears) = (share(human.nose), share(human.ears));
        let low = finite(human.drop, 0.0).clamp(-0.4, 0.4) * skull.y;
        let front = on_skull(skull, 0.0, -low, skull.z * 0.5).z;
        let tip = Vec3::new(0.0, -low, front + nose.z * 0.12);
        let side = Vec3::new(skull.x * 0.485, -low * 0.8, -skull.z * 0.02);
        self.pieces.extend([
            Piece::ball(Bone::Head, tip, nose).blend(0.05 * skull.y),
            Piece::ball(Bone::Head, side, ears)
                .turned(Vec3::new(-8.0, -18.0, -6.0))
                .blend(0.03 * skull.y),
            Piece::ball(
                Bone::Head,
                side + Vec3::new(ears.x * 0.62, 0.0, ears.z * 0.16),
                ears * Vec3::new(0.62, 0.58, 0.52),
            )
            .blend(0.012 * skull.y)
            .hollow(),
        ]);
        self.face.nose = None;
        self.face.eye.kind = EyeKind::Painted;
        self.face.eye.size = skull.y * 0.205;
        self.face.eye.at.y = 0.0;
        if let Some(mouth) = &mut self.face.mouth {
            mouth.cleft = 0.0;
            (mouth.width, mouth.smile) = (skull.x * 0.17, skull.y * 0.03);
        }
        self
    }
}
