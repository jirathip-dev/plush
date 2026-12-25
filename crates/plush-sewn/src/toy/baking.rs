use super::sewing::Sewing;
use super::side::Side;
use super::{Outfit, Sewn};
use crate::pattern::Pattern;

/// A toy baked a step at a time on the caller's own thread, the same as [`Sewn::dressed`] gives.
#[derive(Clone, Debug)]
pub struct Baking {
    pattern: Pattern,
    outfit: Outfit,
    begun: Option<Box<(Sewing, [Side; 2])>>,
}

impl Baking {
    /// Bakes nothing yet: every step is left to [`Baking::step`].
    #[must_use]
    pub fn new(pattern: &Pattern, outfit: &Outfit) -> Self {
        Self {
            pattern: pattern.clone(),
            outfit: outfit.clone(),
            begun: None,
        }
    }

    /// Takes the next step. False once there was none left to take.
    pub fn step(&mut self) -> bool {
        if let Some(begun) = &mut self.begun {
            let (sewing, sides) = &mut **begun;
            return sides.iter_mut().any(|side| side.step(sewing));
        }
        self.begun = Some(Box::new(begin(&self.pattern, &self.outfit)));
        true
    }

    /// The finished toy, once it has taken any step still left.
    #[must_use]
    pub fn finish(mut self) -> Sewn {
        while self.step() {}
        let begun = self.begun.map(|begun| *begun);
        let (sewing, [near, far]) = begun.unwrap_or_else(|| begin(&self.pattern, &self.outfit));
        sewing.sewn(near.meshes(), far.meshes())
    }
}

fn begin(pattern: &Pattern, outfit: &Outfit) -> (Sewing, [Side; 2]) {
    let sewing = Sewing::new(pattern, outfit);
    let sides = sewing.sides();
    (sewing, sides)
}
