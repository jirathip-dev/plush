mod again;
mod baking;
mod bend;
mod contact;
mod draw;
mod ease;
mod finish;
mod half;
mod leave;
mod limb;
mod mount;
mod outfit;
mod pile;
mod place;
mod poser;
mod probe;
mod run;
mod search;
mod settle;
mod sewing;
mod side;
mod stand;
mod surface;
mod tip;
mod walk;
mod way;

pub use baking::Baking;
pub use contact::{Contact, Meeting, When};
pub use draw::Toy;
pub use finish::{Finished, Met};
pub use leave::{airborne, swimming};
pub use outfit::Outfit;
pub use place::Place;
pub use probe::Probe;
pub use surface::Surface;
pub use walk::{Stride, seated};

use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use crate::cloth::{Drape, Garment};
use crate::doll::Doll;
use crate::fleece::{Fibres, TooMany};
use crate::form::joints::{BODY, Frames, joint};
use crate::hard::Prop;
use crate::needle::goods::SewnMesh;
use crate::pattern::{Bone, Pattern};
use plush_loom::{Control, Face, Look};
use sewing::Sewing;
use side::Level;

/// A finished toy: skinned meshes for close by and for far away, and all it takes to pose them.
#[derive(Clone, Debug)]
pub struct Sewn {
    near: Level,
    far: Level,
    drapes: Vec<Drape>,
    props: Vec<Prop>,
    unhung: Vec<Garment>,
    jaw: bool,
    soles: [Vec3; 2],
    pub(crate) doll: Doll,
}

impl Sewn {
    /// Bakes and sews `pattern` bare. The same input gives the same bytes.
    #[must_use]
    pub fn new(pattern: &Pattern) -> Self {
        Self::dressed(pattern, &Outfit::default())
    }

    /// Bakes and sews `pattern` wearing `outfit`, each garment cut from the body's own surface.
    #[must_use]
    pub fn dressed(pattern: &Pattern, outfit: &Outfit) -> Self {
        Sewing::new(pattern, outfit).at_once()
    }

    /// The innermost garments whose hanging cloth was left off, if the outfit hangs more than nine at once.
    #[must_use]
    pub fn unhung(&self) -> &[Garment] {
        &self.unhung
    }

    /// The meshes to draw close by, or far away, one a fabric. Both bend by the same palette.
    #[must_use]
    pub fn meshes(&self, near: bool) -> &[SewnMesh] {
        &self.level(near).meshes
    }

    fn level(&self, near: bool) -> &Level {
        if near { &self.near } else { &self.far }
    }

    /// Every fibre of the toy's wools in the rest pose, for a film: one set a wool, at a `share` of its recipe's density. [`Sewn::meshes`] holds the live coats of the same tufts. If the whole toy would take over [`crate::fleece::MOST_FIBRES`] none is grown.
    pub fn fibres(&self, share: f32) -> Result<Vec<Fibres>, TooMany> {
        let Level { meshes, hard } = &self.near;
        let wools = meshes.iter().filter_map(|mesh| {
            let wool = mesh.fabric.weave().wool?;
            Some((mesh.pelt(hard, self.doll.field.unit), wool))
        });
        let wools: Vec<_> = wools.collect();
        let wanted = wools.iter().map(|(pelt, wool)| pelt.wanted(wool, share));
        TooMany::check(wanted.sum())?;
        let grown = wools.iter().map(|(pelt, wool)| pelt.fibres(wool, share));
        grown.collect()
    }

    /// How tall the bare toy stands, to the top of its ears, its hair or whatever stands higher.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.doll.top()
    }

    /// How high its eyes stand.
    #[must_use]
    pub fn eye_height(&self) -> f32 {
        self.doll.mask.eye.at.y
    }

    /// Whether this toy's own stitches can show `control` close by. One they cannot show does nothing.
    #[must_use]
    pub fn shows(&self, control: Control) -> bool {
        let face = &self.doll.pattern.face;
        let has = match control {
            Control::Gaze | Control::Blink | Control::Wide | Control::Squint => face.eye.size > 0.0,
            Control::Raise | Control::Knit => face.brow.is_some(),
            Control::Open => self.jaw || face.mouth.is_some_and(|mouth| mouth.open > 0.0),
            Control::Smile => face.mouth.is_some(),
        };
        has && face.reach.to(control) > 0.0
    }

    /// The controls that `face` moves and this toy cannot show.
    #[must_use]
    pub fn unshown(&self, face: &Face) -> Vec<Control> {
        face.moved()
            .filter(|control| !self.shows(*control))
            .collect()
    }

    /// The joints' motions from the rest pose to `pose`, for every mesh of this toy.
    #[must_use]
    pub fn palette(&self, pose: &PlushRigPose, look: &Look) -> Vec<Mat4> {
        self.posed(pose, look, 3)
    }

    /// As [`Sewn::palette`] for a toy far away: standing, its clothes settle once and not three times, at about two thirds of the cost.
    #[must_use]
    pub fn far_palette(&self, pose: &PlushRigPose, look: &Look) -> Vec<Mat4> {
        self.posed(pose, look, 1)
    }

    fn posed(&self, pose: &PlushRigPose, look: &Look, rounds: u8) -> Vec<Mat4> {
        let mut frames = Frames::of(&self.doll.pattern, pose, look);
        let mut palette = frames.palette(&self.doll.rest);
        let drapes = self.drapes.iter();
        let hung = drapes.map(|own| (own, own.hang(&self.doll, &frames, &palette, rounds)));
        let hung: Vec<(&Drape, Vec<Mat4>)> = hung.collect();
        if self.doll.lift_wings(&mut frames, &hung) {
            palette = frames.palette(&self.doll.rest);
        }
        let head = palette.get(joint(Bone::Head, false)).copied();
        palette.truncate(BODY);
        let face = self.doll.pattern.face.reach.answer(look);
        palette.extend(
            self.doll
                .mask
                .palette(head.unwrap_or(Mat4::IDENTITY), &face),
        );
        palette.extend(hung.into_iter().flat_map(|(_, joints)| joints));
        palette
    }
}
