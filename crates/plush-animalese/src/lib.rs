mod synth;
mod viseme;

pub use synth::Synth;
pub use viseme::{Viseme, viseme_of};

use plushspec::{PlushMood, PlushSpec};

const VOWELS: [(f64, f64); 5] = [
    (780.0, 1320.0),
    (580.0, 1850.0),
    (410.0, 2150.0),
    (540.0, 1020.0),
    (420.0, 920.0),
];
const VOWEL_MOUTHS: [Viseme; 5] = [
    Viseme::new(1.0, 0.14, 0.25),
    Viseme::new(0.68, 0.18, 0.65),
    Viseme::new(0.52, 0.22, 0.72),
    Viseme::new(0.78, 0.90, -0.05),
    Viseme::new(0.62, 0.95, -0.10),
];
const CLOSED: Viseme = Viseme::new(0.14, 0.35, 0.15);

/// A plush's speaking voice: the pitch its notes are scaled from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Voice {
    pub pitch_hz: f32,
}

impl Voice {
    /// The voice a recipe asks for.
    #[must_use]
    pub fn of(spec: &PlushSpec) -> Self {
        Self {
            pitch_hz: narrow(spec.voice.animalese_pitch_hz),
        }
    }
}

/// What a note sounds like: a voiced vowel through two formants, or a plain chime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Voiced,
    Chime,
}

/// One syllable: its pitch glide, formants, length, loudness and the mouth it makes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub tone: Tone,
    pub start_hz: f32,
    pub end_hz: f32,
    pub formants_hz: [f32; 2],
    pub seconds: f32,
    pub gain: f32,
    pub mouth: Viseme,
}

/// The note a letter makes in a mood; `ending` is the sentence's closing mark, `jitter` the caller's random 0 to 1.
#[must_use]
pub fn note(
    letter: char,
    mood: PlushMood,
    voice: &Voice,
    ending: Option<char>,
    jitter: f32,
) -> Option<Note> {
    let lower = letter.to_lowercase().next()?;
    if !lower.is_alphabetic() {
        return None;
    }
    let index = i64::from(u32::from(lower)) - 97;
    let vowel = match lower {
        'a' => 0,
        'e' => 1,
        'i' | 'y' => 2,
        'o' => 3,
        'u' => 4,
        _ => usize::try_from(index.unsigned_abs() % 5).unwrap_or(0),
    };
    let (f1, f2) = VOWELS.get(vowel).copied().unwrap_or(VOWELS[0]);
    let scale = (f64::from(voice.pitch_hz) / 390.0).clamp(0.65, 1.5);
    let base = match mood {
        PlushMood::Happy => 445.0,
        PlushMood::Curious => 415.0,
        PlushMood::Sleepy => 325.0,
        PlushMood::Surprised => 485.0,
        PlushMood::Cozy => 390.0,
    } * scale;
    let offset = f64::from(i32::try_from((index * 7) % 13 - 6).unwrap_or(0)) * 8.5;
    let lift = match ending {
        Some('?') => 52.0,
        Some('!') => 32.0,
        _ => 0.0,
    };
    let start = base + offset;
    let end = start + lift + (-14.0 + 32.0 * f64::from(jitter));
    let sleepy = mood == PlushMood::Sleepy;
    let (k1, k2) = if sleepy { (0.88, 0.90) } else { (1.05, 1.04) };
    let mouth = if matches!(lower, 'm' | 'b' | 'p') {
        CLOSED
    } else {
        VOWEL_MOUTHS.get(vowel).copied().unwrap_or(CLOSED)
    };
    Some(Note {
        tone: Tone::Voiced,
        start_hz: narrow(start),
        end_hz: narrow(end),
        formants_hz: [
            narrow(f1 * k1 * scale.sqrt()),
            narrow(f2 * k2 * scale.sqrt()),
        ],
        seconds: if sleepy { 0.072 } else { 0.056 },
        gain: 0.24,
        mouth,
    })
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "the synth works in f64 as the engine it replaces did; its outputs are f32"
)]
pub(crate) fn narrow(x: f64) -> f32 {
    x as f32
}
