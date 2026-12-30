use loom_render::Vec3;

use crate::form::solid::Solid;
use crate::pattern::Bone;

const EACH: usize = 64;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Kept {
    bones: [u64; Bone::ALL.len()],
    all: u64,
    hollow: u64,
    loose: u64,
}

impl Kept {
    fn new(solids: &[Solid]) -> Self {
        let mut kept = Self::default();
        let mut bit = 1_u64;
        for Solid { piece, .. } in solids {
            let own = Bone::ALL.iter().zip(&mut kept.bones);
            for (_, on) in own.filter(|(bone, _)| **bone == piece.bone) {
                *on |= bit;
            }
            kept.all |= bit;
            kept.hollow |= if piece.hollow { bit } else { 0 };
            kept.loose |= if piece.loose { bit } else { 0 };
            bit = bit.wrapping_shl(1);
        }
        kept
    }

    fn on(&self, bones: &[Bone]) -> u64 {
        let own = bones.iter().filter_map(|bone| self.bones.get(bone.place()));
        own.fold(0, |all, on| all | on)
    }

    pub(super) fn that(&self, own: impl Fn(Bone) -> bool) -> u64 {
        let on = Bone::ALL.into_iter().zip(self.bones);
        on.filter(|(bone, _)| own(*bone)).map(|(_, on)| on).sum()
    }

    pub(crate) fn sewn(&self, bones: &[Bone]) -> u64 {
        self.on(bones) & !self.loose
    }

    pub(crate) fn whole(&self, bones: &[Bone]) -> u64 {
        self.solid(self.sewn(bones))
    }

    pub(crate) fn others(&self, bones: &[Bone]) -> u64 {
        self.solid(self.body() & !self.on(bones))
    }

    pub(super) fn body(&self) -> u64 {
        self.all & !self.loose
    }

    pub(super) fn solid(&self, of: u64) -> u64 {
        of & self.all & !self.hollow
    }
}

#[derive(Clone, Debug)]
pub(super) struct Solids {
    pub(super) all: Vec<Solid>,
    kept: Vec<Kept>,
}

impl Solids {
    pub(super) fn new(all: Vec<Solid>) -> Self {
        let kept = all.chunks(EACH).map(Kept::new).collect();
        Self { all, kept }
    }

    pub(super) fn met(
        &self,
        mut d: f32,
        p: Vec3,
        soft: impl Fn(f32) -> f32,
        pick: impl Fn(&Kept) -> u64,
    ) -> f32 {
        for (kept, solids) in self.kept.iter().zip(self.all.chunks(EACH)) {
            let mut left = pick(kept);
            while left != 0 {
                let next = usize::try_from(left.trailing_zeros()).unwrap_or(EACH);
                left &= left - 1;
                if let Some(solid) = solids.get(next) {
                    d = solid.joined_to(d, p, soft(solid.piece.blend));
                }
            }
        }
        d
    }
}
