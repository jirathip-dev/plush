use loom_render::{Skin, Vec3};

use crate::count::float;
use crate::face::mask::{Anchor, DISC, Mask, Part, axes, mirrored_anchor, part};
use crate::face::mouth::mouth;
use crate::form::joints::joint;
use crate::form::weigh::skin;
use crate::needle::goods::Goods;
use crate::needle::kit::{Bead, Kit, Spot};
use crate::pattern::Bone;
use crate::pattern::EyeKind;
use crate::stuff::{Fabric, Shine, Stuff, dye};

const LID: f32 = 1.10;

fn alone(which: Part, right: bool) -> Skin {
    skin([(part(which, right), 1.0)])
}

fn head() -> (usize, f32) {
    (joint(Bone::Head, false), 1.0)
}

impl Mask {
    pub(crate) fn sew(&self, goods: &mut Goods, body: Stuff, near: bool) {
        let seeing = self.marks.eye.size > 0.0;
        for right in [false, true] {
            let eye = mirrored_anchor(self.eye, right);
            if seeing {
                self.eye(goods, eye, right, near);
            }
            if near && seeing {
                let hard = matches!(body.fabric.weave().shine, Shine::Hard { .. });
                let smooth = hard || body.fabric == Fabric::VINYL;
                let lid = Stuff {
                    fabric: if smooth { body.fabric } else { Fabric::FELT },
                    colour: self.marks.eye.lid.unwrap_or(body.colour),
                };
                self.lids(goods, eye, right, lid);
            }
            self.brow(goods, right, near);
        }
        if let Some((nose, mark)) = self.nose.zip(self.marks.nose) {
            let mut kit = Kit {
                goods,
                stuff: mark.stuff,
                nap: 0.0,
            };
            let half = mark.size * 0.5;
            let mut spot = Spot::on(
                nose.at - nose.out * (half.z * 0.15),
                nose.out,
                skin([head()]),
            );
            spot.wide = [half.x / half.z, half.y / half.z];
            let (rings, sides) = if near { (7, 16) } else { (3, 8) };
            kit.lathe(&spot, &dome(half.z, half.z, rings), sides);
        }
        if let Some((lips, mark)) = self.lips.as_ref().zip(self.marks.mouth) {
            mouth(goods, lips, &mark, near);
        }
    }

    fn eye(&self, goods: &mut Goods, eye: Anchor, right: bool, near: bool) {
        let mark = &self.marks.eye;
        let round = mark.size * 0.5;
        let own = alone(Part::Eye, right);
        let (rings, sides) = if near { (5, 16) } else { (3, 8) };
        if let Some((stuff, size)) = mark.backing {
            let mut kit = Kit {
                goods,
                stuff,
                nap: 0.0,
            };
            let skin = match mark.kind {
                EyeKind::Painted => skin([head()]),
                _ => alone(Part::Behind, right),
            };
            let spot = Spot::on(self.disc(eye), eye.out, skin);
            let wide = round * size;
            let rim = [
                [0.0, DISC],
                [0.55, 0.32],
                [0.86, 0.24],
                [0.98, 0.10],
                [1.0, -0.3],
            ];
            kit.lathe(&spot, &rim.map(|[r, h]| [r * wide, h * round]), sides);
        }
        let stuff = Fabric::GLOSS.dyed(mark.colour);
        let mut kit = Kit {
            goods,
            stuff,
            nap: 0.0,
        };
        let spot = Spot::on(eye.at, eye.out, own);
        match mark.kind {
            EyeKind::Bead => {
                kit.lathe(&spot, &dome(round, round * self.depth(), rings), sides);
            }
            EyeKind::Button => button(&mut kit, &spot, round, near),
            EyeKind::Painted => self.painted(&mut kit, eye, right, near),
        }
        if near && mark.kind == EyeKind::Bead {
            let [aside, up, out] = axes(eye);
            let towards = (out + up * 0.62 - Vec3::X * 0.42).normalize_or(out);
            let deep = towards - out * (towards.dot(out) * (1.0 - self.depth()));
            kit.stuff.colour = [0.92, 0.94, 1.0];
            let glint = Spot::on(eye.at + deep * (round * 0.93), towards, own);
            kit.lathe(&glint, &dome(round * 0.17, round * 0.09, 4), 8);
            let low = (out - up * 0.5 + aside * 0.3).normalize_or(out);
            let deep = low - out * (low.dot(out) * (1.0 - self.depth()));
            kit.stuff.colour = [0.30, 0.28, 0.30];
            let glint = Spot::on(eye.at + deep * (round * 0.95), low, own);
            kit.lathe(&glint, &dome(round * 0.09, round * 0.055, 3), 6);
        }
    }

    fn painted(&self, kit: &mut Kit, eye: Anchor, right: bool, near: bool) {
        let round = self.marks.eye.size * 0.5;
        let [aside, up, _] = axes(eye);
        let dark = Vec3::from(kit.stuff.colour);
        let (rings, sides) = if near { (6, 20) } else { (3, 8) };
        let high = round * self.depth();
        let mut oval = |which: Part, [x, y]: [f32; 2], size: f32, lift: f32, colour: Vec3| {
            let at = eye.at + aside * (x * round * self.narrow()) + up * (y * round);
            let mut spot = Spot::on(at + eye.out * (lift * high), eye.out, alone(which, right));
            spot.wide = [self.narrow(), 1.0];
            kit.stuff.colour = colour.to_array();
            kit.lathe(&spot, &dome(round * size, high, rings), sides);
        };
        oval(Part::Behind, [0.0, 0.0], 1.0, 0.0, dark);
        if near {
            let light = dark * 5.0 + Vec3::new(0.030, 0.018, 0.012);
            oval(Part::Eye, [0.0, -0.28], 0.62, 0.14, light);
            oval(Part::Eye, [0.0, 0.02], 0.50, 0.24, dark * 0.6);
            oval(
                Part::Eye,
                [-0.30, 0.42],
                0.27,
                0.10,
                Vec3::new(0.94, 0.95, 1.0),
            );
            oval(
                Part::Eye,
                [0.28, -0.38],
                0.13,
                0.30,
                light * 1.6 + Vec3::splat(0.12),
            );
        }
    }

    fn lids(&self, goods: &mut Goods, eye: Anchor, right: bool, stuff: Stuff) {
        let round = self.marks.eye.size * 0.5 * LID;
        let [aside, up, out] = axes(eye);
        let place = |dir: Vec3| {
            eye.at
                + aside * (dir.x * round * self.narrow())
                + up * (dir.y * round)
                + out * (dir.z * round * self.depth())
        };
        for (which, over) in [(Part::Upper, 1.0_f32), (Part::Lower, -1.0)] {
            let own = alone(which, right);
            let mut kit = Kit {
                goods: &mut *goods,
                stuff,
                nap: 0.0,
            };
            let row = |ring: usize| -> Vec<(Vec3, Vec3)> {
                let tilt = float(ring) / 4.0 * std::f32::consts::FRAC_PI_2;
                let bent = (0..=12_usize).map(|i| {
                    let turn = (float(i) / 12.0 - 0.5) * std::f32::consts::PI * 1.25;
                    let dir = Vec3::new(
                        turn.sin() * tilt.cos(),
                        over * tilt.sin(),
                        turn.cos() * tilt.cos(),
                    );
                    (
                        place(dir),
                        aside * dir.x + up * dir.y + out * (dir.z / self.depth()),
                    )
                });
                bent.collect()
            };
            let rows: Vec<_> = (0..=4).map(row).collect();
            kit.cloth(&rows, own);
            if over > 0.0 {
                kit.stuff = Fabric::FELT.dyed(dye(0x001d_1412));
                let edge = row(0).into_iter().skip(1).take(11);
                let beads: Vec<Bead> = edge
                    .enumerate()
                    .map(|(i, (at, _))| Bead {
                        at,
                        up: out,
                        round: round * 0.075 * (1.0 - 0.7 * ((float(i) - 5.0) / 5.0).powi(2)),
                        skin: own,
                    })
                    .collect();
                kit.tube(&beads, 4, false);
            }
        }
    }

    fn brow(&self, goods: &mut Goods, right: bool, near: bool) {
        let Some(mark) = self.marks.brow else { return };
        let last = float(self.brow.len().saturating_sub(1)).max(1.0);
        let own = alone(Part::Brow, right);
        let beads: Vec<Bead> = self
            .brow
            .iter()
            .enumerate()
            .step_by(if near { 1 } else { 4 })
            .map(|(i, anchor)| {
                let anchor = mirrored_anchor(*anchor, right);
                let t = float(i) / last;
                let swell = (t * std::f32::consts::PI).sin().max(0.0).sqrt();
                let round = mark.thick * (0.35 + 0.65 * swell) * (1.15 - 0.4 * t);
                Bead {
                    at: anchor.at + anchor.out * (round * 0.45),
                    up: anchor.out,
                    round,
                    skin: own,
                }
            })
            .collect();
        let stuff = Stuff {
            fabric: Fabric::FELT,
            colour: mark.colour,
        };
        Kit {
            goods,
            stuff,
            nap: 0.0,
        }
        .tube(&beads, if near { 6 } else { 4 }, false);
    }
}

fn dome(round: f32, high: f32, rings: usize) -> Vec<[f32; 2]> {
    let ring = |i: usize| {
        let turn = float(i) / float(rings) * std::f32::consts::PI * 0.62;
        [round * turn.sin(), high * turn.cos()]
    };
    (0..=rings).map(ring).collect()
}

fn button(kit: &mut Kit, spot: &Spot, round: f32, near: bool) {
    let high = round * 0.42;
    let turned = [
        [0.0, 0.62],
        [0.50, 0.62],
        [0.66, 0.72],
        [0.80, 1.0],
        [0.93, 0.92],
        [1.0, 0.55],
        [1.0, -0.4],
    ];
    let sides = if near { 20 } else { 8 };
    kit.lathe(spot, &turned.map(|[r, h]| [r * round, h * high]), sides);
    let colour = kit.stuff.colour;
    let place = |x: f32, y: f32, h: f32| {
        spot.at + (spot.aside * x + spot.ahead * y) * round + spot.up * (h * high)
    };
    kit.stuff.colour = colour.map(|c| c * 0.12);
    let holes = [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)];
    for (x, y) in holes.into_iter().filter(|_| near) {
        let hole = Spot {
            at: place(x, y, 0.58),
            ..*spot
        };
        kit.lathe(&hole, &dome(round * 0.10, high * 0.12, 2), 5);
    }
    kit.stuff = Fabric::FELT.dyed(dye(0x00e8_dcc4));
    for (x, y) in [(-0.2, -0.2), (0.2, -0.2)] {
        let beads = [
            (-1.0_f32, 0.5),
            (-0.7, 0.82),
            (0.0, 0.92),
            (0.7, 0.82),
            (1.0, 0.5),
        ]
        .map(|(t, h)| Bead {
            at: place(x * -t, y * -t, h),
            up: spot.up,
            round: round * 0.055,
            skin: spot.skin,
        });
        if near {
            kit.tube(&beads, 4, false);
        } else {
            let [from, _, middle, _, to] = beads;
            let thick = |bead: Bead| Bead {
                round: round * 0.10,
                ..bead
            };
            kit.tube(&[from, middle, to].map(thick), 3, false);
        }
    }
}
