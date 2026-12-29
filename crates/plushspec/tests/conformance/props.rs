use super::body::Expected;
use super::{Checked, assert_close, edited, fixture, raw, tree};
use plushspec::convert::{self, Converted};
use plushspec::{BodyError, PlushSpecError, Prop, SCENE_SCHEMA_VERSION, SceneSpec};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct BodyFixture {
    tolerance: f32,
    props: Vec<PropCase>,
}

#[derive(Deserialize)]
struct PropCase {
    name: String,
    prop: String,
    time_of_day: f32,
    point: [f32; 3],
    expected: Expected,
}

fn changed(path: &str, edit: impl FnOnce(&mut Value) -> Option<()>) -> Checked<String> {
    let mut tree = tree(path)?;
    edit(&mut tree).ok_or("edit")?;
    Ok(tree.to_string())
}

fn refusal(json: &str) -> String {
    match Prop::read(json) {
        Ok(_) => "read".into(),
        Err(e) => e.to_string(),
    }
}

#[test]
fn the_block_samples_match_the_body_fixture() -> Checked {
    let fixture: BodyFixture = fixture("body-conformance-v2.json")?;
    let tol = fixture.tolerance;
    assert_ne!(fixture.props.len(), 0);
    for c in &fixture.props {
        let prop = Prop::read(&raw(&c.prop)?)?;
        let s = prop.sample(c.point, c.time_of_day)?;
        assert_close(s.distance, c.expected.distance, tol, &c.name);
        let part = s.part.and_then(|i| prop.materials().get(i));
        assert!(part.is_some());
        assert_eq!(part, c.expected.part.as_ref(), "{}", c.name);
        let want = &c.expected.surface;
        want.assert_matches(&s.surface, tol, &c.name);
    }
    Ok(())
}

#[test]
fn a_prop_has_its_bounds_or_no_edge_and_reads_the_time_of_day() -> Checked {
    let block = Prop::read(&raw("neutral-block.prop.json")?)?;
    assert_eq!(block.id(), "neutral-block");
    assert_eq!(
        block.bounds(),
        Some([[-0.22, 0.0, -0.22], [0.22, 0.24, 0.22]])
    );
    let studio = Prop::read(&raw("studio.prop.json")?)?;
    assert_eq!(studio.bounds(), None);
    let day = studio.sample([0.0, 0.0, 0.0], 0.0)?;
    let night = studio.sample([0.0, 0.0, 0.0], 2.0)?;
    assert!(day.surface.alb[0] > night.surface.alb[0]);
    Ok(())
}

#[test]
fn a_prop_with_a_plush_key_name_or_a_look_left_out_is_refused_by_name() -> Checked {
    let block = "neutral-block.prop.json";
    let rigged = changed(block, |t| {
        t.as_object_mut()?
            .insert("rig".into(), Value::Object(serde_json::Map::new()));
        Some(())
    })?;
    assert!(
        refusal(&rigged).contains("unknown field `rig`"),
        "{}",
        refusal(&rigged)
    );
    for name in ["paw_L", "palette.fur", "blink"] {
        let reaching = edited(
            block,
            &[("/body/parts/0/d", format!("box + {name}.x").into())],
        )?
        .to_string();
        let got = Prop::read(&reaching);
        assert!(
            matches!(&got, Err(PlushSpecError::Body(BodyError::UnknownName(n))) if n == name),
            "{name}: {got:?}"
        );
    }
    let hipped = changed(block, |t| {
        let spaces = serde_json::json!({ "h": { "bone": "hips", "scale": 1.0 } });
        t.pointer_mut("/body")?
            .as_object_mut()?
            .insert("spaces".into(), spaces);
        Some(())
    })?;
    assert_eq!(refusal(&hipped), "body: unknown name: bone hips");
    let dull = changed(block, |t| {
        t.pointer_mut("/body/paint/wood/base")?
            .as_object_mut()?
            .remove("emit")?;
        Some(())
    })?;
    assert_eq!(
        refusal(&dull),
        "a look is not written out: material `wood`: `emit`"
    );
    let old = edited(block, &[("/schema_version", 2.into())])?.to_string();
    assert!(matches!(
        Prop::read(&old),
        Err(PlushSpecError::UnsupportedSchemaVersion(2))
    ));
    Ok(())
}

#[test]
fn the_version_1_scene_converts_to_the_version_2_one() -> Checked {
    let once = convert::scene(&raw("v1/neutral-scene.scene.json")?)?;
    assert_eq!(once.from, 1);
    assert_eq!(format!("{}\n", once.json), raw("neutral-scene.scene.json")?);
    let twice = convert::scene(&once.json)?;
    assert_eq!(
        twice,
        Converted {
            json: once.json,
            from: SCENE_SCHEMA_VERSION
        }
    );
    let read = SceneSpec::from_json_str(&raw("v1/neutral-scene.scene.json")?)?;
    assert_eq!(
        read,
        SceneSpec::from_json_str(&raw("neutral-scene.scene.json")?)?
    );
    let placed: Vec<(&str, bool)> = read
        .props
        .iter()
        .map(|p| (p.prop.as_str(), p.shadowed))
        .collect();
    assert_eq!(placed, [("studio", true)]);
    let newer = edited("neutral-scene.scene.json", &[("/schema_version", 3.into())])?.to_string();
    assert!(matches!(
        SceneSpec::from_json_str(&newer),
        Err(PlushSpecError::UnsupportedSchemaVersion(3))
    ));
    Ok(())
}

#[test]
fn the_yard_places_the_studio_and_the_block_twice() -> Checked {
    let yard = SceneSpec::from_json_str(&raw("neutral-yard.scene.json")?)?;
    let ids: Vec<&str> = yard.props.iter().map(|p| p.prop.as_str()).collect();
    assert_eq!(ids, ["studio", "neutral-block", "neutral-block"]);
    for id in ["studio", "neutral-block"] {
        assert_eq!(Prop::read(&raw(&format!("{id}.prop.json"))?)?.id(), id);
    }
    Ok(())
}
