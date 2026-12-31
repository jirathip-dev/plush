use loom_render::{Mat4, Vec3};

use super::hems::{Under, held};
use super::net::{Hit, Net, Skinned, normals};
use super::{Fitted, Limb};
use crate::count::{float, slot};
use crate::form::weigh::pulls;

const DEEP: f32 = 0.012;
const POKES: f32 = 0.06;
const CLOSE: f32 = 0.15;
const HANGS: f32 = 0.4;
const FOLDS: f32 = 0.002;
const LEAST: f32 = 0.05;
const MOSTLY: f32 = 0.4;
const BELOW: f32 = -0.7;

#[derive(Clone, Debug, Default)]
pub(super) struct Dressed {
    pub(super) body: Skinned,
    pub(super) cloth: Skinned,
    pub(super) garments: Vec<usize>,
    drawn: Vec<bool>,
    tall: f32,
    limbs: Vec<Limbs>,
    over: Vec<Limbs>,
    under: Vec<Under>,
    held: Vec<bool>,
}

#[derive(Clone, Debug, Default)]
struct Limbs {
    own: Vec<Limb>,
    hangs: bool,
}

impl Limbs {
    fn of(skinned: &Skinned, corners: &[usize], least: f32) -> Self {
        let skins = corners.iter().filter_map(|i| skinned.skins.get(*i));
        let mut all: Vec<(Option<Limb>, f32)> = Vec::new();
        for (joint, share) in skins.flat_map(pulls) {
            let limb = Limb::moving(joint);
            match all.iter_mut().find(|(own, _)| *own == limb) {
                Some((_, sum)) => *sum += share,
                None => all.push((limb, share)),
            }
        }
        all.retain(|(_, share)| *share > least);
        Self {
            hangs: all.iter().any(|(limb, _)| limb.is_none()),
            own: all.into_iter().filter_map(|(limb, _)| limb).collect(),
        }
    }

    fn dress(&self, body: &Self) -> bool {
        let own = |limb: &Limb| self.own.contains(limb) || self.hangs && limb.hung_over();
        body.own.iter().any(own)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Fits,
    Pokes,
    Bare,
}

struct Scene {
    at: Vec<Vec3>,
    ways: Vec<Vec3>,
    body: Net,
    cloth: Net,
}

impl Dressed {
    pub(super) fn new(body: Skinned, drawn: Vec<bool>, tall: f32) -> Self {
        Self {
            body,
            drawn,
            tall,
            ..Self::default()
        }
    }

    pub(super) fn ready(mut self, hem: f32) -> Self {
        let body = 0..self.body.at.len();
        self.limbs = body.map(|i| Limbs::of(&self.body, &[i], MOSTLY)).collect();
        let tris = self.cloth.tris.iter().map(|tri| tri.map(slot));
        self.over = tris
            .map(|tri| Limbs::of(&self.cloth, &tri, LEAST))
            .collect();
        let rest = self.scene(&[]);
        let under = (0..self.limbs.len()).map(|i| self.rests(&rest, i));
        self.under = under.collect();
        let Skinned { at, tris, .. } = &self.body;
        self.held = held(at, tris, &self.under, hem * self.tall);
        self
    }

    pub(super) fn at_rest(&self) -> impl Iterator<Item = bool> {
        self.under.iter().map(|own| own.cloth)
    }

    fn scene(&self, palette: &[Mat4]) -> Scene {
        let at = self.body.posed(palette);
        Scene {
            ways: normals(&at, &self.body.tris),
            body: Net::new(&at, &self.body.tris),
            cloth: Net::new(&self.cloth.posed(palette), &self.cloth.tris),
            at,
        }
    }

    fn dresses(&self, tri: usize, i: usize) -> bool {
        let both = self.over.get(tri).zip(self.limbs.get(i));
        both.is_some_and(|(cloth, body)| cloth.dress(body))
    }

    fn over(&self, scene: &Scene, i: usize, [at, way]: [Vec3; 2]) -> impl Iterator<Item = Hit> {
        let from = at - way * DEEP * self.tall;
        let met = scene.cloth.met([from, way], (HANGS + DEEP) * self.tall);
        met.filter(move |hit| {
            let hangs = self.over.get(hit.tri).is_some_and(|own| own.hangs);
            (hangs || hit.far < (CLOSE + DEEP) * self.tall) && self.dresses(hit.tri, i)
        })
    }

    fn pokes(&self, scene: &Scene, i: usize, [at, out]: [Vec3; 2]) -> bool {
        let mut met = scene.cloth.met([at, -out], POKES * self.tall);
        met.any(|hit| hit.faces.dot(out) > 0.5 && self.dresses(hit.tri, i))
    }

    fn rests(&self, scene: &Scene, i: usize) -> Under {
        let Some((at, out)) = scene.at.get(i).copied().zip(scene.ways.get(i).copied()) else {
            return Under::default();
        };
        let ways = [out, level(out)];
        let hits: Vec<Hit> = ways
            .into_iter()
            .flat_map(|way| self.over(scene, i, [at, way]))
            .collect();
        let close = hits.iter().filter_map(|hit| {
            let hangs = self.over.get(hit.tri).is_none_or(|own| own.hangs);
            self.garments.get(hit.tri).filter(|_| !hangs).copied()
        });
        Under {
            close: close.collect(),
            cloth: !hits.is_empty() || self.pokes(scene, i, [at, out]),
        }
    }

    fn state(&self, scene: &Scene, i: usize, [at, out]: [Vec3; 2]) -> State {
        let ways = [out, level(out)];
        let mut ways = ways.into_iter().map(|way| [at, way]);
        let folds = |ray| {
            let mut met = scene.body.met(ray, CLOSE * self.tall);
            met.any(|hit| hit.far > FOLDS * self.tall)
        };
        let hidden = |ray| self.over(scene, i, ray).next().is_some() || folds(ray);
        if ways.any(hidden) {
            State::Fits
        } else if self.pokes(scene, i, [at, out]) {
            let drawn = self.drawn.get(i) == Some(&true);
            if drawn { State::Pokes } else { State::Fits }
        } else if out.y < BELOW {
            State::Fits
        } else {
            State::Bare
        }
    }

    pub(super) fn fit(&self, palette: &[Mat4]) -> Fitted {
        let scene = self.scene(palette);
        let own = scene.at.iter().zip(&scene.ways).zip(&self.held).enumerate();
        let held = own.filter(|(_, (_, held))| **held);
        let states: Vec<State> = held
            .map(|(i, ((at, out), _))| self.state(&scene, i, [*at, *out]))
            .collect();
        let all = float(states.len()).max(1.0);
        let share = |is| float(states.iter().filter(|own| **own == is).count()) / all;
        Fitted {
            poking: share(State::Pokes),
            bare: share(State::Bare),
            covered: float(states.len()) / float(self.held.len()).max(1.0),
        }
    }
}

fn level(out: Vec3) -> Vec3 {
    out.with_y(out.y.max(0.0)).normalize_or(Vec3::Y)
}
