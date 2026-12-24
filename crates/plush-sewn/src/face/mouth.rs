use loom_render::{Skin, Vec3};

use crate::count::{float, step};
use crate::face::lips::{Lips, lip_columns};
use crate::face::mask::{Anchor, Part, ROWS, part};
use crate::form::joints::joint;
use crate::form::weigh::skin;
use crate::needle::goods::Goods;
use crate::needle::kit::{Bead, Kit};
use crate::pattern::{Bone, MouthMark};
use crate::stuff::Fabric;

struct Sewing<'a> {
    lips: &'a Lips,
    mark: &'a MouthMark,
    near: bool,
}

pub(super) fn mouth(goods: &mut Goods, lips: &Lips, mark: &MouthMark, near: bool) {
    let own = Sewing { lips, mark, near };
    let mut kit = Kit {
        goods,
        stuff: Fabric::FELT.dyed(mark.colour),
        nap: 0.0,
    };
    own.lining(&mut kit);
    kit.stuff.colour = mark.colour;
    own.threads(&mut kit);
    own.cleft(&mut kit);
}

impl Sewing<'_> {
    fn along(&self) -> impl Iterator<Item = (f32, &Anchor)> {
        let last = float(self.lips.curve.len().saturating_sub(1)).max(1.0);
        let places = self.lips.curve.iter().enumerate();
        let picked = places.step_by(if self.near { 1 } else { 3 });
        picked.map(move |(i, anchor)| (float(i) / last * 2.0 - 1.0, anchor))
    }

    const fn sides(&self) -> usize {
        if self.near { 6 } else { 3 }
    }

    fn lining(&self, kit: &mut Kit) {
        let mark = self.mark;
        let deep = Vec3::from(mark.colour) * 0.5 + Vec3::new(0.05, 0.008, 0.010);
        let rows: Vec<Vec<_>> = (0..=ROWS)
            .map(|row| {
                let v = float(row) / float(ROWS);
                let point = |(u, a): (f32, &Anchor)| {
                    let at = a.at + a.out * (mark.thread * 0.25) - Vec3::Y * (v * 0.002);
                    let tongue = step(0.45, 0.62, v - 0.45 * u * u);
                    let colour = deep.lerp(Vec3::from(mark.tongue), tongue);
                    (at, a.out, colour.to_array(), pull(u, row))
                };
                self.along().map(point).collect()
            })
            .collect();
        kit.painted(&rows);
    }

    fn threads(&self, kit: &mut Kit) {
        let thread = self.mark.thread;
        for (row, thick) in [(0, 1.0), (ROWS, 0.9)] {
            let bead = |(u, a): (f32, &Anchor)| Bead {
                at: a.at + a.out * (thread * 0.35),
                up: a.out,
                round: thread * thick * (1.0 - 0.45 * u.abs().powi(3)),
                skin: pull(u, row),
            };
            let beads: Vec<Bead> = self.along().map(bead).collect();
            kit.tube(&beads, self.sides(), false);
        }
    }

    fn cleft(&self, kit: &mut Kit) {
        let thread = self.mark.thread;
        let bead = |a: &Anchor| Bead {
            at: a.at + a.out * (thread * 0.2),
            up: a.out,
            round: thread * 0.8,
            skin: skin([(joint(Bone::Head, false), 1.0)]),
        };
        let beads: Vec<Bead> = self.lips.cleft.iter().step_by(4).map(bead).collect();
        kit.tube(&beads, self.sides(), false);
    }
}

fn pull(u: f32, row: usize) -> Skin {
    let hung = hung(u, row);
    let left = 1.0 - hung.iter().map(|(_, share)| share).sum::<f32>();
    let corner = u.abs().powi(3) * left;
    let ends = [
        (part(Part::Corner, u > 0.0), corner),
        (joint(Bone::Head, false), left - corner),
    ];
    skin(hung.into_iter().chain(ends))
}

fn hung(u: f32, row: usize) -> [(usize, f32); 2] {
    let mut pulls = [(part(Part::Lip(0, 1), false), 0.0); 2];
    if row == 0 {
        return pulls;
    }
    let near = lip_columns().enumerate().filter_map(|(column, at)| {
        let reach = if u.abs() > 0.8 && at.abs() > 0.7 {
            0.2
        } else {
            0.4
        };
        let share = 1.0 - (u - at).abs() / reach;
        (share > 0.0).then_some((part(Part::Lip(column, row), false), share))
    });
    for (slot, pull) in pulls.iter_mut().zip(near) {
        *slot = pull;
    }
    pulls
}
