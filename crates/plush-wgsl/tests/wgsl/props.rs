use super::{Result, close, fixture, transformed, validated};
use naga::{Module, TypeInner};
use plush_wgsl::{PLACED_BYTES, PropMissing, placed_bytes, props_shader, shader};
use plushspec::rig::ry;
use plushspec::{Frame, Plush, Prop, ScenePlacement, SceneSpec};

fn props() -> Result<[Prop; 2]> {
    Ok([
        Prop::read(&fixture("studio.prop.json")?)?,
        Prop::read(&fixture("neutral-block.prop.json")?)?,
    ])
}

fn joined(scene: &SceneSpec, props: &[&Prop]) -> Result<Module> {
    let plush = Plush::read(&fixture("neutral-plush.plush.json")?)?;
    let text = shader(&plush).wgsl + &props_shader(scene, props)?.wgsl;
    validated(&text)
}

#[test]
fn each_fixture_scene_validates_in_naga_after_the_body() -> Result {
    let [studio, block] = props()?;
    for (file, materials) in [
        ("neutral-scene.scene.json", &["sweep"][..]),
        ("v1/neutral-scene.scene.json", &["sweep"][..]),
        ("neutral-yard.scene.json", &["sweep", "wood", "wood"][..]),
    ] {
        let scene = SceneSpec::from_json_str(&fixture(file)?)?;
        let module = joined(&scene, &[&studio, &block])?;
        let names: Vec<&str> = module
            .functions
            .iter()
            .filter_map(|(_, f)| f.name.as_deref())
            .collect();
        for f in ["plush_props_distance", "plush_props_surface"] {
            assert!(names.contains(&f), "{file}: {f}");
        }
        let out = props_shader(&scene, &[&studio, &block])?;
        assert_eq!(out.materials, materials, "{file}");
        assert!(out.wgsl.contains("const PLUSH_PART_SKY: i32 = -2;"));
    }
    Ok(())
}

#[test]
fn a_scene_placing_a_prop_not_given_is_prop_missing() -> Result {
    let [studio, _] = props()?;
    let scene = SceneSpec::from_json_str(&fixture("neutral-yard.scene.json")?)?;
    let missing = PropMissing {
        id: "neutral-block".into(),
    };
    assert_eq!(
        props_shader(&scene, &[&studio]).err(),
        Some(missing.clone())
    );
    assert_eq!(placed_bytes(&scene, &[&studio], 0.0).err(), Some(missing));
    Ok(())
}

#[test]
fn a_prop_without_eye_channels_draws_an_open_eye_looking_ahead() -> Result {
    let eyed = |d: &str| -> Result<Prop> {
        let from = "\"d\": \"box\"";
        let block = fixture("neutral-block.prop.json")?;
        assert!(block.contains(from));
        Ok(Prop::read(
            &block.replace(from, &format!("\"d\": \"{d}\"")),
        )?)
    };
    let ahead = "vec3(0.0, 0.0, 1.0)";
    let eye = eyed(&format!(
        "bead_eye(p, eye_dir(1.0, {ahead}, vec2(1.0, 1.0)), 1.0, 0.1)"
    ))?;
    let ball = eyed("ellipsoid(p, vec3(0.1, 0.1, 0.1))")?;
    for p in [[0.3, 0.0, 0.0], [0.05, 0.02, 0.01], [-0.2, 0.4, 0.3]] {
        let [eye, ball] = [eye.sample(p, 0.0)?, ball.sample(p, 0.0)?];
        close(&[eye.distance], &[ball.distance], "an open eye");
    }
    let mut scene = SceneSpec::from_json_str(&fixture("neutral-yard.scene.json")?)?;
    scene.props.retain(|at| at.prop == "neutral-block");
    assert_ne!(scene.props.len(), 0);
    joined(&scene, &[&eye])?;
    Ok(())
}

#[test]
fn a_sky_part_is_numbered_sky_and_names_no_material() -> Result {
    let window = fixture("neutral-block.prop.json")?
        .replace("\"neutral-block\"", "\"window\"")
        .replace("[\n      \"wood\"\n    ]", "[\"wood\", \"sky\"]")
        .replace(
            "\"layer\": 0.0\n      }",
            "\"layer\": 0.0\n      },\n      {\"material\": \"sky\", \"d\": \"box + 0.01\", \"layer\": 0.0}",
        );
    let window = Prop::read(&window)?;
    assert_eq!(window.materials(), ["wood", "sky"]);
    let mut scene = SceneSpec::from_json_str(&fixture("neutral-yard.scene.json")?)?;
    for at in &mut scene.props {
        at.prop = "window".into();
    }
    joined(&scene, &[&window])?;
    let out = props_shader(&scene, &[&window])?;
    assert_eq!(out.materials, ["wood", "wood", "wood"]);
    assert!(out.wgsl.contains("part = -2;"));
    Ok(())
}

#[test]
fn placed_bytes_fill_each_member_where_naga_lays_out_plush_placed() -> Result {
    let [studio, block] = props()?;
    let scene = SceneSpec::from_json_str(&fixture("neutral-yard.scene.json")?)?;
    let module = joined(&scene, &[&studio, &block])?;
    let span_of = |name: &str| {
        module
            .types
            .iter()
            .find(|(_, t)| t.name.as_deref() == Some(name))
            .map(|(_, t)| t.inner.clone())
    };
    let Some(TypeInner::Struct { members, span }) = span_of("PlushPlaced") else {
        return Err("no PlushPlaced struct".into());
    };
    assert_eq!(usize::try_from(span)?, PLACED_BYTES);
    let Some(TypeInner::Struct { span: all, .. }) = span_of("PlushProps") else {
        return Err("no PlushProps struct".into());
    };
    let bytes = placed_bytes(&scene, &[&studio, &block], 2.0)?;
    assert_eq!(bytes.len(), usize::try_from(all)?);
    assert_eq!(bytes.len(), scene.props.len() * PLACED_BYTES);
    let offset = |name: &str| -> Result<usize> {
        let m = members.iter().find(|m| m.name.as_deref() == Some(name));
        Ok(usize::try_from(m.ok_or(name.to_string())?.offset)? / 4)
    };
    let (to_prop, bound, knobs) = (offset("to_prop")?, offset("bound")?, offset("knobs")?);
    let floats: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|b| b.try_into().map(f32::from_le_bytes))
        .collect::<std::result::Result<_, _>>()?;
    for (at, one) in scene
        .props
        .iter()
        .zip(floats.chunks_exact(PLACED_BYTES / 4))
    {
        let prop = if at.prop == "studio" { &studio } else { &block };
        let to = |at: usize, n: usize| one.get(at..at + n).ok_or("short");
        check(at, prop, to(to_prop, 16)?, to(bound, 4)?, to(knobs, 4)?);
    }
    Ok(())
}

fn check(at: &ScenePlacement, prop: &Prop, to_prop: &[f32], sphere: &[f32], knobs: &[f32]) {
    let frame = Frame {
        rotation: ry(at.yaw),
        origin: at.at,
        s: at.scale,
    };
    let probe = [0.1, 0.05, -0.15];
    close(&transformed(to_prop, frame.apply(probe)), &probe, "to_prop");
    let shadowed = if at.shadowed { 1.0 } else { 0.0 };
    close(knobs, &[2.0, at.scale, shadowed, 0.0], "knobs");
    let Some(corners) = prop.bounds() else {
        close(sphere, &[0.0, 0.0, 0.0, -1.0], "an edgeless bound");
        return;
    };
    let radius = sphere.get(3).copied().unwrap_or(0.0);
    for corner in corners {
        let world = frame.apply(corner);
        let gap: f32 = world
            .iter()
            .zip(sphere)
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        assert!(
            gap.sqrt() <= radius * (1.0 + 1e-5),
            "{corner:?} outside the bound"
        );
    }
}
