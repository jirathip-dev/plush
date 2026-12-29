use super::schemas::{json, validate};
use plushspec::{PlushSpecError, SoftMotion};
use serde_json::{Value, json};
use std::error::Error;

type Checked = Result<(), Box<dyn Error>>;

fn refused(doc: &Value, at: &str) -> Checked {
    let schema = json("schemas/motion.schema.json")?;
    assert!(validate(&schema, doc).is_err(), "the schema takes {at}");
    let got = SoftMotion::from_json_str(&doc.to_string());
    let Err(PlushSpecError::Json(why)) = got else {
        return Err(format!("{at}: {got:?}").into());
    };
    if at.starts_with('/') {
        assert!(why.to_string().contains("an object"), "{at}: {why}");
    }
    Ok(())
}

#[test]
fn an_array_is_never_read_for_an_object() -> Checked {
    let still = json!([0.0, 0.0, 0.0, 1.0]);
    for (at, value) in [
        ("/frames/0", json!([])),
        ("/frames/0", json!([[]])),
        ("/frames/0", json!([[], {}, []])),
        ("/frames/1/late", json!([])),
        ("/frames/1/late", json!([still])),
        ("/frames/1/late", json!([still, still, still])),
        ("/frames/1/moved/0", json!([])),
        ("/frames/1/moved/0", json!([[0, 4, 2], [0.0, 0.0, 0.0]])),
        ("/frames/1/marks/0", json!([])),
        ("/frames/1/marks/0", json!([[0.0, 0.0, 0.0], 0.1])),
        ("/frames/1/marks/0", json!([[0.0, 0.0, 0.0], 0.1, 0.5, 0.5])),
    ] {
        let mut doc = json("fixtures/neutral-press.motion.json")?;
        *doc.pointer_mut(at).ok_or(at)? = value;
        refused(&doc, at)?;
    }
    refused(&json!([1, "own", 0.1, 0.1, []]), "a whole file")
}

#[test]
fn nothing_but_an_object_stands_for_one_and_nothing_but_a_list_for_a_list() -> Checked {
    for at in [
        "/frames/0",
        "/frames/1/late",
        "/frames/1/moved/0",
        "/frames/1/marks/0",
    ] {
        for value in [json!(null), json!(1), json!("own"), json!(true)] {
            let mut doc = json("fixtures/neutral-press.motion.json")?;
            *doc.pointer_mut(at).ok_or(at)? = value;
            refused(&doc, at)?;
        }
    }
    for at in ["/frames", "/frames/1/moved", "/frames/1/marks"] {
        for value in [json!({}), json!(null)] {
            let mut doc = json("fixtures/neutral-press.motion.json")?;
            *doc.pointer_mut(at).ok_or(at)? = value;
            refused(&doc, "a list")?;
        }
    }
    Ok(())
}
