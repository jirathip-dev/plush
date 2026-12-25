mod cloth;
mod corduroy;
mod felt;
mod gloss;
mod knit;
mod leather;
mod metal;
mod palette;
mod shaggy;
mod tin;
mod velvet;
mod vinyl;
mod weave;

pub use palette::Fabrics;
pub(crate) use weave::TILE;
pub use weave::{Fabric, Pile, Shine, Stuff, Weave, dye};
