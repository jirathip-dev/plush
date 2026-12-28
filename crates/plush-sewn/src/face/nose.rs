use crate::face::features::{dome, head};
use crate::face::mask::Mask;
use crate::form::weigh::skin;
use crate::needle::goods::Goods;
use crate::needle::kit::{Kit, Spot};

impl Mask {
    pub(crate) fn sew_nose(&self, goods: &mut Goods, near: bool) {
        let Some((nose, mark)) = self.nose.zip(self.marks.nose) else {
            return;
        };
        let mut kit = Kit {
            goods,
            stuff: mark.stuff,
            nap: 0.0,
        };
        let half = mark.size * 0.5;
        let mut spot = Spot::on(
            nose.at - nose.out * (half.z * 0.15),
            nose.out,
            skin([head()]),
        );
        spot.wide = [half.x / half.z, half.y / half.z];
        let (rings, sides) = if near { (7, 16) } else { (3, 8) };
        kit.lathe(&spot, &dome(half.z, half.z, rings), sides);
    }
}
