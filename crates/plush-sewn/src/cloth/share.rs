use super::cut::Garment;

const LEAST: usize = 4;

pub(crate) fn columns(worn: &[Garment], room: usize) -> Vec<usize> {
    let usual = |garment: &Garment| garment.cut.hung.map_or(0, |hung| hung.columns);
    let mut all: Vec<usize> = worn.iter().map(usual).collect();
    while all.iter().sum::<usize>() > room {
        let most = all.iter().copied().max().unwrap_or(0);
        let next = if most > LEAST {
            all.iter_mut()
                .find(|own| **own == most)
                .map(|own| *own -= 1)
        } else {
            all.iter_mut().find(|own| **own > 0).map(|own| *own = 0)
        };
        if next.is_none() {
            break;
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn hanging_cloth_shares_its_room_and_the_innermost_gives_way_first() {
        let felt = Fabric::FELT.dyed([0.5; 3]);
        let (tunic, coat, cape) = (Garment::tunic, Garment::coat, Garment::cape);
        let worn = [tunic(felt), Garment::belt(felt), coat(felt), cape(felt)];
        assert_eq!(columns(&worn, 37), [12, 0, 13, 7]);
        assert_eq!(columns(&worn, 27), [10, 0, 10, 7]);
        assert_eq!(columns(&worn, 9), [0, 0, 4, 4]);
    }
}
