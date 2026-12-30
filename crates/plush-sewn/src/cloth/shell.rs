use std::collections::BTreeMap;

use loom_procgen::Sdf;
use loom_render::{Skin, Vec3};

use super::cut::{Cut, Garment};
use crate::count::step;
use crate::doll::{Doll, meshed};
use crate::form::tape::Fit;
use crate::form::weigh::{Weigher, blended, rigid};
use crate::needle::goods::{Finish, Goods};
use crate::needle::kit::Kit;
use crate::needle::sheet::{Line, Sheet, Tri};
use crate::needle::thread::path;
use crate::pattern::{Bone, Piece};
use crate::stuff::Stuff;

struct Cloth<'a> {
    fit: Fit<'a>,
    garment: &'a Garment,
    under: &'a [Garment],
}

impl Sdf for Cloth<'_> {
    fn distance(&self, p: Vec3) -> f32 {
        self.garment.cloth_on(&self.fit, self.under, p)
    }
}

const TRIM: f32 = 0.034;

impl Doll {
    fn worn<'a>(
        &'a self,
        weigher: &'a Weigher<'a>,
        garment: &Garment,
    ) -> impl Fn(Vec3, Vec3) -> Skin + 'a {
        let hangs = garment.cut.hung.is_some_and(|hung| !hung.collar);
        let Cut {
            stiff,
            on,
            rim,
            mantle,
            ..
        } = *garment.cut;
        let lift = garment.lift() * weigher.unit();
        move |p, normal| {
            let deep = if rim.is_some() {
                self.fit().away(p, on).clamp(0.0, lift)
            } else {
                lift
            };
            let under = p - normal * deep;
            let own = || {
                let fit = self.fit();
                let own = weigher.skin_on(under, on);
                let own = mantle.map_or(own, |mantle| {
                    let off = fit.off_head(under) - fit.away(under, mantle);
                    let free = step(-0.02, 0.05, off / fit.tape.unit);
                    blended(own, weigher.skin_on(under, mantle), free)
                });
                let high = (p.y - fit.tape.waist) / fit.tape.unit;
                let held =
                    step(0.12, 0.02, high) * step(0.06, 0.01, fit.armward(p) / fit.tape.unit);
                if !hangs || held <= 0.0 {
                    return own;
                }
                blended(own, weigher.skin_on(under, &[Bone::Hips]), held)
            };
            stiff.map_or_else(own, |bone| rigid(bone, p.x >= 0.0))
        }
    }

    pub(crate) fn cut_out(&self, worn: &[Garment], slot: usize, cell: f32, near: bool) -> Goods {
        let mut goods = Goods::default();
        let (under, own) = worn.split_at(slot.min(worn.len()));
        let own = own.split_first();
        let Some((garment, over)) = own.filter(|(own, _)| own.cut.past.is_some()) else {
            return goods;
        };
        let garment = &if near { *garment } else { garment.far() };
        let unit = self.field.unit;
        let fit = self.fit();
        let worn_on = |piece: &Piece| garment.dresses(piece.bone) && !piece.loose;
        let [low, high] = self.field.bounds_of(worn_on);
        let room = Vec3::splat((garment.lift() + 0.05) * unit);
        let cloth = Cloth {
            fit,
            garment,
            under,
        };
        let cell = cell.min(garment.cut.cell * unit);
        let baked = meshed(&cloth, [low - room, high + room], cell, 0.05 * unit);
        let mut sheet = Sheet::new(baked, garment.stuff);
        let past = |p: Vec3| {
            garment
                .past(&fit, p)
                .map_or((-1.0, -1.0), |past| (past.open, past.join))
        };
        let open = |p: Vec3| past(p).0 + garment.tear(&fit, p);
        let lines = sheet.cut(open, false, |_| {});
        sheet.cut(|p| past(p).1, false, |_| {});
        self.trim(&mut sheet, garment, &open);
        self.tuck(&mut sheet, over);
        if garment.cut.lined {
            self.line(&mut sheet, garment, &open);
        }
        if near {
            self.joints(&mut sheet, None);
        }
        let weigher = Weigher::new(&self.field, &self.pattern);
        let skin = self.worn(&weigher, garment);
        let paint = |_: Vec3, tri: &Tri| tri.stuff.colour;
        let nap = |p: Vec3| {
            let covered = over.iter().map(|other| other.pressed(&fit, p));
            covered.fold(fit.pit(p), f32::min)
        };
        let finish = Finish {
            charts: &self.charts,
            unit,
            paint: &paint,
            fur: &nap,
            skin: &skin,
        };
        goods.add(&sheet, &finish);
        if near && garment.ragged < 0.05 {
            self.hems(&mut goods, &sheet, garment, (&lines, over), &skin);
        }
        goods
    }

    fn trim(&self, sheet: &mut Sheet, garment: &Garment, open: &impl Fn(Vec3) -> f32) {
        let band = TRIM * self.field.unit;
        let lay = |stuff: Stuff| move |tri: &mut Tri| (tri.stuff, tri.rank) = (stuff, 1);
        if let Some(stuff) = garment.trim {
            if let Some(band) = garment.cut.band {
                sheet.cut(|p| band(&self.fit(), p), true, lay(stuff));
            }
            sheet.cut(|p| -open(p) - band, true, lay(stuff));
        }
    }

    fn line(&self, sheet: &mut Sheet, garment: &Garment, open: &impl Fn(Vec3) -> f32) {
        let unit = self.field.unit;
        let shown = |tri: &&Tri| open(sheet.centre(tri)) > -0.30 * unit;
        let tris: Vec<Tri> = sheet.tris.iter().filter(shown).copied().collect();
        let mut inner = BTreeMap::new();
        for tri in tris {
            let corners = tri.corners.map(|corner| {
                *inner.entry(corner).or_insert_with(|| {
                    let normal = sheet.facing(corner);
                    let deep = garment.lining(unit);
                    sheet.at.push(sheet.place(corner) - normal * deep);
                    sheet.normal.push(-normal);
                    sheet.shade.push(0.6);
                    crate::count::index(sheet.at.len() - 1)
                })
            });
            let [a, b, c] = corners;
            sheet.tris.push(Tri {
                corners: [a, c, b],
                ..tri
            });
        }
    }

    fn tuck(&self, sheet: &mut Sheet, over: &[Garment]) {
        let hidden: Vec<bool> = sheet
            .at
            .iter()
            .map(|&p| over.iter().any(|other| other.tucks(&self.fit(), p)))
            .collect();
        let under = |corner: &u32| hidden.get(crate::count::slot(*corner)).copied();
        sheet
            .tris
            .retain(|tri| tri.corners.iter().any(|c| under(c) == Some(false)));
    }

    fn hems(
        &self,
        goods: &mut Goods,
        sheet: &Sheet,
        garment: &Garment,
        (lines, over): (&[Line], &[Garment]),
        skin: &dyn Fn(Vec3, Vec3) -> Skin,
    ) {
        let lift = garment.lift();
        let round = if garment.cut.stiff.is_some() {
            0.011
        } else {
            (lift * 0.45).clamp(0.007, 0.012)
        };
        let round = round * self.field.unit;
        for line in lines {
            let path = path(sheet, line);
            let fit = self.fit();
            let gone = |(at, _): &(Vec3, Vec3)| {
                let past = garment.past(&fit, *at);
                past.is_some_and(|past| past.join > 0.01 * self.field.unit)
                    || over.iter().any(|other| other.tucks(&fit, *at))
            };
            for run in path.split(gone).filter(|run| run.len() > 2) {
                Kit::of(goods, garment.trim.unwrap_or(garment.stuff), 0.6).hem(
                    run,
                    line.closed && run.len() == path.len(),
                    round,
                    skin,
                );
            }
        }
    }
}
