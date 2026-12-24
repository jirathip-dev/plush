use crate::cloth::Garment;
use crate::hard::Prop;

/// All a toy wears, from the skin out: a later garment lies over an earlier one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outfit {
    pub garments: Vec<Garment>,
    pub props: Vec<Prop>,
}

impl Outfit {
    #[must_use]
    pub fn with(mut self, garment: Garment) -> Self {
        self.garments.push(garment);
        self
    }

    #[must_use]
    pub fn bearing(mut self, prop: Prop) -> Self {
        self.props.push(prop);
        self
    }
}
