use proptest::prelude::*;
use proptest::sample::select;

use crate::tests::cycles::{config, finite};
use crate::{Note, Synth, Tone, Viseme};

prop_compose! {
    fn note()(
        tone in select(vec![Tone::Voiced, Tone::Chime]),
        [start_hz, end_hz, low, high] in prop::array::uniform4(100.0_f32..3000.0),
        seconds in 0.01_f32..0.1,
        gain in 0.05_f32..2.0,
    ) -> Note {
        let mouth = Viseme::new(1.0, 0.5, 0.25);
        Note { tone, start_hz, end_hz, formants_hz: [low, high], seconds, gain, mouth }
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_note_sounds_the_same_in_any_blocks_and_ends_when_it_should(
        note in note(),
        rate in 8000.0_f32..48000.0,
        block in 1_usize..600,
    ) {
        let mut whole = Synth::new(rate);
        whole.play(&note);
        let mut parts = whole.clone();
        let [mut out, mut cut] = [(); 2].map(|()| vec![0.0; 5000]);
        whole.render(&mut out);
        cut.chunks_mut(block).for_each(|block| parts.render(block));
        prop_assert_eq!(&out, &cut);
        prop_assert!(out.iter().all(|sample| sample.abs() < 1.0) && whole.viseme().open > 0.7);
        let ends = |at: f32| (0_u16..).zip(&out).filter(move |(n, _)| f32::from(*n) > at * rate);
        prop_assert!(ends(note.seconds).all(|(_, sample)| sample.abs() <= 0.0));
        prop_assert!(ends(note.seconds * 0.5).any(|(_, sample)| sample.abs() > 0.0));
        parts.render(&mut cut);
        prop_assert_eq!(parts.viseme(), Viseme::default());
    }

    #[test]
    fn a_synth_without_a_clock_or_a_note_without_length_is_silent(
        note in prop::option::of(note()),
        bad in prop_oneof![finite().prop_map(|x| -x.abs()), select(vec![f32::NAN, f32::NEG_INFINITY])],
        clock in any::<bool>(),
        endless in any::<bool>(),
    ) {
        let bad = if clock && endless { f32::INFINITY } else { bad };
        let mut synth = Synth::new(if clock { bad } else { 24_000.0 });
        if let Some(note) = note {
            synth.play(&Note { seconds: if clock && !endless { note.seconds } else { bad }, ..note });
        }
        for _ in 0..3 {
            let mut out = [1.0; 480];
            synth.render(&mut out);
            prop_assert!(out.iter().all(|sample| sample.abs() <= 0.0));
            prop_assert_eq!(synth.viseme(), Viseme::default());
        }
    }
}
