use plush_sewn::{Fabric, Garment, Outfit, Prop, dye};

/// Metal over a padded shirt, with a kite shield.
pub fn outfit() -> Outfit {
    let metal = Fabric::METAL.dyed(dye(0x00b4_b9c2));
    let brass = Fabric::METAL.dyed(dye(0x00c9_9a4a));
    let hide = Fabric::LEATHER.dyed(dye(0x0062_4430));
    let blue = Fabric::CLOTH.dyed(dye(0x0035_5f8a));
    Outfit::default()
        .with(Garment::trousers(hide))
        .with(Garment::tunic(blue).trimmed(Fabric::CLOTH.dyed(dye(0x00e8_dcc0))))
        .with(Garment::boots(metal).trimmed(brass))
        .with(Garment::gloves(metal).trimmed(brass))
        .with(Garment::breastplate(metal).trimmed(brass))
        .with(Garment::belt(hide))
        .with(Garment::helm(metal).trimmed(brass))
        .bearing(Prop::pauldrons(metal, brass))
        .bearing(Prop::kite_shield(blue, metal))
}
