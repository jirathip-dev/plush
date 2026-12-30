use proptest::prelude::*;
use proptest::sample::select;

use super::cycles::{config, finite};
use crate::{PlushMood, Voice, note};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn only_a_letter_makes_a_note_and_it_glides_where_the_sentence_ends(
        letter in prop_oneof![any::<char>(), prop::char::range('A', 'z')],
        mood in select(vec![
            PlushMood::Happy, PlushMood::Curious, PlushMood::Sleepy, PlushMood::Surprised, PlushMood::Cozy,
        ]),
        pitch_hz in prop_oneof![100.0_f32..900.0, finite()],
        (ending, lift) in select(vec![(None, 0.0), (Some('.'), 0.0), (Some('!'), 32.0), (Some('?'), 52.0)]),
        jitter in 0.0_f32..=1.0,
    ) {
        let at = |letter, pitch_hz| note(letter, mood, &Voice { pitch_hz }, ending, jitter);
        let made = |letter| at(letter, pitch_hz);
        let lower = letter.to_lowercase().next().unwrap_or(letter);
        prop_assert_eq!(made(letter).is_some(), lower.is_alphabetic());
        prop_assert_eq!(made(letter), made(lower));
        if let Some(made) = made(letter) {
            let glide = made.end_hz - made.start_hz - lift;
            prop_assert!((-14.001..=18.001).contains(&glide), "{glide}");
            prop_assert!((160.0..780.0).contains(&made.start_hz), "{}", made.start_hz);
            let higher = at(letter, pitch_hz * 1.2).map_or(0.0, |higher| higher.start_hz);
            prop_assert!(!(260.0..480.0).contains(&pitch_hz) || higher > made.start_hz + 30.0);
            let [low, high] = made.formants_hz;
            prop_assert!(low > 250.0 && low < high && high < 2800.0, "{low} {high}");
        }
    }
}
