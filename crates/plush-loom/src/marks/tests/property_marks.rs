use proptest::prelude::*;

use crate::gesture::tests::any::config;
use crate::{Cue, Mark, marks_crossed};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_clock_passes_each_mark_once_however_its_way_is_cut(
        ats in prop::collection::vec(0.0_f32..1.0, 0..6),
        mut cuts in prop::collection::vec(0.0_f32..1.0, 2..8),
        landed in any::<bool>(),
    ) {
        if landed {
            cuts.extend(&ats);
        }
        cuts.sort_by(f32::total_cmp);
        let marks: Vec<Mark> = ats.iter().map(|at| Mark::new(Cue::Impact, *at)).collect();
        let passed = |from: f32, to: f32| marks_crossed(&marks, from, to).count();
        let ways = cuts.windows(2).filter_map(|way| Some((*way.first()?, *way.last()?)));
        let each: usize = ways.map(|(from, to)| passed(from, to)).sum();
        let (from, to) = (cuts.first().copied().unwrap_or(0.0), cuts.last().copied().unwrap_or(0.0));
        prop_assert_eq!(each, passed(from, to));
        prop_assert_eq!(each, ats.iter().filter(|at| from < **at && **at <= to).count());
        prop_assert!(from >= to || each + passed(to, from) == marks.len());
        prop_assert_eq!(passed(f32::NAN, to) + passed(from, f32::INFINITY), 0);
    }
}
