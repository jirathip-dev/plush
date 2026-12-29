use std::cell::LazyCell;

use loom_render::{Mat4, Vec2, Vec3};

use crate::count::place;
use crate::doll::Lathed;
use crate::form::field::unit;
use crate::form::joints::Frames;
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
    let ends = match piece.form.hull() {
        Form::Ball(size) => vec![(Vec3::ZERO, half(&world, size * thin, true))],
        Form::Block { size, .. } => vec![(Vec3::ZERO, half(&world, size * thin, false))],
        Form::Bar { to, from, end } | Form::Pin { to, from, end } => {
            [(Vec3::ZERO, from), (to, end)]
                .map(|(at, round)| (at * thin, half(&world, thin * (2.0 * round), true)))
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

fn around_lathed(piece: &Piece, unit: f32) -> Around {
    let own = Lathed::new(piece, &placed(piece), unit);
    let ends = |dirs: [Vec3; 3]| Vec3::from(dirs.map(|dir| own.along(dir)));
    Around {
        low: -ends([Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z]),
        high: ends([Vec3::X, Vec3::Y, Vec3::Z]),
    }
}

impl Pattern {
    pub(crate) fn lump(&self, keep: impl Fn(&Piece) -> bool) -> Lump {
        let whole = |piece: &&Piece| !piece.hollow && piece.sound() && keep(piece);
        let unit = LazyCell::new(|| unit(self, &Frames::rest(self)));
        let boxes = self.pieces.iter().filter(whole).map(|piece| {
            if piece.loose {
                around_lathed(piece, *unit)
            } else {
                around(piece)
            }
        });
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::solid::Solid;

    fn boxed(from: f32, end: f32) -> Lump {
        let to = Vec3::Y;
        let pin = Piece::new(Bone::Head, Vec3::ZERO, Form::Pin { to, from, end });
        around(&pin.flat(0.5)).lump()
    }

    #[test]
    fn the_box_of_a_pin_holds_the_wider_of_its_stem_and_its_knob_at_its_end() {
        for (from, end, high) in [(0.2, 0.05, 1.2), (0.05, 0.2, 1.2), (0.1, 0.1, 1.1)] {
            let own = boxed(from, end);
            let [low, top] = [-0.5, 0.5].map(|side| own.at + own.size * side);
            assert!((top.y - high).abs() < 1e-6, "{from} {end} {top}");
            assert!((low.y + from).abs() < 1e-6, "{from} {end} {low}");
            assert!((top.x - from.max(end)).abs() < 1e-6, "{from} {end} {top}");
            assert!((top.z - from.max(end) * 0.5).abs() < 1e-6, "{from} {end}");
        }
    }

    fn turns() -> [Vec3; 5] {
        let tilted = Vec3::new(20.0, -50.0, 70.0);
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| axis * 90.0);
        [Vec3::ZERO, x, y, z, tilted]
    }

    #[test]
    fn the_box_of_a_flat_or_stretched_piece_ends_where_the_piece_does() {
        let tos = [
            Vec3::Y,
            Vec3::new(0.0, 0.22, 0.075),
            Vec3::new(0.3, -0.4, -0.2),
            Vec3::Z * 0.3,
            Vec3::ZERO,
        ];
        let mut forms = vec![
            Form::Ball(Vec3::new(0.4, 0.6, 0.8)),
            Form::Block {
                size: Vec3::new(0.4, 0.6, 0.8),
                round: 0.0,
            },
        ];
        for to in tos {
            for (from, end) in [(0.1, 0.025), (0.025, 0.1), (0.1, 0.1), (0.1, 0.0)] {
                forms.extend([Form::Pin { to, from, end }, Form::Bar { to, from, end }]);
            }
        }
        for form in forms {
            for turn in turns() {
                for flat in [0.1, 0.5, 1.0, 1.7] {
                    let at = Vec3::new(0.3, 0.1, -0.2);
                    let piece = Piece::new(Bone::Foot, at, form).turned(turn).flat(flat);
                    let (own, solid) = (around(&piece), Solid::new(piece, placed(&piece)));
                    let plane = |dirs: [Vec3; 3]| Vec3::from(dirs.map(|dir| solid.along(dir)));
                    let high = plane([Vec3::X, Vec3::Y, Vec3::Z]);
                    let low = -plane([Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z]);
                    let name = format!("{form:?} {turn} {flat}: {own:?} {low} {high}");
                    assert!((own.high - high).abs().max_element() < 1e-5, "{name}");
                    assert!((own.low - low).abs().max_element() < 1e-5, "{name}");
                }
            }
        }
    }

    #[test]
    fn a_foot_sewn_of_a_flat_pin_stands_on_its_sole() {
        let pin = Form::Pin {
            to: Vec3::new(0.0, 0.22, 0.075),
            from: 0.1,
            end: 0.025,
        };
        let foot = Piece::new(Bone::Foot, Vec3::ZERO, pin)
            .turned(Vec3::X * 90.0)
            .flat(0.5);
        let own = around(&foot).lump();
        let sole = own.size.y * 0.5 - own.at.y;
        assert!((sole - 0.0875).abs() < 1e-6, "{sole}");
    }
}
