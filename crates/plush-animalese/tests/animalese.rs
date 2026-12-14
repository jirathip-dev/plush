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
