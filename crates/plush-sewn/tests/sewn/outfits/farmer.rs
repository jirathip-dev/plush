use plush_sewn::{Fabric, Garment, Outfit, dye};

/// A shirt, trousers and boots for work outdoors.
pub fn outfit() -> Outfit {
    let hide = Fabric::LEATHER.dyed(dye(0x0064_4228));
    Outfit::default()
        .with(Garment::trousers(Fabric::CLOTH.dyed(dye(0x0043_5f80))))
        .with(Garment::tunic(Fabric::KNIT.dyed(dye(0x00c9_5b3e))).sleeved(0.55))
        .with(Garment::boots(hide))
        .with(Garment::belt(hide))
}
