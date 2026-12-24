use plush_sewn::{Fabric, Garment, Outfit, Prop, dye};

/// A warm coat and tall boots, with a round shield.
pub fn outfit() -> Outfit {
    let wine = Fabric::CORDUROY.dyed(dye(0x008a_3038));
    let wool = Fabric::SHAGGY.dyed(dye(0x00ec_dfc6));
    let hide = Fabric::LEATHER.dyed(dye(0x0050_3524));
    Outfit::default()
        .with(Garment::trousers(Fabric::CLOTH.dyed(dye(0x0043_4a5a))))
        .with(Garment::tunic(Fabric::KNIT.dyed(dye(0x00e2_c27a))).sleeved(0.5))
        .with(Garment::boots(hide))
        .with(Garment::coat(wine).trimmed(wool))
        .bearing(Prop::round_shield(
            Fabric::LEATHER.dyed(dye(0x0096_6238)),
            Fabric::METAL.dyed(dye(0x00b0_a48c)),
        ))
}
