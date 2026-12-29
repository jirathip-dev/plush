use plush_animalese::{Note, Synth, Tone, Viseme, Voice, note, viseme_of};
use plushspec::{Plush, PlushMood};
use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const TOLERANCE: f32 = 1e-5;

fn fixture(name: &str) -> Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures");
    Ok(fs::read_to_string(root.join(name))?)
}

fn float(v: &Value, key: &str) -> Result<f32> {
    let x = v.get(key).and_then(Value::as_f64).ok_or(key.to_string())?;
    Ok(format!("{x}").parse()?)
}

fn floats(v: &Value) -> Result<Vec<f32>> {
    let list = v.as_array().ok_or("not a list")?;
    list.iter()
        .map(|x| Ok(format!("{}", x.as_f64().ok_or("not a number")?).parse()?))
        .collect()
}

fn viseme(v: &Value) -> Result<Viseme> {
    Ok(Viseme {
        open: float(v, "open")?,
        round: float(v, "round")?,
        smile: float(v, "smile")?,
    })
}

fn near(got: f32, want: f32, tolerance: f32, what: &str) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got} != {want}"
    );
}

fn same_mouth(got: Viseme, want: Viseme, what: &str) {
    near(got.open, want.open, TOLERANCE, what);
    near(got.round, want.round, TOLERANCE, what);
    near(got.smile, want.smile, TOLERANCE, what);
}

fn same_note(got: &Note, want: &Value, what: &str) -> Result {
    let tone = match want.get("tone").and_then(Value::as_str) {
        Some("chime") => Tone::Chime,
        _ => Tone::Voiced,
    };
    assert_eq!(got.tone, tone, "{what}");
    near(got.start_hz, float(want, "start_hz")?, TOLERANCE, what);
    near(got.end_hz, float(want, "end_hz")?, TOLERANCE, what);
    let formants = floats(want.get("formants_hz").ok_or("formants_hz")?)?;
    for (g, w) in got.formants_hz.iter().zip(&formants) {
        near(*g, *w, TOLERANCE, what);
    }
    near(got.seconds, float(want, "seconds")?, TOLERANCE, what);
    near(got.gain, float(want, "gain")?, TOLERANCE, what);
    same_mouth(got.mouth, viseme(want.get("mouth").ok_or("mouth")?)?, what);
    Ok(())
}

fn mood(name: &str) -> Result<PlushMood> {
    Ok(serde_json::from_value(Value::from(name))?)
}

#[test]
fn notes_samples_and_mouths_match_the_swift_engine() -> Result {
    let fixture: Value = serde_json::from_str(&fixture("animalese-conformance-v1.json")?)?;
    let rate = float(&fixture, "sample_rate")?;
    let block = fixture
        .get("block")
        .and_then(Value::as_u64)
        .ok_or("block")?;
    let cases = fixture
        .get("cases")
        .and_then(Value::as_array)
        .ok_or("cases")?;
    let mut notes = 0;
    for case in cases {
        let text = case.get("text").and_then(Value::as_str).ok_or("text")?;
        let mood = mood(case.get("mood").and_then(Value::as_str).ok_or("mood")?)?;
        let voice = Voice {
            pitch_hz: float(case, "pitch_hz")?,
        };
        let ending = case.get("ending").and_then(Value::as_str);
        let ending = ending.and_then(|e| e.chars().next());
        let mut synth = Synth::new(rate);
        let steps = case.get("steps").and_then(Value::as_array).ok_or("steps")?;
        for (i, step) in steps.iter().enumerate() {
            let what = format!("{text} step {i}");
            if let Some(letter) = step.get("letter").and_then(Value::as_str) {
                let letter = letter.chars().next().ok_or("an empty letter")?;
                let made = note(letter, mood, &voice, ending, float(step, "jitter")?);
                match (made, step.get("note").filter(|n| !n.is_null())) {
                    (Some(made), Some(want)) => {
                        same_note(&made, want, &what)?;
                        synth.play(&made);
                        notes += 1;
                    }
                    (None, None) => {}
                    (made, want) => {
                        return Err(
                            format!("{what}: {made:?} where the engine made {want:?}").into()
                        );
                    }
                }
            }
            let want = floats(step.get("samples").ok_or("samples")?)?;
            assert_eq!(u64::try_from(want.len())?, block, "{what}");
            let mut got = vec![0.0; want.len()];
            synth.render(&mut got);
            for (g, w) in got.iter().zip(&want) {
                near(*g, *w, TOLERANCE, &what);
            }
            same_mouth(
                synth.viseme(),
                viseme(step.get("viseme").ok_or("viseme")?)?,
                &what,
            );
            let heard = viseme(step.get("viseme_of").ok_or("viseme_of")?)?;
            same_mouth(viseme_of(&got, rate), heard, &what);
        }
    }
    assert!(notes > 0);
    Ok(())
}

#[test]
fn a_plush_speaks_at_its_recipes_pitch() -> Result {
    let plush = Plush::read(&fixture("neutral-plush.plush.json")?)?;
    let voice = Voice::of(plush.spec());
    near(
        voice.pitch_hz,
        format!("{}", plush.spec().voice.animalese_pitch_hz).parse()?,
        TOLERANCE,
        "pitch",
    );
    let low = note('a', PlushMood::Cozy, &voice, None, 0.5).ok_or("no note")?;
    let high = note(
        'a',
        PlushMood::Cozy,
        &Voice {
            pitch_hz: 1.2 * voice.pitch_hz,
        },
        None,
        0.5,
    )
    .ok_or("no note")?;
    assert!(high.start_hz > low.start_hz);
    Ok(())
}

const RATE: f32 = 24_000.0;

fn held(tone: Tone, seconds: f32, open: f32) -> Note {
    Note {
        tone,
        start_hz: 400.0,
        end_hz: 400.0,
        formants_hz: [800.0, 1600.0],
        seconds,
        gain: 0.01,
        mouth: Viseme {
            open,
            round: 0.5,
            smile: 0.25,
        },
    }
}

fn heard(note: &Note, samples: usize) -> (Synth, Vec<f32>) {
    let mut synth = Synth::new(RATE);
    synth.play(note);
    let mut out = vec![0.0; samples];
    synth.render(&mut out);
    (synth, out)
}

#[test]
fn a_chime_rings_at_its_pitch_with_two_quieter_overtones() {
    let note = held(Tone::Chime, 1.0, 1.0);
    let (_, out) = heard(&note, 240 + 2400);
    let ring = |overtone: f64| {
        let turn = std::f64::consts::TAU * f64::from(note.start_hz) * overtone / f64::from(RATE);
        let on = (1..).zip(&out).skip(240);
        let sum: f64 = on
            .map(|(n, s)| f64::from(*s) * (turn * f64::from(n)).sin())
            .sum();
        sum / 1200.0 / (f64::from(note.gain) * 1.25)
    };
    for (overtone, loud) in [(1.0, 0.72), (2.0, 0.22), (3.0, 0.06), (4.0, 0.0)] {
        let got = ring(overtone);
        assert!((got - loud).abs() < 1e-3, "{overtone}: {got} != {loud}");
    }
}

#[test]
fn a_mouth_shows_from_two_hundredths_open() -> Result {
    let close = (0.02_f32 / 1.45).to_bits();
    let mut near = (close - 4..close + 4).map(f32::from_bits);
    let least = near
        .find(|open| (open * 1.45).to_bits() == 0.02_f32.to_bits())
        .ok_or("no mouth opens by exactly 0.02")?;
    let shown = heard(&held(Tone::Voiced, 1.0, least), 240).0.viseme();
    let wanted = Viseme {
        open: 0.02,
        round: 0.5,
        smile: 0.25,
    };
    assert_eq!(shown, wanted);
    let shut = heard(&held(Tone::Voiced, 1.0, 0.99 * least), 240)
        .0
        .viseme();
    assert_eq!(shut, Viseme::default());
    Ok(())
}

#[test]
fn a_note_without_length_is_silent() {
    for seconds in [0.0, -0.0, -1.0, f32::NEG_INFINITY, f32::NAN] {
        let (synth, out) = heard(&held(Tone::Voiced, seconds, 1.0), 480);
        assert!(out.iter().all(|s| s.abs() <= 0.0), "{seconds}: {out:?}");
        assert_eq!(synth.viseme(), Viseme::default(), "{seconds}");
    }
}

#[test]
fn a_synth_on_a_bad_clock_is_silent_idle_and_playing() {
    let lengths = [1.0, f32::INFINITY, 0.0, -0.0, -1.0, f32::NAN];
    let notes = lengths.map(|seconds| Some(held(Tone::Voiced, seconds, 1.0)));
    for rate in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -0.0, -RATE] {
        for note in [None].iter().chain(&notes) {
            let mut synth = Synth::new(rate);
            if let Some(note) = note {
                synth.play(note);
            }
            for block in 0..3 {
                let mut out = [1.0; 480];
                synth.render(&mut out);
                let what = format!("rate {rate}, block {block}, {note:?}");
                assert!(out.iter().all(|s| s.abs() <= 0.0), "{what}");
                assert_eq!(synth.viseme(), Viseme::default(), "{what}");
            }
        }
    }
}

#[test]
fn an_idle_synth_stays_silent_however_long_its_clock_runs_backwards() {
    for rate in [-0.5, -4.001, -10.0, -1000.0, -RATE] {
        let mut synth = Synth::new(rate);
        for block in 0..5000 {
            let mut out = [1.0; 480];
            synth.render(&mut out);
            let what = format!("rate {rate}, block {block}");
            assert!(out.iter().all(|s| s.abs() <= 0.0), "{what}");
            assert_eq!(synth.viseme(), Viseme::default(), "{what}");
        }
    }
}
