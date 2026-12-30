use loom_render::Vec3;

use crate::count::{finite, float, mix, step};
use crate::form::field::Kept;
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

pub(super) const TUCK: f32 = 0.034;
const LAYER: f32 = 0.006;
const ENDS: f32 = 0.02;

/// One garment as data. Sizes are shares of the wearer, so one definition fits every pattern.
#[derive(Clone, Copy, Debug)]
pub struct Garment {
    pub(super) cut: &'static Cut,
    pub stuff: Stuff,
    /// A band along the open edges.
    pub trim: Option<Stuff>,
    /// How far it reaches, 0 to 1: a skirt or cape to the ground, trousers to the ankle, boots to the hip, gloves to the shoulder.
    pub length: f32,
    /// How far sleeves reach along the arm, 0 to 1.
    pub sleeve: f32,
    /// How far a skirt or cape spreads as it falls.
    pub flare: f32,
    /// How loosely it sits, 1 as cut.
    pub ease: f32,
    /// How torn the lower edges are: 0 hemmed, 1 in tatters.
    pub ragged: f32,
}

#[derive(Debug)]
pub(super) struct Cut {
    pub(super) name: &'static str,
    pub(super) lift: f32,
    pub(super) clear: f32,
    pub(super) cell: f32,
    pub(super) smooth: f32,
    pub(super) on: &'static [Bone],
    pub(super) stiff: Option<Bone>,
    pub(super) rim: Option<f32>,
    pub(super) mantle: Option<&'static [Bone]>,
    pub(super) usual: [f32; 3],
    pub(super) lined: bool,
    pub(super) hung: Option<Hung>,
    pub(super) shape: fn(&Fit, Vec3, f32) -> f32,
    pub(super) past: Option<fn(&Fit, &Garment, Vec3) -> Past>,
    pub(super) band: Option<fn(&Fit, Vec3) -> f32>,
    pub(super) keeps: Option<fn(&Fit, Vec3) -> bool>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Hung {
    pub(super) span: [f32; 2],
    pub(super) columns: usize,
    pub(super) collar: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Past {
    pub(super) open: f32,
    pub(super) join: f32,
}

impl Past {
    pub(super) const fn open(open: f32) -> Self {
        Self { open, join: -1.0 }
    }

    pub(super) fn most(self) -> f32 {
        self.open.max(self.join)
    }
}

impl Cut {
    pub(super) const PLAIN: Self = Self {
        name: "plain",
        lift: 0.02,
        clear: 0.0,
        cell: f32::MAX,
        smooth: 0.035,
        on: &[Bone::Hips],
        stiff: None,
        rim: None,
        mantle: None,
        usual: [0.5, 0.0, 0.0],
        lined: false,
        hung: None,
        shape: |_, _, d| d,
        past: None,
        band: None,
        keeps: None,
    };
}

impl PartialEq for Garment {
    fn eq(&self, other: &Self) -> bool {
        let sizes = |g: &Self| [g.length, g.sleeve, g.flare, g.ease, g.ragged].map(f32::to_bits);
        self.cut.name == other.cut.name
            && (self.stuff, self.trim) == (other.stuff, other.trim)
            && sizes(self) == sizes(other)
    }
}

impl Garment {
    pub(super) const fn of(cut: &'static Cut, stuff: Stuff) -> Self {
        let [length, sleeve, flare] = cut.usual;
        Self {
            cut,
            stuff,
            trim: None,
            length,
            sleeve,
            flare,
            ease: 1.0,
            ragged: 0.0,
        }
    }

    #[must_use]
    pub const fn trimmed(self, stuff: Stuff) -> Self {
        Self {
            trim: Some(stuff),
            ..self
        }
    }

    #[must_use]
    pub const fn long(self, length: f32) -> Self {
        Self { length, ..self }
    }

    #[must_use]
    pub const fn sleeved(self, sleeve: f32) -> Self {
        Self { sleeve, ..self }
    }

    #[must_use]
    pub const fn flared(self, flare: f32) -> Self {
        Self { flare, ..self }
    }

    #[must_use]
    pub const fn eased(self, ease: f32) -> Self {
        Self { ease, ..self }
    }

    #[must_use]
    pub const fn torn(self, ragged: f32) -> Self {
        Self { ragged, ..self }
    }

    pub(crate) fn cleaned(self) -> Self {
        let within = |x: f32, high: f32| finite(x, 0.0).clamp(0.0, high);
        Self {
            length: within(self.length, 1.0),
            sleeve: within(self.sleeve, 1.0),
            flare: within(self.flare, 1.0),
            ease: within(self.ease, 3.0).max(0.6),
            ragged: within(self.ragged, 1.0),
            ..self
        }
    }

    pub(crate) fn over(self, under: &[Self]) -> Self {
        let below = under.iter().filter(|other| self.meets(other));
        let high = below.map(Self::lift).fold(0.0, f32::max);
        let least = (high + LAYER) / self.cut.lift;
        if high > 0.0 {
            Self {
                ease: self.ease.max(least),
                ..self
            }
        } else {
            self
        }
    }

    fn meets(&self, other: &Self) -> bool {
        self.cut.on.iter().any(|bone| other.dresses(*bone))
    }

    pub(super) fn far(self) -> Self {
        Self {
            ease: self.ease + self.cut.clear / self.cut.lift,
            ..self
        }
    }

    pub(super) fn lift(&self) -> f32 {
        self.cut.lift * self.ease
    }

    pub(super) fn lining(&self, unit: f32) -> f32 {
        if self.cut.lined {
            self.lift() * unit * 0.45
        } else {
            0.0
        }
    }

    pub(crate) const fn hangs(&self) -> bool {
        self.cut.hung.is_some()
    }

    pub(crate) fn dresses(&self, bone: Bone) -> bool {
        self.cut.on.contains(&bone)
    }

    pub(super) fn cloth(&self, fit: &Fit, p: Vec3) -> f32 {
        let loose = (self.cut.shape)(fit, p, self.close(fit, p));
        let rim = self.cut.rim.zip(self.past(fit, p));
        rim.map_or(loose, |(rim, past)| {
            let unit = fit.tape.unit;
            let near = step(-0.20, -0.04, past.most() / unit);
            let on = |kept: &Kept| kept.sewn(self.cut.on);
            let drawn = || fit.field.sewn(p, 0.03 * unit, on) - rim * unit;
            if near > 0.0 {
                mix(loose, loose.max(drawn()), near)
            } else {
                loose
            }
        })
    }

    pub(super) fn cloth_on(&self, fit: &Fit, under: &[Self], p: Vec3) -> f32 {
        let unit = fit.tape.unit;
        let own = self.cloth(fit, p);
        let mut deep = own;
        for (i, other) in under.iter().rev().enumerate() {
            if self.meets(other) && other.cut.past.is_some() {
                let in_by = LAYER * unit * float(i + 1);
                let bare = other.bare(fit, p);
                if bare - other.lift() * unit - in_by >= deep {
                    continue;
                }
                let over = bare - other.lift() * other.snug(fit, p) * unit - in_by;
                if over >= deep {
                    continue;
                }
                let ends = self.cut.rim.and_then(|_| other.past(fit, p));
                let ends = ends.map_or(over, |past| past.most() - ENDS * unit);
                deep = deep.min(over.max(ends));
            }
        }
        if deep < own {
            let past = self.past(fit, p).map_or(-1.0, Past::most);
            own.min(deep.max(past.max(self.off(fit, p)) - TUCK * unit))
        } else {
            own
        }
    }

    fn close(&self, fit: &Fit, p: Vec3) -> f32 {
        self.bare(fit, p) - self.lift() * self.snug(fit, p) * fit.tape.unit
    }

    fn bare(&self, fit: &Fit, p: Vec3) -> f32 {
        let on = |kept: &Kept| kept.whole(self.cut.on);
        fit.field.sewn(p, self.cut.smooth * fit.tape.unit, on)
    }

    fn snug(&self, fit: &Fit, p: Vec3) -> f32 {
        if self.dresses(Bone::Arm) {
            fit.snug(p, self.sleeve)
        } else {
            1.0
        }
    }

    pub(super) fn past(&self, fit: &Fit, p: Vec3) -> Option<Past> {
        self.cut
            .past
            .map(|past| past(fit, self, p.with_x(p.x.abs())))
    }

    pub(crate) fn pressed(&self, fit: &Fit, p: Vec3) -> f32 {
        let past = self.past(fit, p);
        past.map_or(1.0, |past| {
            let past = past.most() / fit.tape.unit;
            if past < 0.0 && !self.under(fit, p) {
                1.0
            } else {
                step(0.004, 0.05, past)
            }
        })
    }
}

#[cfg(test)]
pub(super) fn hides(garment: Garment, bone: Bone) -> f32 {
    let body = crate::pattern::Build::default().pattern(garment.stuff);
    let doll = crate::doll::Doll::new(&body);
    let mesh = doll.coarse(0.078 * doll.field.unit);
    let own = |p: &&Vec3| doll.field.seam(**p, |own| own == bone) < 0.0;
    let all: Vec<&Vec3> = mesh.at.iter().filter(own).collect();
    let hidden = all.iter().filter(|p| garment.covers(&doll.fit(), ***p));
    float(hidden.count()) / float(all.len().max(1))
}
