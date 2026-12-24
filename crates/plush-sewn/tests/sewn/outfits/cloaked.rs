use plush_sewn::{Fabric, Garment, Outfit, dye};

/// A hood and a cape over plain clothes.
pub fn outfit() -> Outfit {
    let moss = Fabric::FELT.dyed(dye(0x004a_6741));
    let pale = Fabric::CLOTH.dyed(dye(0x00cf_bb91));
    let hide = Fabric::LEATHER.dyed(dye(0x0074_4d31));
    Outfit::default()
        .with(Garment::trousers(Fabric::CORDUROY.dyed(dye(0x0059_4a3c))))
        .with(Garment::tunic(pale).trimmed(hide))
        .with(Garment::boots(hide))
        .with(Garment::belt(hide))
        .with(Garment::cape(moss).torn(0.7))
        .with(Garment::hood(moss).trimmed(Fabric::FELT.dyed(dye(0x006f_8c57))))
}
