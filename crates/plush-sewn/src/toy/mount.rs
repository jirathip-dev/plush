use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use crate::toy::Sewn;
use plush_loom::Sockets;

impl Sewn {
    #[must_use]
    pub fn sockets(&self, pose: &PlushRigPose) -> Sockets {
        let shape = &self.doll.tape.shape;
        let at = Sockets::of(shape, pose);
        let sized = |frame: Mat4, wide: f32| frame * Mat4::from_scale(Vec3::splat(wide.max(1e-3)));
        let trunk = shape.torso.size.x;
        Sockets {
            head: sized(at.head, shape.head.skull.x),
            chest: sized(at.chest, trunk),
            shoulders: at.shoulders.map(|frame| sized(frame, shape.arm.size.x)),
            back: sized(at.back, trunk),
            belt: sized(at.belt, trunk),
            hands: at.hands.map(|frame| sized(frame, shape.paw.size.x)),
        }
    }
}
