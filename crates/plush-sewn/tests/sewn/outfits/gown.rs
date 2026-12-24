use plush_sewn::{Fabric, Garment, Outfit, Prop, dye};

/// A long gown and a tall hat.
pub fn outfit() -> Outfit {
    let (night, gold) = (dye(0x003a_3f7d), dye(0x00d9_a441));
    let cloth = Fabric::FELT.dyed(night);
    let trim = Fabric::FELT.dyed(gold);
    Outfit::default()
        .with(Garment::robe(cloth).trimmed(trim))
        .with(Garment::belt(trim))
        .bearing(Prop::tall_hat(cloth, trim))
}
