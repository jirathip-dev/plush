use loom_render::{Mat4, Vec2, Vec3};

use crate::count::place;
use crate::form::solid::placed;
use crate::pattern::on_skull;
use crate::pattern::{Bone, Form, Pattern, Piece};
use plush_loom::{BodyShape, HeadShape, Lump};

#[derive(Clone, Copy, Debug)]
struct Around {
    low: Vec3,
    high: Vec3,
}

impl Around {
    fn lump(self) -> Lump {
        Lump {
            at: (self.low + self.high) * 0.5,
            size: self.high - self.low,
        }
    }
}

fn half(world: &Mat4, size: Vec3, round: bool) -> Vec3 {
    let axes = [world.x_axis, world.y_axis, world.z_axis].map(|axis| axis.truncate().abs());
    let [x, y, z] = [axes[0] * size.x, axes[1] * size.y, axes[2] * size.z];
    if round {
        (x * x + y * y + z * z).map(f32::sqrt) * 0.5
    } else {
        (x + y + z) * 0.5
    }
}

fn around(piece: &Piece) -> Around {
    let world = placed(piece);
    let thin = Vec3::new(1.0, 1.0, piece.flat);
    let ends = match piece.form {
        Form::Ball(size) => vec![(Vec3::ZERO, half(&world, size * thin, true))],
        Form::Block { size, .. } => vec![(Vec3::ZERO, half(&world, size * thin, false))],
        Form::Bar { to, from, end } | Form::Pin { to, from, end } => {
            [(Vec3::ZERO, from), (to, end)]
                .map(|(at, round)| (at, half(&world, thin * (2.0 * round), true)))
                .to_vec()
        }
    };
    let start = Around {
        low: Vec3::splat(f32::MAX),
        high: Vec3::splat(f32::MIN),
    };
    ends.into_iter().fold(start, |all, (at, half)| {
        let at = world.transform_point3(at);
        Around {
            low: all.low.min(at - half),
            high: all.high.max(at + half),
        }
    })
}

impl Pattern {
    pub(crate) fn lump(&self, keep: impl Fn(&Piece) -> bool) -> Lump {
        let whole = |piece: &&Piece| !piece.hollow && piece.sound() && keep(piece);
        let boxes = self.pieces.iter().filter(whole).map(around);
        let all = boxes.reduce(|a, b| Around {
            low: a.low.min(b.low),
            high: a.high.max(b.high),
        });
        all.map_or_default(Around::lump)
    }

    fn on(&self, bone: Bone) -> Lump {
        self.lump(|piece| piece.bone == bone && !piece.loose)
    }

    /// The toy's proportions as every pose, reaction, socket and portrait of `plush_loom` reads them.
    #[must_use]
    pub fn shape(&self) -> BodyShape {
        let torso = self.on(Bone::Hips);
        let (arm, fore) = (self.on(Bone::Arm), self.on(Bone::Fore));
        let round = arm.size.x.min(arm.size.z);
        let paw = fore.size.x.max(fore.size.z);
        let end = -self.rig.forearm;
        let tail = Vec3::splat(self.rig.tail.first().map_or(0.0, |point| point[3] * 2.0));
        BodyShape {
            head: self.head_shape(),
            torso,
            belly: torso,
            tail: [tail; 4],
            arm: Lump {
                at: arm.at,
                size: arm.size.with_x(round).with_z(round),
            },
            paw: Lump {
                at: Vec3::Y * end,
                size: Vec3::splat(paw),
            },
            grip: Vec3::new(0.0, end, paw * 0.35),
            leg: self.on(Bone::Leg),
            foot: self.on(Bone::Foot),
            wing: None,
            rig: self.rig.clone(),
        }
    }

    fn head_shape(&self) -> HeadShape {
        let (skull, head, ear) = (self.skull(), self.on(Bone::Head), self.ear_lump());
        let ahead = head.at.z + head.size.z * 0.5;
        let beyond = (ahead - skull.z * 0.5).max(0.0);
        let on_face = |at: Vec2, size: Vec3| {
            let z = on_skull(skull, at.x, at.y, skull.z * 0.45).z;
            Lump {
                at: at.extend(z),
                size,
            }
        };
        let before = |at: Vec2, size: Vec3| Lump {
            at: at.extend(ahead),
            size,
        };
        let face = self.face.sound();
        let nose = face.nose.map(|nose| before(nose.at, nose.size));
        let mouth = face.mouth.map(|mouth| {
            let size = Vec3::new(mouth.width, mouth.open, mouth.open);
            before(mouth.at, size)
        });
        let brow = face.brow.map(|brow| {
            let size = Vec3::new(brow.length, brow.thick, brow.thick);
            on_face(brow.at, size)
        });
        let cheek = face
            .blush
            .map(|blush| on_face(blush.at, blush.size.extend(0.02)));
        let top = head.at.y + head.size.y * 0.5;
        HeadShape {
            skull,
            snout: Lump {
                at: Vec3::Z * (ahead - beyond),
                size: Vec3::splat(beyond * 2.0),
            },
            nose: nose.unwrap_or_default(),
            mouth: mouth.unwrap_or_default(),
            ear,
            ear_inner: Lump::default(),
            ear_tilt: 0.0,
            eye: on_face(face.eye.at, Vec3::splat(face.eye.size)),
            brow: brow.unwrap_or_default(),
            cheek: cheek.unwrap_or_default(),
            hat: Vec3::Y * skull.y * 0.5,
            top: top.max(ear.at.y + ear.size.y * 0.5),
        }
    }

    fn ear_lump(&self) -> Lump {
        let ear = self.on(Bone::Ear);
        if ear.size == Vec3::ZERO {
            return self.lump(|piece| piece.bone == Bone::Head && piece.loose);
        }
        Lump {
            at: ear.at + place(self.ear),
            ..ear
        }
    }
}
