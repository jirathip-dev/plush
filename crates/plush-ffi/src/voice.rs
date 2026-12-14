use plushspec::PlushMood;
use std::sync::{Mutex, PoisonError};

/// A plush's mood.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum Mood {
    Cozy,
    Happy,
    Curious,
    Sleepy,
    Surprised,
}

/// A speaking voice: the pitch its notes are scaled from.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Voice {
    pub pitch_hz: f32,
}

/// A mouth shape: how open, how round, how wide a smile.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Viseme {
    pub open: f32,
    pub round: f32,
    pub smile: f32,
}

/// What a note sounds like: a voiced vowel through two formants, or a plain chime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Tone {
    Voiced,
    Chime,
}

/// One syllable: its pitch glide, two formants, length, loudness and the mouth it makes.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Note {
    pub tone: Tone,
    pub start_hz: f32,
    pub end_hz: f32,
    pub formant_low_hz: f32,
    pub formant_high_hz: f32,
    pub seconds: f32,
    pub gain: f32,
    pub mouth: Viseme,
}

/// A one-voice synth the host renders into its own audio buffers.
#[derive(Debug, uniffi::Object)]
pub struct Synth(Mutex<plush_animalese::Synth>);

impl From<Mood> for PlushMood {
    fn from(m: Mood) -> Self {
        match m {
            Mood::Cozy => Self::Cozy,
            Mood::Happy => Self::Happy,
            Mood::Curious => Self::Curious,
            Mood::Sleepy => Self::Sleepy,
            Mood::Surprised => Self::Surprised,
        }
    }
}

impl From<plush_animalese::Viseme> for Viseme {
    fn from(v: plush_animalese::Viseme) -> Self {
        Self {
            open: v.open,
            round: v.round,
            smile: v.smile,
        }
    }
}

impl From<plush_animalese::Note> for Note {
    fn from(n: plush_animalese::Note) -> Self {
        let [formant_low_hz, formant_high_hz] = n.formants_hz;
        Self {
            tone: match n.tone {
                plush_animalese::Tone::Voiced => Tone::Voiced,
                plush_animalese::Tone::Chime => Tone::Chime,
            },
            start_hz: n.start_hz,
            end_hz: n.end_hz,
            formant_low_hz,
            formant_high_hz,
            seconds: n.seconds,
            gain: n.gain,
            mouth: n.mouth.into(),
        }
    }
}

impl From<Note> for plush_animalese::Note {
    fn from(n: Note) -> Self {
        Self {
            tone: match n.tone {
                Tone::Voiced => plush_animalese::Tone::Voiced,
                Tone::Chime => plush_animalese::Tone::Chime,
            },
            start_hz: n.start_hz,
            end_hz: n.end_hz,
            formants_hz: [n.formant_low_hz, n.formant_high_hz],
            seconds: n.seconds,
            gain: n.gain,
            mouth: plush_animalese::Viseme {
                open: n.mouth.open,
                round: n.mouth.round,
                smile: n.mouth.smile,
            },
        }
    }
}

/// The note a letter makes in a mood; `ending` is the sentence's closing mark, `jitter` the caller's random 0 to 1.
#[uniffi::export]
#[must_use]
pub fn animalese_note(
    letter: &str,
    mood: Mood,
    voice: Voice,
    ending: Option<String>,
    jitter: f32,
) -> Option<Note> {
    let letter = letter.chars().next()?;
    let ending = ending.and_then(|e| e.chars().next());
    let voice = plush_animalese::Voice {
        pitch_hz: voice.pitch_hz,
    };
    plush_animalese::note(letter, mood.into(), &voice, ending, jitter).map(Note::from)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "uniffi hands lists and foreign objects over by value"
)]
/// The mouth a block of any speech makes.
#[uniffi::export]
#[must_use]
pub fn viseme_of(samples: Vec<f32>, sample_rate: f32) -> Viseme {
    plush_animalese::viseme_of(&samples, sample_rate).into()
}

impl Synth {
    fn synth(&self) -> std::sync::MutexGuard<'_, plush_animalese::Synth> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl Synth {
    /// A silent synth at a sample rate.
    #[uniffi::constructor]
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        Self(Mutex::new(plush_animalese::Synth::new(sample_rate)))
    }

    /// Starts a note, cutting off the one playing.
    pub fn play(&self, note: Note) {
        self.synth().play(&note.into());
    }

    /// The next `frames` samples.
    #[must_use]
    pub fn render(&self, frames: u32) -> Vec<f32> {
        let mut out = vec![0.0; usize::try_from(frames).unwrap_or(0)];
        self.synth().render(&mut out);
        out
    }

    /// The mouth the note being played makes now.
    #[must_use]
    pub fn viseme(&self) -> Viseme {
        self.synth().viseme().into()
    }
}
