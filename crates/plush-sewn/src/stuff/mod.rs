mod fabrics;
mod palette;
mod weave;
mod wool;

pub use palette::Fabrics;
pub(crate) use weave::TILE;
pub use weave::{Fabric, Pile, Shine, Stuff, Weave, dye};
pub use wool::Wool;
