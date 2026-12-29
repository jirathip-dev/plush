mod hair;
mod loose;

pub(crate) use hair::Shell;
pub(crate) use loose::Lathed;

use loom_procgen::{Bake, BakeError, MeshData, Sdf};
use loom_render::{Skin, Vec3};

use crate::count::{float, slot, step};
use crate::face::Mask;
use crate::form::field::Field;
use crate::form::joints::Frames;
use crate::form::tape::{Fit, Tape};
use crate::form::weigh::Weigher;
use crate::needle::chart::{Chart, chart_of, charts, wound};
use crate::needle::goods::{Finish, Goods, dyed};
use crate::needle::kit::Kit;
use crate::needle::sheet::{Sheet, Tri};
use crate::needle::thread::path;
use crate::pattern::{Bone, Edge, Pattern};
use crate::stuff::Fabric;

const NEAR: f32 = 10_500.0;
const FAR: f32 = 2_300.0;
const STOUT: f32 = 0.87;
const COARSER: f32 = 1.1;
const SAMPLES: usize = 1 << 21;
pub(crate) const COARSE: f32 = 0.078;
const LIMBS: [Bone; 7] = [
    Bone::Head,
    Bone::Tail,
    Bone::Ear,
    Bone::Arm,
    Bone::Leg,
    Bone::Foot,
    Bone::Wing,
];

#[derive(Clone, Debug)]
pub(crate) struct Doll {
    pub(crate) pattern: Pattern,
    pub(crate) field: Field,
    pub(crate) rest: Frames,
    pub(crate) mask: Mask,
    pub(crate) charts: Vec<Chart>,
    pub(crate) tape: Tape,
}

struct Whole<'a>(&'a Field);

impl Sdf for Whole<'_> {
    fn distance(&self, p: Vec3) -> f32 {
        self.0.distance(p)
    }
}

pub(crate) fn meshed(
    field: &impl Sdf,
    [low, high]: [Vec3; 2],
    cell: f32,
    crevice: f32,
) -> MeshData {
    let mut cell = fitting([low, high], cell);
    let mut grow = cell;
    for _ in 0..8 {
        let bake = Bake {
            low: low - Vec3::splat(grow),
            high: high + Vec3::splat(grow),
            cell,
            crevice,
        };
        match bake.mesh(field) {
            Err(BakeError::Open) => grow += 3.0 * cell,
            Err(BakeError::TooFine) => cell *= COARSER,
            done => return done.unwrap_or_default(),
        }
    }
    MeshData::default()
}

fn fitting([low, high]: [Vec3; 2], cell: f32) -> f32 {
    let fits = |cell: &f32| {
        let bake = Bake {
            low: low - Vec3::splat(*cell),
            high: high + Vec3::splat(*cell),
            cell: *cell,
            crevice: 0.0,
        };
        match bake.lattice() {
            Ok(lattice) => lattice.count() <= SAMPLES,
            Err(why) => why != BakeError::TooFine,
        }
    };
    let cells = std::iter::successors(Some(cell), |cell| Some(cell * COARSER));
    cells.take(200).find(fits).unwrap_or(cell)
}

type Thread = (Vec<(Vec3, Vec3)>, [f32; 3]);

pub(crate) struct Cover<'a> {
    pub(crate) hidden: &'a (dyn Fn(Vec3) -> bool + Sync),
    pub(crate) fur: &'a (dyn Fn(Vec3) -> f32 + Sync),
    pub(crate) flat: &'a (dyn Fn(Vec3) -> bool + Sync),
    pub(crate) press: &'a (dyn Fn(Vec3) -> f32 + Sync),
    pub(crate) off_cloth: &'a (dyn Fn(Vec3) -> f32 + Sync),
    pub(crate) sits: &'a (dyn Fn(Vec3) -> f32 + Sync),
    pub(crate) tufts: usize,
    pub(crate) coarser: f32,
}

fn bare(sheet: &mut Sheet, cover: &Cover) {
    let covered: Vec<bool> = sheet.at.iter().map(|&p| (cover.hidden)(p)).collect();
    let hidden = |corner: &u32| covered.get(slot(*corner)).copied().unwrap_or(false);
    sheet.tris.retain(|tri| !tri.corners.iter().all(hidden));
}

impl Doll {
    pub(crate) fn new(pattern: &Pattern) -> Self {
        let pattern = &pattern.cleaned();
        let rest = Frames::rest(pattern);
        let field = Field::new(pattern, &rest);
        let shell = Shell::of(pattern, &field);
        let hair = |p: Vec3| shell.as_ref().map_or(f32::MAX, |shell| shell.distance(p));
        let mask = Mask::new(&pattern.face, &field, pattern.stuff.fabric, hair);
        Self {
            charts: charts(&field),
            tape: Tape::new(pattern, &field),
            pattern: pattern.clone(),
            field,
            rest,
            mask,
        }
    }

    pub(crate) const fn fit(&self) -> Fit<'_> {
        Fit {
            field: &self.field,
            tape: &self.tape,
        }
    }

    pub(crate) fn coarse(&self, cell: f32) -> MeshData {
        meshed(&Whole(&self.field), self.field.bounds(), cell, cell)
    }

    pub(crate) fn stout(&self, cell: f32) -> Self {
        Self {
            field: self.field.stout(STOUT * cell),
            ..self.clone()
        }
    }

    pub(crate) fn far_cell(&self, coarse: &MeshData) -> f32 {
        let tris = float(coarse.index.len() / 3);
        let cell = COARSE * (tris / FAR).sqrt().clamp(0.7, 1.6);
        fitting(self.field.bounds(), cell * self.field.unit)
    }

    pub(crate) fn fine_cell(&self, coarse: &MeshData) -> f32 {
        let tris = float(coarse.index.len() / 3).max(200.0);
        let cell = COARSE * (tris / NEAR).sqrt();
        fitting(
            self.field.bounds(),
            cell.clamp(0.018, 0.05) * self.field.unit,
        )
    }

    pub(crate) fn fine(&self, cell: f32) -> MeshData {
        meshed(
            &Whole(&self.field),
            self.field.bounds(),
            cell,
            0.07 * self.field.unit,
        )
    }

    pub(crate) fn sew(&self, mesh: MeshData, cover: &Cover, near: bool) -> (Goods, usize) {
        let mut goods = Goods::default();
        let mut sheet = Sheet::new(mesh, self.pattern.stuff);
        bare(&mut sheet, cover);
        let mut threads = self.patches(&mut sheet);
        if near {
            self.joints(&mut sheet, Some(&mut threads));
        }
        let weigher = Weigher::new(&self.field, &self.pattern);
        let skin = |p: Vec3, _: Vec3| weigher.skin(p);
        let paint = |p: Vec3, tri: &Tri| self.paint(p, tri);
        let fit = self.fit();
        let fur = |p: Vec3| {
            let own = self.mask.bare(p).min((cover.fur)(p)).min(fit.pit(p));
            own * fit.cropped(p)
        };
        let finish = Finish {
            charts: &self.charts,
            unit: self.field.unit,
            paint: &paint,
            fur: &fur,
            skin: &skin,
        };
        goods.add(&sheet, &finish);
        self.hair(&mut goods, cover, near);
        let cut = goods.triangles();
        self.tufts(&mut goods, cover, near);
        if near {
            self.stitch(&mut goods, threads, &skin);
        }
        let sewn_on = goods.triangles() - cut;
        (goods, sewn_on)
    }

    fn patches(&self, sheet: &mut Sheet) -> Vec<Thread> {
        let mut threads = Vec::new();
        for (i, patch) in self.pattern.patches.iter().enumerate() {
            if matches!(patch.edge, Edge::Soft(_)) {
                continue;
            }
            let area = |p: Vec3| self.field.area(&patch.area, p);
            let lay = |tri: &mut Tri| (tri.stuff, tri.rank) = (patch.stuff, i + 1);
            for line in sheet.cut(area, true, lay) {
                if let Edge::Sewn(colour) = patch.edge {
                    threads.push((path(sheet, &line), colour));
                }
            }
        }
        threads
    }

    fn stitch(&self, goods: &mut Goods, threads: Vec<Thread>, skin: &dyn Fn(Vec3, Vec3) -> Skin) {
        let gauge = [0.050, 0.030, 0.0052].map(|size| size * self.field.unit);
        for (path, colour) in threads {
            Kit {
                goods: &mut *goods,
                stuff: Fabric::FELT.dyed(colour),
                nap: 0.0,
            }
            .stitches(&path, gauge, skin);
        }
    }

    pub(crate) fn joints(&self, sheet: &mut Sheet, mut threads: Option<&mut Vec<Thread>>) {
        let yarn = sheet.tris.iter().any(|tri| wound(tri.stuff.fabric));
        let thread = self.pattern.seams.filter(|_| threads.is_some());
        if !yarn && thread.is_none() {
            return;
        }
        let has = |bone: Bone| {
            self.pattern
                .pieces
                .iter()
                .any(|piece| piece.bone.whole() == bone && !piece.loose)
        };
        for bone in LIMBS.into_iter().filter(|bone| has(*bone)) {
            let chart = chart_of(&self.charts, bone);
            let seam = |p: Vec3| self.field.seam(p, |own| own.whole() == bone);
            for line in sheet.cut(seam, true, |tri| tri.chart = chart) {
                if let Some((threads, colour)) = threads.as_mut().zip(thread) {
                    threads.push((path(sheet, &line), colour));
                }
            }
        }
    }

    fn paint(&self, p: Vec3, tri: &Tri) -> [f32; 3] {
        let mut colour = tri.stuff.colour;
        for patch in self.pattern.patches.iter().skip(tri.rank) {
            if let Edge::Soft(soft) = patch.edge {
                let d = self.field.area(&patch.area, p);
                colour = dyed(colour, patch.stuff.colour, d, soft);
            }
        }
        let head = self.field.frame(Bone::Head).w_axis.truncate();
        if let Some(blush) = self.pattern.face.blush
            && p.z > head.z
        {
            let off = (p.with_x(p.x.abs()) - head).truncate() - blush.at;
            let far = (off / blush.size.max(loom_render::Vec2::splat(1e-3)) * 2.0).length();
            colour = crate::count::blend(colour, blush.colour, 0.40 * step(1.0, 0.15, far));
        }
        colour
    }
}
