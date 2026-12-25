use loom_render::{Mat4, Vec3};

use super::drape::{Drape, ROWS};
use crate::count::{float, mirrored, step};
use crate::doll::Doll;
use crate::form::joints::Frames;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const STEPS: usize = 12;
const TURNS: usize = 2;
const MOST: f32 = 1.1;

impl Drape {
    fn thick(&self, unit: f32) -> f32 {
        let pile = |stuff: Stuff| stuff.fabric.weave().pile.map_or(0.0, |pile| pile.length);
        let trim = self.garment.trim.map_or(0.0, pile);
        self.deep() + (pile(self.garment.stuff).max(trim) + 0.012) * unit
    }

    fn spots(&self, joints: &[Mat4]) -> Vec<Vec3> {
        let at = |column: usize, row: usize| {
            let by = joints.get(column * ROWS + row - 1).copied();
            let rest = self.place(self.share(column), float(row) / float(ROWS));
            by.unwrap_or(Mat4::IDENTITY).transform_point3(rest)
        };
        let places = (0..self.columns).flat_map(|column| (1..=ROWS).map(move |row| (column, row)));
        let both = places.flat_map(|(column, row)| {
            let here = at(column, row);
            [here, (here + at(self.beside(column, 1), row)) * 0.5]
        });
        both.collect()
    }
}

struct Wing<'a> {
    doll: &'a Doll,
    right: bool,
    undo: Mat4,
    parts: [(Bone, Mat4); 2],
}

impl<'a> Wing<'a> {
    fn new(doll: &'a Doll, frames: &Frames, right: bool) -> Self {
        let now = |bone| frames.bone(bone, true);
        let folded = now(Bone::Tip).inverse() * now(Bone::Wing);
        let on = |bone, by: Mat4| (bone, doll.field.frame(bone) * by);
        Self {
            doll,
            right,
            undo: frames.bone(Bone::Wing, right).inverse(),
            parts: [on(Bone::Wing, Mat4::IDENTITY), on(Bone::Tip, folded)],
        }
    }

    fn own(&self, p: Vec3) -> Vec3 {
        let q = self.undo.transform_point3(p);
        if self.right { q } else { mirrored(q) }
    }

    fn distance(&self, q: Vec3, most: f32) -> f32 {
        let parts = self.parts.iter();
        parts.fold(most, |d, (bone, on)| {
            self.doll.field.part(*bone, on.transform_point3(q), d)
        })
    }

    fn short(&self, most: f32, (p, thick): (Vec3, f32)) -> f32 {
        let unit = self.doll.field.unit;
        let q = self.own(p);
        let down = step(-0.05, -0.30, q.y / unit);
        let turn = |face: f32| down * (face - q.z) / (-q.y).max(0.45 * unit);
        let mut face = thick + 0.2 * unit;
        if turn(face) <= most {
            return most;
        }
        let aside = self.distance(q.with_z(0.0), thick);
        let near = step(thick, thick * 0.5, aside);
        for _ in 0..STEPS {
            if turn(face) * near <= most {
                return most;
            }
            let off = self.distance(q.with_z(face), f32::MAX) - thick;
            if off < 0.002 * unit {
                break;
            }
            face -= off;
        }
        most.max(turn(face) * near)
    }
}

impl Doll {
    pub(crate) fn lift_wings(&self, frames: &mut Frames, hung: &[(&Drape, Vec<Mat4>)]) -> bool {
        if !self
            .pattern
            .pieces
            .iter()
            .any(|piece| piece.bone == Bone::Wing)
        {
            return false;
        }
        let unit = self.field.unit;
        let spots = hung.iter().flat_map(|(drape, joints)| {
            let thick = drape.thick(unit);
            drape.spots(joints).into_iter().map(move |p| (p, thick))
        });
        let spots: Vec<(Vec3, f32)> = spots.collect();
        for right in [false, true] {
            let mut sum = 0.0;
            for _ in 0..TURNS {
                let wing = Wing::new(self, frames, right);
                let short = spots.iter().copied();
                let short = short.fold(0.0, |most, spot| wing.short(most, spot));
                let by = short.min(MOST - sum);
                frames.lift_wing(right, by);
                sum += by;
            }
        }
        !spots.is_empty()
    }
}
