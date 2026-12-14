use super::{assert_close, spec_root};
use plushspec::convert::{self, Converted};
use plushspec::{BodyError, PlushSpecError, Prop, SCENE_SCHEMA_VERSION, SceneSpec};
use serde::Deserialize;
use serde_json::Value;
use std::error::Error;
use std::fs;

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

#[derive(Deserialize)]
struct Expected {
    distance: f32,
    part: String,
    surface: Surface,
}

#[derive(Deserialize)]
struct Surface {
    alb: [f32; 3],
    spec: f32,
    gloss: f32,
    wrap: f32,
    sheen: f32,
    emit: [f32; 3],
}

fn raw(path: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(spec_root().join("fixtures").join(path))?)
}

fn edited(
    path: &str,
    edit: impl FnOnce(&mut Value) -> Option<()>,
) -> Result<String, Box<dyn Error>> {
    let mut tree: Value = serde_json::from_str(&raw(path)?)?;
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
fn the_block_samples_match_the_body_fixture() -> Result<(), Box<dyn Error>> {
    let fixture: BodyFixture = serde_json::from_str(&raw("body-conformance-v2.json")?)?;
    let tol = fixture.tolerance;
    assert_ne!(fixture.props.len(), 0);
    for c in &fixture.props {
        let prop = Prop::read(&raw(&c.prop)?)?;
        let s = prop.sample(c.point, c.time_of_day)?;
        assert_close(s.distance, c.expected.distance, tol, &c.name);
        let part = s.part.and_then(|i| prop.materials().get(i));
        assert_eq!(part, Some(&c.expected.part), "{}", c.name);
        let e = &c.expected.surface;
        let pairs = s.surface.alb.into_iter().zip(e.alb);
        let pairs = pairs.chain(s.surface.emit.into_iter().zip(e.emit));
        let scalars = [
            (s.surface.spec, e.spec),
            (s.surface.gloss, e.gloss),
            (s.surface.wrap, e.wrap),
            (s.surface.sheen, e.sheen),
        ];
        for (got, want) in pairs.chain(scalars) {
            assert_close(got, want, tol, &c.name);
        }
    }
    Ok(())
}

#[test]
fn a_prop_has_its_bounds_or_no_edge_and_reads_the_time_of_day() -> Result<(), Box<dyn Error>> {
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
fn a_prop_with_a_plush_key_name_or_a_look_left_out_is_refused_by_name() -> Result<(), Box<dyn Error>>
{
    let block = "neutral-block.prop.json";
    let rigged = edited(block, |t| {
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
        let reaching = edited(block, |t| {
            *t.pointer_mut("/body/parts/0/d")? = format!("box + {name}.x").into();
            Some(())
        })?;
        let got = Prop::read(&reaching);
        assert!(
            matches!(&got, Err(PlushSpecError::Body(BodyError::UnknownName(n))) if n == name),
            "{name}: {got:?}"
        );
    }
    let hipped = edited(block, |t| {
        let spaces = serde_json::json!({ "h": { "bone": "hips", "scale": 1.0 } });
        t.pointer_mut("/body")?
            .as_object_mut()?
            .insert("spaces".into(), spaces);
        Some(())
    })?;
    assert_eq!(refusal(&hipped), "body: unknown name: bone hips");
    let dull = edited(block, |t| {
        t.pointer_mut("/body/paint/wood/base")?
            .as_object_mut()?
            .remove("emit")?;
        Some(())
    })?;
    assert_eq!(
        refusal(&dull),
        "a look is not written out: material `wood`: `emit`"
    );
    let old = edited(block, |t| {
        *t.get_mut("schema_version")? = 2.into();
        Some(())
    })?;
    assert!(matches!(
        Prop::read(&old),
        Err(PlushSpecError::UnsupportedSchemaVersion(2))
    ));
    Ok(())
}

#[test]
fn the_version_1_scene_converts_to_the_version_2_one() -> Result<(), Box<dyn Error>> {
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
    let newer = edited("neutral-scene.scene.json", |t| {
        *t.get_mut("schema_version")? = 3.into();
        Some(())
    })?;
    assert!(matches!(
        SceneSpec::from_json_str(&newer),
        Err(PlushSpecError::UnsupportedSchemaVersion(3))
    ));
    Ok(())
}

#[test]
fn the_yard_places_the_studio_and_the_block_twice() -> Result<(), Box<dyn Error>> {
    let yard = SceneSpec::from_json_str(&raw("neutral-yard.scene.json")?)?;
    let ids: Vec<&str> = yard.props.iter().map(|p| p.prop.as_str()).collect();
    assert_eq!(ids, ["studio", "neutral-block", "neutral-block"]);
    for id in ["studio", "neutral-block"] {
        assert_eq!(Prop::read(&raw(&format!("{id}.prop.json"))?)?.id(), id);
    }
    Ok(())
}
