use loom_procgen::MeshData;

use super::sewing::{Sewing, beside};
use crate::count::{float, whole};
use crate::doll::Doll;
use crate::fleece::Hard;
use crate::needle::goods::{Goods, SewnMesh};
use crate::stuff::{Fabric, Shine};

const NEAR: f32 = 25_000.0;
const REFITS: usize = 8;
const TUFTS: [usize; 2] = [11_000, 4_000];

#[derive(Clone, Debug)]
pub(super) struct Side {
    near: bool,
    cell: f32,
    coarser: f32,
    power: f32,
    refits: usize,
    last: Option<(f32, f32)>,
    todo: Todo,
    rest: Goods,
    goods: Goods,
    sewn_on: usize,
    done: Level,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Level {
    pub(super) meshes: Vec<SewnMesh>,
    pub(super) hard: Hard,
    pub(super) cells: [f32; 2],
}

#[derive(Clone, Debug)]
enum Todo {
    Rest,
    Mesh,
    Body(Box<Doll>, MeshData),
    Cut(Box<Doll>, usize),
    Finish,
    Nothing,
}

impl Side {
    pub(super) fn new(near: bool, cell: f32) -> Self {
        Self {
            near,
            cell,
            coarser: 1.0,
            power: 0.62,
            refits: if near { REFITS } else { 0 },
            last: None,
            todo: Todo::Rest,
            rest: Goods::default(),
            goods: Goods::default(),
            sewn_on: 0,
            done: Level::default(),
        }
    }

    pub(super) fn step(&mut self, sewing: &Sewing) -> bool {
        self.todo = match std::mem::replace(&mut self.todo, Todo::Nothing) {
            Todo::Rest => {
                self.rest = sewing.rest(self.near);
                Todo::Mesh
            }
            Todo::Mesh => {
                let doll = Box::new(sewing.doll.stout(self.coarser(sewing)));
                let mesh = self.skin(&doll);
                Todo::Body(doll, mesh)
            }
            Todo::Body(doll, mesh) => {
                (self.goods, self.sewn_on) = sewing.body(&doll, mesh, self.near, self.share());
                self.cut_from(sewing, doll, 0)
            }
            Todo::Cut(doll, slot) => {
                let cell = self.coarser(sewing);
                let cut = doll.cut_out(&sewing.worn, slot, cell, self.near);
                self.goods.join(cut);
                self.cut_from(sewing, doll, slot + 1)
            }
            Todo::Finish => {
                self.finish(sewing);
                Todo::Nothing
            }
            Todo::Nothing => return false,
        };
        true
    }

    pub(super) fn at_once(mut self, sewing: &Sewing) -> Level {
        loop {
            if matches!(self.todo, Todo::Mesh) {
                self.todo = self.round(sewing);
            } else if !self.step(sewing) {
                return self.done;
            }
        }
    }

    pub(super) fn done(self) -> Level {
        self.done
    }

    fn round(&mut self, sewing: &Sewing) -> Todo {
        let (cell, near) = (self.coarser(sewing), self.near);
        let doll = &sewing.doll.stout(cell);
        let cut = |slot| move || doll.cut_out(&sewing.worn, slot, cell, near);
        let cuts: Vec<_> = (0..sewing.worn.len()).map(cut).collect();
        let body = || sewing.body(doll, self.skin(doll), near, self.share());
        let ((goods, sewn_on), cuts) = beside(&cuts, body);
        (self.goods, self.sewn_on) = (goods, sewn_on);
        for cut in cuts {
            self.goods.join(cut);
        }
        self.refit()
    }

    fn cut_from(&mut self, sewing: &Sewing, doll: Box<Doll>, slot: usize) -> Todo {
        if slot < sewing.worn.len() {
            Todo::Cut(doll, slot)
        } else {
            self.refit()
        }
    }

    fn coarser(&self, sewing: &Sewing) -> f32 {
        let worn = float(sewing.worn.len());
        let [bare, each] = if self.near {
            [1.0, 0.032]
        } else {
            [1.1, 0.038]
        };
        self.cell * (bare + each * worn)
    }

    fn skin(&self, doll: &Doll) -> MeshData {
        if self.near {
            doll.fine(self.cell)
        } else {
            doll.coarse(self.cell)
        }
    }

    fn most(&self) -> f32 {
        NEAR - float(self.rest.triangles())
    }

    fn tufts(&self) -> usize {
        if self.near {
            whole(self.most() * 0.5, TUFTS[0])
        } else {
            TUFTS[1]
        }
    }

    fn share(&self) -> (usize, f32) {
        (self.tufts(), self.coarser)
    }

    fn refit(&mut self) -> Todo {
        let (all, most) = (float(self.goods.triangles()), self.most());
        if self.refits == 0 || all <= most {
            return Todo::Finish;
        }
        self.refits -= 1;
        let fixed = float(self.sewn_on);
        if let Some((coarser, cut)) = self.last {
            let left = (all - fixed).max(1.0);
            let least = coarser.ln() / 1.5;
            self.power = (coarser.ln() / (cut / left).ln().max(least)).max(0.5);
        }
        let room = (most - NEAR * 0.03 - fixed).max(NEAR * 0.2);
        let cut = (all - fixed).max(room);
        let coarser = (cut / room).powf(self.power).max(1.02);
        self.cell *= coarser;
        self.coarser *= coarser;
        self.last = Some((coarser, cut));
        Todo::Mesh
    }

    fn finish(&mut self, sewing: &Sewing) {
        let mut goods = std::mem::take(&mut self.goods);
        goods.join(std::mem::take(&mut self.rest));
        let hard = hard(&goods, &sewing.doll, self.near);
        if !self.near {
            goods = plain(goods, sewing.doll.pattern.stuff.fabric);
        }
        let meshes = finished(goods, &hard, sewing.doll.field.unit, self.near);
        self.done = Level {
            meshes,
            hard,
            cells: [self.cell, self.coarser(sewing)],
        };
    }
}

fn plain(goods: Goods, body: Fabric) -> Goods {
    let far = |fabric: Fabric| fabric.weave().far;
    let hard = |fabric: Fabric| matches!(fabric.weave().shine, Shine::Hard { .. });
    let soft = if far(body) { body } else { Fabric::FELT };
    let shiny = goods
        .by
        .keys()
        .copied()
        .find(|own| far(*own) && *own != Fabric::GLOSS && hard(*own));
    let mut out = Goods::default();
    for (fabric, mut mesh) in goods.by {
        if fabric != soft {
            mesh.fur.fill(0.0);
        }
        let worn = shiny.filter(|_| hard(fabric)).unwrap_or(Fabric::FELT);
        let to = if fabric == soft { soft } else { worn };
        out.of(to).extend(mesh);
    }
    out
}

fn hard(goods: &Goods, doll: &Doll, near: bool) -> Hard {
    if !goods.by.keys().any(|fabric| fabric.keeps_clear()) {
        return Hard::default();
    }
    let mut nose = Goods::default();
    doll.mask.sew_nose(&mut nose, near);
    let firm = |mesh: &&SewnMesh| matches!(mesh.fabric.weave().shine, Shine::Hard { .. });
    let mut tris: Vec<_> = goods
        .by
        .values()
        .filter(firm)
        .flat_map(SewnMesh::faces)
        .collect();
    tris.extend(nose.by.values().flat_map(SewnMesh::faces));
    Hard::new(&tris)
}

fn finished(goods: Goods, hard: &Hard, unit: f32, near: bool) -> Vec<SewnMesh> {
    let meshes = goods
        .by
        .into_values()
        .filter(|mesh| !mesh.indices.is_empty());
    meshes
        .map(|mut mesh| {
            mesh.coat = mesh.pelt(hard, unit).coat(mesh.fabric, near);
            mesh
        })
        .collect()
}
