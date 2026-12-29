use loom_procgen::MeshData;
use loom_render::Vec3;

use super::place::soles;
use super::side::{Level, Side};
use super::{Outfit, Sewn};
use crate::cloth::{Drape, Garment, ROWS, columns};
use crate::count::float;
use crate::doll::{COARSE, Cover, Doll};
use crate::face::FACE;
use crate::form::joints::{BODY, JAW, Link, RUNGS};
use crate::hard::Prop;
use crate::needle::goods::{Goods, SewnMesh};
use crate::pattern::{Bone, Pattern};

const MOST: usize = 256;
const SEEN: f32 = 1e-3;

#[derive(Clone, Debug)]
pub(super) struct Sewing {
    pub(super) doll: Doll,
    pub(super) worn: Vec<Garment>,
    drapes: Vec<Drape>,
    props: Vec<Prop>,
    unhung: Vec<Garment>,
}

impl Sewing {
    pub(super) fn new(pattern: &Pattern, outfit: &Outfit) -> Self {
        let mut worn: Vec<Garment> = Vec::new();
        for garment in &outfit.garments {
            worn.push(garment.cleaned().over(&worn));
        }
        let doll = Doll::new(&roomy(pattern, &worn));
        let mut drapes: Vec<Drape> = Vec::new();
        let shares = columns(&worn, (MOST - BODY - FACE) / ROWS);
        for (garment, &share) in worn.iter().zip(&shares).filter(|(_, share)| **share > 0) {
            let first = BODY + FACE + drapes.iter().map(Drape::joints).sum::<usize>();
            drapes.extend(Drape::new(&doll, garment, share, first));
        }
        let given = outfit.garments.iter().zip(&shares);
        let unhung = given.filter(|(garment, share)| garment.hangs() && **share == 0);
        Self {
            unhung: unhung.map(|(garment, _)| *garment).collect(),
            doll,
            worn,
            drapes,
            props: outfit.props.clone(),
        }
    }

    pub(super) fn sides(&self) -> [Side; 2] {
        let doll = &self.doll;
        let coarse = doll.coarse(COARSE * doll.field.unit);
        let cell = doll.fine_cell(&coarse) * (1.0 + 0.012 * float(self.worn.len()));
        [
            Side::new(true, cell),
            Side::new(false, doll.far_cell(&coarse)),
        ]
    }

    pub(super) fn at_once(self) -> Sewn {
        let [near, mut far] = self.sides();
        let aside = || near.clone().at_once(&self);
        let (far, near) = beside(&[aside], || {
            while far.step(&self) {}
            far.done()
        });
        self.sewn(near.into_iter().next().unwrap_or_default(), far)
    }

    pub(super) fn sewn(self, near: Level, far: Level) -> Sewn {
        Sewn {
            jaw: chews(&near.meshes, &self.doll),
            soles: soles(&self.doll, &near.meshes),
            near,
            far,
            unhung: self.unhung,
            drapes: self.drapes,
            props: self.props,
            doll: self.doll,
        }
    }

    pub(super) fn body(
        &self,
        doll: &Doll,
        mesh: MeshData,
        near: bool,
        (tufts, coarser): (usize, f32),
    ) -> (Goods, usize) {
        let fit = doll.fit();
        let hidden = |p: Vec3| {
            let covered = self.worn.iter().any(|g| g.covers(&fit, p));
            covered && !self.worn.iter().any(|g| g.keeps(&fit, p))
        };
        let fur = |p: Vec3| {
            let pressed = self.worn.iter().map(|g| g.pressed(&fit, p));
            let hung = self.drapes.iter().map(|drape| drape.pressed(p));
            pressed.chain(hung).fold(1.0, f32::min)
        };
        let balls: Vec<_> = self.props.iter().filter_map(|p| p.flattens(doll)).collect();
        let flat = |p: Vec3| {
            let hung = self.drapes.iter().any(|drape| drape.shades(p));
            hung || balls.iter().any(|(at, round)| at.distance(p) < *round)
        };
        let on_head = || self.worn.iter().filter(|g| g.dresses(Bone::Head));
        let press = |p: Vec3| {
            let press = on_head().map(|g| g.squeezes(&fit, p));
            press.fold(f32::MIN, f32::max)
        };
        let off_cloth = |p: Vec3| {
            let off = on_head().map(|g| g.off_cloth(&fit, p));
            off.fold(f32::MAX, f32::min)
        };
        let seats: Vec<_> = self.props.iter().filter_map(|p| p.sits(doll)).collect();
        let sits = |p: Vec3| {
            let sits = seats.iter().map(|seat| seat.squeezes(p));
            sits.fold(f32::MIN, f32::max)
        };
        let cover = Cover {
            hidden: &hidden,
            fur: &fur,
            flat: &flat,
            press: &press,
            off_cloth: &off_cloth,
            sits: &sits,
            tufts,
            coarser,
        };
        doll.sew(mesh, &cover, near)
    }

    pub(super) fn rest(&self, near: bool) -> Goods {
        let mut goods = Goods::default();
        for (i, drape) in self.drapes.iter().enumerate() {
            let over = self.drapes.get(i + 1..).unwrap_or_default();
            goods.join(drape.weave(&self.doll, over, near));
        }
        for prop in &self.props {
            goods.stiff(|goods| prop.sew(&self.doll, goods, near));
        }
        let skin = self.doll.pattern.stuff;
        self.doll.mask.sew(&mut goods, skin, near);
        goods
    }
}

fn chews(meshes: &[SewnMesh], doll: &Doll) -> bool {
    let pivot = doll.rest.origin(Bone::Jaw, false);
    let least = SEEN * doll.top() / JAW;
    let turn = |joint: u8| {
        let own = |rung: &usize| Link::Jaw.rung(false, *rung) == usize::from(joint);
        let rung = (1..=RUNGS).find(own).unwrap_or(0);
        float(rung) / float(RUNGS)
    };
    let mut corners = meshes
        .iter()
        .flat_map(|mesh| mesh.vertices.iter().zip(&mesh.skins));
    corners.any(|(vertex, skin)| {
        let pulls = skin.joints.into_iter().zip(skin.weights);
        let share: f32 = pulls.map(|(joint, weight)| turn(joint) * weight).sum();
        let off = Vec3::from(vertex.at) - pivot;
        share > 0.0 && share * off.with_x(0.0).length() > least
    })
}

pub(super) fn beside<T: Default + Send, O>(
    jobs: &[impl Fn() -> T + Sync],
    own: impl FnOnce() -> O,
) -> (O, Vec<T>) {
    std::thread::scope(|scope| {
        let start = |job| std::thread::Builder::new().spawn_scoped(scope, job).ok();
        let started: Vec<_> = jobs.iter().map(|job| (job, start(job))).collect();
        let own = own();
        let done = started.into_iter().map(|(job, thread)| match thread {
            Some(thread) => thread.join().unwrap_or_default(),
            None => job(),
        });
        (own, done.collect())
    })
}

fn roomy(pattern: &Pattern, worn: &[Garment]) -> Pattern {
    let mut own = pattern.clone();
    if worn.iter().any(|garment| garment.dresses(Bone::Hips)) {
        let by = own.skull().x * 0.13;
        own.wing += Vec3::new(by, 0.0, -by);
        own.wing_out += 0.27;
    }
    own
}
