use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use loom_procgen::{MeshData, Sdf};
use loom_render::{Mat4, Vec3};

use super::{Cover, Doll, STOUT, fitting, meshed};
use crate::count::{finite, index, mix, slot, step};
use crate::form::field::{Field, gathered, joined};
use crate::form::solid::{Solid, placed};
use crate::form::weigh;
use crate::needle::goods::{Corner, Goods};
use crate::pattern::{Bone, Form, Hair, Pattern, Piece};

const LOCKS: f32 = 15.0;

#[derive(Clone, Debug)]
pub(crate) struct Shell {
    hair: Hair,
    skull: Vec3,
    head: Mat4,
    locks: Vec<Solid>,
}

struct Pressed<'a> {
    shell: &'a Shell,
    cover: &'a Cover<'a>,
    near: f32,
}

fn both(a: f32, b: f32, soft: f32) -> f32 {
    -joined(-a, -b, soft)
}

impl Shell {
    pub(super) fn of(pattern: &Pattern, field: &Field) -> Option<Self> {
        let head = field.frame(Bone::Head).inverse();
        let hair = pattern.hair.as_ref();
        hair.map(|hair| Self::new(hair, pattern.skull(), head))
    }

    fn new(hair: &Hair, skull: Vec3, head: Mat4) -> Self {
        let whole = hair.locks.iter().filter(|piece| piece.sound());
        let lock = |piece: &Piece| Solid::new(*piece, placed(piece));
        Self {
            hair: sound(hair),
            skull,
            head,
            locks: whole.map(lock).collect(),
        }
    }

    fn stout(self, cell: f32) -> Self {
        let least = STOUT * cell + self.hair.comb * self.skull.x;
        let grown: Vec<Solid> = self.shown().filter_map(|lock| lock.grown(least)).collect();
        let kept = |lock: &Solid| {
            let cuts = lock.hollow() && grown.iter().any(|own| own.meets(lock));
            (!cuts).then(|| lock.grown(least).unwrap_or(*lock))
        };
        Self {
            locks: self.locks.iter().filter_map(kept).collect(),
            ..self
        }
    }

    fn cap(&self) -> (Form, Vec3) {
        let size = self.skull + Vec3::splat(2.0 * self.hair.thick * self.skull.x);
        (Form::Ball(size), Vec3::new(0.0, 0.012, -0.02) * self.skull)
    }

    fn shown(&self) -> impl Iterator<Item = &Solid> {
        self.locks.iter().filter(|lock| !lock.hollow())
    }

    fn top(&self) -> f32 {
        let frame = self.head.inverse();
        let up = frame.transpose().transform_vector3(Vec3::Y);
        let (cap, middle) = self.cap();
        let locks = self.shown().map(|lock| lock.along(up));
        frame.w_axis.y + locks.fold(middle.dot(up) + cap.along(up), f32::max)
    }

    fn reach(&self) -> Vec3 {
        let cap = self.skull * 0.62 + Vec3::splat(self.hair.thick * self.skull.x);
        self.shown().fold(cap, |reach, lock| {
            let [low, high] = lock.around();
            reach.max(low.abs()).max(high.abs())
        })
    }

    fn end(&self, q: Vec3) -> f32 {
        let hair = &self.hair;
        let (aside, ahead) = (q.x / self.skull.x * 2.0, q.z / self.skull.z);
        let [middle, rise] = hair.part;
        let off = aside - middle;
        let sweep =
            rise * (1.0 - step(0.0, 0.55, off.abs())) + 0.05 * off * off.signum() * rise.signum();
        let brow = hair.line + sweep - 0.05 * aside * aside;
        let behind = mix(-hair.nape, -hair.sides, step(-0.18, -0.02, ahead));
        mix(behind, brow, step(0.12, 0.30, ahead)) * self.skull.y
    }

    fn groove(&self, q: Vec3) -> f32 {
        let crown = Vec3::new(self.hair.part[0] * 0.16, 0.46, -0.16) * self.skull;
        let from = q - crown;
        let flat = Vec3::new(from.x, 0.0, from.z + from.y * 0.25);
        let turn = flat.x.atan2(flat.z);
        let wave = (turn * LOCKS + from.length() / self.skull.y * 3.2).cos();
        let clear = step(0.10, 0.42, from.length() / self.skull.y);
        (0.5 - 0.5 * wave).powi(3) * clear
    }

    fn combed(&self, q: Vec3) -> f32 {
        let (cap, middle) = self.cap();
        let end = (self.end(q) - q.y) * 0.62;
        both(cap.distance(q - middle), end, 0.075 * self.skull.x)
    }

    pub(crate) fn off_cap(&self, p: Vec3) -> f32 {
        self.combed(self.head.transform_point3(p))
    }
}

impl Sdf for Shell {
    fn distance(&self, p: Vec3) -> f32 {
        let q = self.head.transform_point3(p);
        let all = gathered(self.combed(q), self.locks.iter(), q, 0.0);
        all + self.groove(q) * self.hair.comb * self.skull.x
    }
}

impl Sdf for Pressed<'_> {
    fn distance(&self, p: Vec3) -> f32 {
        let own = self.shell.distance(p);
        if own > self.near {
            own
        } else {
            both(
                own.max((self.cover.press)(p)),
                (self.cover.sits)(p),
                self.near,
            )
        }
    }
}

fn sound(hair: &Hair) -> Hair {
    let [middle, rise] = hair.part;
    Hair {
        thick: finite(hair.thick, 0.05).clamp(0.01, 0.4),
        line: finite(hair.line, 0.2).clamp(-0.3, 0.5),
        part: [
            finite(middle, 0.0).clamp(-1.0, 1.0),
            finite(rise, 0.0).clamp(-0.3, 0.3),
        ],
        sides: finite(hair.sides, 0.0).clamp(-0.4, 0.8),
        nape: finite(hair.nape, 0.2).clamp(-0.4, 0.8),
        comb: finite(hair.comb, 0.0).clamp(0.0, 0.04),
        ..hair.clone()
    }
}

fn severed(
    mesh: &MeshData,
    cut: impl Fn(Vec3) -> bool,
    rooted: impl Fn(Vec3) -> bool,
) -> Vec<bool> {
    let cut: Vec<bool> = mesh.at.iter().map(|&p| cut(p)).collect();
    if !cut.contains(&true) {
        return cut;
    }
    let mut root: Vec<usize> = (0..mesh.at.len()).collect();
    let top = |root: &[usize], mut i: usize| {
        while let Some(&up) = root.get(i).filter(|up| **up != i) {
            i = up;
        }
        i
    };
    let (corners, _) = mesh.index.as_chunks::<3>();
    for [a, b, c] in corners {
        for other in [b, c] {
            let (from, to) = (top(&root, slot(*a)), top(&root, slot(*other)));
            if let Some(up) = root.get_mut(from.max(to)) {
                *up = from.min(to);
            }
        }
    }
    let piece: Vec<usize> = (0..root.len()).map(|i| top(&root, i)).collect();
    let mut state = vec![(false, false); root.len()];
    for ((&own, &p), &cut) in piece.iter().zip(&mesh.at).zip(&cut) {
        if let Some((was_cut, was_rooted)) = state.get_mut(own) {
            *was_cut = *was_cut || cut;
            *was_rooted = *was_rooted || rooted(p);
        }
    }
    let lost = |own: &usize| state.get(*own) == Some(&(true, false));
    piece.iter().map(lost).collect()
}

impl Doll {
    pub(crate) fn shell(&self) -> Option<Shell> {
        Shell::of(&self.pattern, &self.field)
    }

    pub(crate) fn top(&self) -> f32 {
        let hair = self.shell().map_or(0.0, |shell| shell.top());
        self.field.top().max(hair)
    }

    fn round(&self, shell: &Shell) -> [Vec3; 2] {
        let middle = self.field.frame(Bone::Head).w_axis.truncate();
        [middle - shell.reach(), middle + shell.reach()]
    }

    fn moulded(&self, shell: &Shell, cover: &Cover, cell: f32) -> (MeshData, Vec<bool>) {
        let pressed = Pressed {
            shell,
            cover,
            near: 2.0 * cell,
        };
        let mesh = meshed(&pressed, self.round(shell), cell, 0.05 * self.field.unit);
        let cut = |p: Vec3| (cover.press)(p) > -0.5 * cell || (cover.sits)(p) > -cell;
        let mut gone = severed(&mesh, cut, |p| self.field.part(Bone::Head, p, cell) < 0.0);
        for (gone, &p) in gone.iter_mut().zip(&mesh.at) {
            *gone = *gone || self.field.distance(p) < -0.6 * cell || (cover.hidden)(p);
        }
        (mesh, gone)
    }

    pub(crate) fn hair(&self, goods: &mut Goods, cover: &Cover, near: bool) {
        let Some(shell) = self.shell() else {
            return;
        };
        let cell = if near { 0.021 } else { 0.062 } * self.field.unit;
        let cell = fitting(self.round(&shell), cell * cover.coarser);
        let shell = shell.stout(cell);
        let (mesh, gone) = self.moulded(&shell, cover, cell);
        let stuff = shell.hair.stuff;
        let corner = |i: usize| {
            let (at, normal) = (*mesh.at.get(i)?, *mesh.normal.get(i)?);
            let shade = mesh.colour.get(i);
            let shade = shade.map_or(1.0, |[r, ..]| f32::from(*r) / 255.0);
            let deep = 1.0 - 0.34 * shell.groove(shell.head.transform_point3(at));
            Some(Corner {
                at,
                normal,
                uv: [at.x + at.z, at.y],
                colour: stuff.colour.map(|c| c * shade * deep),
                fur: 0.0,
            })
        };
        let skin = weigh::rigid(Bone::Head, true);
        let own = goods.of(stuff.fabric);
        let (corners, _) = mesh.index.as_chunks::<3>();
        let lost = |i: &u32| gone.get(slot(*i)).copied().unwrap_or(true);
        let mut known = BTreeMap::new();
        for i in corners.iter().filter(|tri| !tri.iter().all(lost)).flatten() {
            if let Entry::Vacant(new) = known.entry(*i)
                && let Some(corner) = corner(slot(*i))
            {
                new.insert(index(own.vertices.len()));
                own.push(corner, skin);
            }
            own.indices.extend(known.get(i));
        }
    }
}
