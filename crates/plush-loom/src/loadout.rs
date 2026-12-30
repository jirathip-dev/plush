use std::collections::BTreeMap;

use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use crate::articulated::frame_mat4;
use crate::{BodyShape, Gear, WornPart};

/// Where equipment is worn, one piece to a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    Head,
    Chest,
    Shoulders,
    Back,
    Belt,
    HandLeft,
    HandRight,
}

impl Layer {
    pub const ALL: [Self; 7] = [
        Self::Head,
        Self::Chest,
        Self::Shoulders,
        Self::Back,
        Self::Belt,
        Self::HandLeft,
        Self::HandRight,
    ];
}

/// The posed attachment transforms of one figure, in its own space, for pieces a host draws itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sockets {
    pub head: Mat4,
    pub chest: Mat4,
    pub shoulders: [Mat4; 2],
    pub back: Mat4,
    pub belt: Mat4,
    pub hands: [Mat4; 2],
}

impl Sockets {
    #[must_use]
    pub fn of(shape: &BodyShape, pose: &PlushRigPose) -> Self {
        let sk = shape.rig.skeleton(pose, 0.0, 0.0);
        let hips = frame_mat4(&sk.hips);
        let half = shape.torso.size * 0.5;
        let on = |up: f32, out: f32| {
            let across = (1.0 - up * up).max(0.0).sqrt();
            let at = shape.torso.at + Vec3::new(0.0, half.y * up, half.z * across * out);
            hips * Mat4::from_translation(at)
        };
        Self {
            head: frame_mat4(&sk.head) * Mat4::from_translation(shape.head.hat),
            chest: on(0.35, 1.0),
            shoulders: sk.arm.each_ref().map(frame_mat4),
            back: on(0.45, -1.0),
            belt: on(-0.45, 0.0),
            hands: sk
                .fore
                .each_ref()
                .map(|fore| frame_mat4(fore) * Mat4::from_translation(shape.grip)),
        }
    }

    /// A layer's transform, or the left and right one for the shoulders.
    #[must_use]
    pub const fn at(&self, layer: Layer) -> &[Mat4] {
        match layer {
            Layer::Head => std::slice::from_ref(&self.head),
            Layer::Chest => std::slice::from_ref(&self.chest),
            Layer::Shoulders => &self.shoulders,
            Layer::Back => std::slice::from_ref(&self.back),
            Layer::Belt => std::slice::from_ref(&self.belt),
            Layer::HandLeft => std::slice::from_ref(&self.hands[0]),
            Layer::HandRight => std::slice::from_ref(&self.hands[1]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Worn {
    gear: Gear,
    hidden: bool,
}

/// What a figure wears on each layer, and which layers show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    worn: BTreeMap<Layer, Worn>,
}

impl Loadout {
    /// Puts `gear` on `layer`, shown, in place of what was there.
    pub fn wear(&mut self, layer: Layer, gear: Gear) {
        let hidden = false;
        self.worn.insert(layer, Worn { gear, hidden });
    }

    /// Takes a layer's gear off and returns it.
    pub fn remove(&mut self, layer: Layer) -> Option<Gear> {
        self.worn.remove(&layer).map(|worn| worn.gear)
    }

    /// Shows or hides a worn layer. An empty layer stays empty.
    pub fn show(&mut self, layer: Layer, shown: bool) {
        if let Some(worn) = self.worn.get_mut(&layer) {
            worn.hidden = !shown;
        }
    }

    /// The gear a layer shows now, if any.
    #[must_use]
    pub fn visible(&self, layer: Layer) -> Option<Gear> {
        let worn = self.worn.get(&layer)?;
        (!worn.hidden).then_some(worn.gear)
    }

    /// The generated pieces of every visible layer, posed with the figure and sized to its shape.
    #[must_use]
    pub fn parts(&self, shape: &BodyShape, pose: &PlushRigPose) -> Vec<WornPart> {
        let sockets = Sockets::of(shape, pose);
        let mut parts = Vec::new();
        for layer in Layer::ALL {
            let Some(gear) = self.visible(layer) else {
                continue;
            };
            for socket in sockets.at(layer) {
                for (tone, lump, form) in gear.pieces(shape) {
                    parts.push(WornPart {
                        layer,
                        tone,
                        shape: form,
                        local: *socket * Mat4::from_translation(lump.at),
                        size: lump.size,
                    });
                }
            }
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_loadout;
}
