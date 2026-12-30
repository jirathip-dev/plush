use loom_render::Vec3;

use super::standard::lump;
use super::{BodyShape, HeadShape, Lump};

/// Biped body shapes over the standard skeleton's joints, so one pose fits them all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Species {
    #[default]
    Standard,
    Bear,
    Fox,
    Rabbit,
    Badger,
    Bird,
    Otter,
}

const NONE: Lump = Lump {
    at: Vec3::ZERO,
    size: Vec3::ZERO,
};

impl Species {
    pub const ALL: [Self; 7] = [
        Self::Standard,
        Self::Bear,
        Self::Fox,
        Self::Rabbit,
        Self::Badger,
        Self::Bird,
        Self::Otter,
    ];

    /// The proportions, ears, snout and tail of this species.
    #[must_use]
    pub fn shape(self) -> BodyShape {
        let base = BodyShape::standard();
        match self {
            Self::Standard => base,
            Self::Bear => bear(base),
            Self::Fox => fox(base),
            Self::Rabbit => rabbit(base),
            Self::Badger => badger(base),
            Self::Bird => bird(base),
            Self::Otter => otter(base),
        }
    }
}

fn bear(mut shape: BodyShape) -> BodyShape {
    shape.rig.shoulder[0] = 0.42;
    shape.rig.upper_arm = 0.25;
    shape.rig.hip_joint[0] = 0.22;
    shape.torso = lump([0.0, 0.14, 0.0], [0.88, 0.88, 0.72]);
    shape.belly = lump([0.0, 0.08, 0.24], [0.62, 0.62, 0.38]);
    shape.arm.size = Vec3::new(0.26, 0.30, 0.26);
    shape.paw.size = Vec3::new(0.24, 0.24, 0.24);
    shape.leg.size = Vec3::new(0.29, 0.33, 0.29);
    shape.foot.size = Vec3::new(0.30, 0.18, 0.40);
    shape.tail[2] = Vec3::splat(0.18);
    shape.head = HeadShape {
        skull: Vec3::new(0.92, 0.80, 0.82),
        snout: lump([0.0, -0.10, 0.35], [0.42, 0.30, 0.28]),
        nose: lump([0.0, -0.03, 0.47], [0.17, 0.12, 0.10]),
        mouth: lump([0.0, -0.20, 0.43], [0.16, 0.10, 0.08]),
        ear: lump([0.35, 0.31, -0.02], [0.26, 0.26, 0.14]),
        ear_inner: lump([0.0, 0.0, 0.045], [0.16, 0.16, 0.08]),
        top: 0.60,
        ..shape.head
    };
    shape
}

fn fox(mut shape: BodyShape) -> BodyShape {
    shape.rig.shoulder[0] = 0.33;
    shape.rig.hip_joint[0] = 0.17;
    shape.rig.tail_root = [0.0, -0.06, -0.26];
    shape.rig.tail = [
        [0.0, 0.0, -0.06, 0.09],
        [0.0, 0.02, -0.20, 0.12],
        [0.0, 0.06, -0.36, 0.14],
        [0.0, 0.12, -0.52, 0.09],
    ];
    shape.torso = lump([0.0, 0.14, 0.0], [0.68, 0.82, 0.60]);
    shape.belly = lump([0.0, 0.12, 0.18], [0.44, 0.56, 0.32]);
    shape.tail = [0.16, 0.24, 0.28, 0.19].map(Vec3::splat);
    shape.arm.size = Vec3::new(0.19, 0.28, 0.19);
    shape.paw.size = Vec3::new(0.18, 0.21, 0.20);
    shape.leg.size = Vec3::new(0.21, 0.32, 0.21);
    shape.foot.size = Vec3::new(0.22, 0.17, 0.36);
    shape.head = HeadShape {
        skull: Vec3::new(0.84, 0.74, 0.78),
        snout: lump([0.0, -0.10, 0.40], [0.25, 0.19, 0.36]),
        nose: lump([0.0, -0.07, 0.57], [0.10, 0.08, 0.08]),
        mouth: lump([0.0, -0.18, 0.45], [0.11, 0.08, 0.10]),
        ear: lump([0.27, 0.40, -0.02], [0.24, 0.44, 0.13]),
        ear_inner: lump([0.0, -0.01, 0.04], [0.14, 0.30, 0.08]),
        ear_tilt: 0.20,
        hat: Vec3::new(0.0, 0.31, -0.02),
        top: 0.72,
        ..shape.head
    };
    shape
}

fn rabbit(mut shape: BodyShape) -> BodyShape {
    shape.rig.shoulder[0] = 0.34;
    shape.torso = lump([0.0, 0.13, 0.0], [0.70, 0.80, 0.64]);
    shape.belly = lump([0.0, 0.09, 0.20], [0.48, 0.54, 0.32]);
    shape.tail[2] = Vec3::splat(0.24);
    shape.arm.size = Vec3::new(0.19, 0.28, 0.19);
    shape.leg.size = Vec3::new(0.26, 0.32, 0.27);
    shape.foot = lump([0.0, 0.055, 0.10], [0.22, 0.17, 0.48]);
    shape.head = HeadShape {
        skull: Vec3::new(0.84, 0.78, 0.80),
        snout: lump([0.0, -0.10, 0.34], [0.30, 0.20, 0.20]),
        nose: lump([0.0, -0.05, 0.43], [0.09, 0.07, 0.07]),
        ear: lump([0.17, 0.64, -0.06], [0.19, 0.72, 0.13]),
        ear_inner: lump([0.0, 0.0, 0.04], [0.11, 0.54, 0.07]),
        ear_tilt: 0.14,
        top: 1.08,
        ..shape.head
    };
    shape
}

fn badger(mut shape: BodyShape) -> BodyShape {
    shape.rig.shoulder[0] = 0.40;
    shape.rig.upper_arm = 0.23;
    shape.rig.hip_joint[0] = 0.21;
    shape.torso = lump([0.0, 0.12, 0.0], [0.86, 0.80, 0.72]);
    shape.belly = lump([0.0, 0.08, 0.22], [0.58, 0.56, 0.36]);
    shape.arm.size = Vec3::new(0.24, 0.28, 0.24);
    shape.paw.size = Vec3::new(0.22, 0.24, 0.23);
    shape.leg.size = Vec3::new(0.26, 0.31, 0.26);
    shape.tail[2] = Vec3::new(0.18, 0.18, 0.24);
    shape.head = HeadShape {
        skull: Vec3::new(0.90, 0.72, 0.82),
        snout: lump([0.0, -0.09, 0.39], [0.32, 0.22, 0.34]),
        nose: lump([0.0, -0.05, 0.55], [0.13, 0.10, 0.09]),
        mouth: lump([0.0, -0.18, 0.45], [0.13, 0.09, 0.09]),
        ear: lump([0.37, 0.23, -0.02], [0.20, 0.20, 0.12]),
        ear_inner: lump([0.0, 0.0, 0.04], [0.11, 0.12, 0.07]),
        ear_tilt: 0.40,
        hat: Vec3::new(0.0, 0.31, -0.02),
        top: 0.52,
        ..shape.head
    };
    shape
}

fn bird(mut shape: BodyShape) -> BodyShape {
    shape.rig.tail = [
        [0.0, 0.0, -0.04, 0.08],
        [0.0, 0.03, -0.12, 0.10],
        [0.0, 0.06, -0.22, 0.10],
        [0.0, 0.10, -0.32, 0.08],
    ];
    shape.torso = lump([0.0, 0.13, 0.0], [0.76, 0.84, 0.70]);
    shape.belly = lump([0.0, 0.12, 0.20], [0.56, 0.64, 0.36]);
    shape.tail = [
        Vec3::ZERO,
        Vec3::new(0.24, 0.10, 0.20),
        Vec3::new(0.30, 0.09, 0.22),
        Vec3::new(0.34, 0.07, 0.20),
    ];
    shape.arm.size = Vec3::new(0.15, 0.28, 0.24);
    shape.paw.size = Vec3::new(0.12, 0.26, 0.22);
    shape.leg.size = Vec3::new(0.17, 0.32, 0.17);
    shape.foot = lump([0.0, 0.03, 0.08], [0.26, 0.10, 0.36]);
    shape.head = HeadShape {
        skull: Vec3::new(0.82, 0.80, 0.80),
        snout: lump([0.0, -0.06, 0.44], [0.22, 0.17, 0.34]),
        nose: NONE,
        mouth: lump([0.0, -0.15, 0.42], [0.15, 0.07, 0.18]),
        ear: lump([0.05, 0.42, -0.02], [0.09, 0.24, 0.10]),
        ear_inner: NONE,
        ear_tilt: 0.35,
        top: 0.62,
        ..shape.head
    };
    shape.winged(Vec3::new(0.42, 0.80, 0.09))
}

fn otter(mut shape: BodyShape) -> BodyShape {
    shape.rig.shoulder = [0.32, 0.26, 0.04];
    shape.rig.head = [0.0, 0.62, 0.04];
    shape.rig.hip_joint[0] = 0.17;
    shape.rig.tail_root = [0.0, -0.10, -0.24];
    shape.rig.tail = [
        [0.0, 0.0, -0.06, 0.12],
        [0.0, -0.03, -0.20, 0.10],
        [0.0, -0.05, -0.34, 0.08],
        [0.0, -0.05, -0.46, 0.06],
    ];
    shape.torso = lump([0.0, 0.16, 0.0], [0.66, 0.92, 0.58]);
    shape.belly = lump([0.0, 0.14, 0.16], [0.44, 0.68, 0.32]);
    shape.tail = [0.24, 0.20, 0.16, 0.12].map(Vec3::splat);
    shape.arm.size = Vec3::new(0.19, 0.27, 0.19);
    shape.paw.size = Vec3::new(0.19, 0.21, 0.20);
    shape.leg.size = Vec3::new(0.23, 0.31, 0.23);
    shape.foot.size = Vec3::new(0.28, 0.16, 0.40);
    shape.head = HeadShape {
        skull: Vec3::new(0.84, 0.72, 0.78),
        snout: lump([0.0, -0.09, 0.34], [0.42, 0.24, 0.24]),
        nose: lump([0.0, -0.02, 0.45], [0.15, 0.10, 0.08]),
        mouth: lump([0.0, -0.18, 0.38], [0.13, 0.09, 0.09]),
        ear: lump([0.37, 0.20, -0.04], [0.15, 0.16, 0.10]),
        ear_inner: lump([0.0, 0.0, 0.035], [0.08, 0.09, 0.05]),
        ear_tilt: 0.50,
        hat: Vec3::new(0.0, 0.31, -0.02),
        top: 0.50,
        ..shape.head
    };
    shape
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_species;
}
