use loom_render::{Coat, MAX_ROOTS, Vec3};

use super::strand::{Chances, Place, Points};
use super::{Lay, Pelt};
use crate::count::{float, index, slot, whole};
use crate::stuff::Wool;

/// The most fibres that one film holds, about a gigabyte of them. A bare toy at its recipe's own density takes about a third of that.
pub const MOST_FIBRES: u32 = PASSES * MAX_ROOTS;

const PASSES: u32 = 16;
const SHORTEST: f32 = 1e-6;

/// Round fibres as plain data, for a path tracer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fibres {
    /// Each point's place and half its thickness, `POINTS` a fibre.
    pub points: Vec<[f32; 4]>,
    /// Each fibre's linear colour.
    pub colours: Vec<[f32; 3]>,
}

/// A film that would hold more than [`MOST_FIBRES`]. None of it was grown: ask for a smaller share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooMany {
    /// How many fibres were asked for.
    pub wanted: f32,
}

impl std::fmt::Display for TooMany {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let wanted = self.wanted;
        write!(
            f,
            "a film of {wanted} fibres is over the {MOST_FIBRES} it may hold"
        )
    }
}

impl std::error::Error for TooMany {}

impl TooMany {
    pub(crate) fn check(wanted: f32) -> Result<(), Self> {
        if wanted > float(slot(PASSES)) * pass() {
            return Err(Self { wanted });
        }
        Ok(())
    }
}

fn pass() -> f32 {
    float(slot(MAX_ROOTS >> 8)) * 256.0
}

impl Pelt<'_> {
    /// The film level: the fibres of a wool in the same tufts as its live coat, at a `share` of the recipe's density. Over [`MOST_FIBRES`] none is grown.
    pub fn fibres(&self, wool: &Wool, share: f32) -> Result<Fibres, TooMany> {
        self.film(wool, share, None)
    }

    pub(crate) fn film(
        &self,
        wool: &Wool,
        share: f32,
        lay: Option<&Lay>,
    ) -> Result<Fibres, TooMany> {
        let mut fibres = Fibres::default();
        let Some(wool) = wool.sized(self.unit) else {
            return Ok(fibres);
        };
        let area = self.area();
        let total = wanted(&wool, area, share);
        TooMany::check(total)?;
        let passes = whole((total / pass()).ceil(), slot(PASSES));
        let each = (total / float(passes)).floor();
        let over = total - each * float(passes);
        let mut count = 0;
        for pass in 0..passes {
            let more = if float(pass) < over { 1.5 } else { 0.5 };
            let coat = Coat {
                density: (each + more) / area,
                seed: wool.seed.wrapping_add(index(pass).wrapping_mul(7_919)),
                ..Coat::default()
            };
            for root in coat.roots(self.vertices, self.indices, self.fur) {
                let chances = Chances::of(wool.seed, count);
                count += 1;
                if let Some(place) = self.place(&root)
                    && let Some(own) = self.grown(&wool, &place, &chances)
                    && let Some((points, colour)) = match lay {
                        Some(lay) => lay.laid(self, &wool, (&root, &place), own),
                        None => Some(own),
                    }
                {
                    fibres.points.extend(points);
                    fibres.colours.push(colour);
                }
            }
        }
        Ok(fibres)
    }

    pub(crate) fn wanted(&self, wool: &Wool, share: f32) -> f32 {
        let wool = wool.sized(self.unit);
        wool.map_or(0.0, |wool| wanted(&wool, self.area(), share))
    }

    fn grown(&self, wool: &Wool, place: &Place, own: &Chances) -> Option<(Points, [f32; 3])> {
        let (mut points, colour) = wool.strand(place, own);
        let off = |&[x, y, z, _]: &[f32; 4]| place.at.distance(Vec3::new(x, y, z));
        if wool.clear > 0.0 {
            let far = points.iter().map(|point| off(point) + point[3]);
            let reach = far.fold(0.0, f32::max);
            let share = self.share(place.at, [reach; 2], wool.clear);
            if share < 1.0 {
                points = points.map(|point| shorter(place.at, point, share, reach));
            }
        }
        let long = points.iter().map(off).fold(0.0, f32::max);
        (long > SHORTEST).then_some((points, colour))
    }
}

fn shorter(root: Vec3, [x, y, z, thick]: [f32; 4], share: f32, reach: f32) -> [f32; 4] {
    let off = (Vec3::new(x, y, z) - root) * share;
    let left = (share * reach - off.length()).max(share * thick);
    let thick = (thick * share.sqrt()).min(left);
    (root + off).extend(thick).to_array()
}

fn wanted(wool: &Wool, area: f32, share: f32) -> f32 {
    let total = area * wool.density * share.max(0.0);
    if total.is_nan() { 0.0 } else { total.floor() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_may_hold_the_most_and_no_more() {
        let most = float(slot(PASSES)) * pass();
        assert!(TooMany::check(most).is_ok());
        let error = TooMany::check(most.next_up());
        let told = error.map_err(|error| error.to_string()).err();
        let told = told.unwrap_or_default();
        assert!(told.contains(&MOST_FIBRES.to_string()), "{told}");
    }
}
