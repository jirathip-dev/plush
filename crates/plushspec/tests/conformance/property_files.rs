use super::spec_root;
use plushspec::convert::{self, Converted, OLDEST_CONVERTED, OLDEST_SCENE_CONVERTED};
use plushspec::{
    Plush, PlushOutfit, PlushSpecError, Prop, SCENE_SCHEMA_VERSION, SUPPORTED_SCHEMA_VERSION,
    SceneSpec, pose_library,
};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed, TestCaseError};
use serde_json::{Value, json};
use std::fs;

type Convert = fn(&str) -> Result<Converted, PlushSpecError>;

const FILES: [(&str, u32, Convert); 6] = [
    ("neutral-plush.plush.json", 3, convert::plush),
    ("v2/neutral-plush.plush.json", 2, convert::plush),
    ("neutral-outfit.outfit.json", 3, convert::outfit),
    ("v2/neutral-outfit.outfit.json", 2, convert::outfit),
    ("neutral-scene.scene.json", 2, convert::scene),
    ("v1/neutral-scene.scene.json", 1, convert::scene),
];

pub(super) fn config(cases: u32) -> ProptestConfig {
    ProptestConfig {
        cases,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
            "proptest-regressions",
        ))),
        rng_seed: RngSeed::Fixed(77),
        ..ProptestConfig::default()
    }
}

pub(super) fn fail(e: impl std::fmt::Display) -> TestCaseError {
    TestCaseError::fail(e.to_string())
}

pub(super) fn tree(path: &str) -> Result<Value, TestCaseError> {
    let text = fs::read_to_string(spec_root().join("fixtures").join(path)).map_err(fail)?;
    serde_json::from_str(&text).map_err(fail)
}

fn renumber(at: &mut Value, numbers: &mut impl Iterator<Item = f32>) {
    match at {
        Value::Number(n) => {
            if let Some(next) = numbers.next() {
                *n = serde_json::Number::from_f64(f64::from(next)).unwrap_or(n.clone());
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| renumber(v, numbers)),
        Value::Object(fields) => fields
            .iter_mut()
            .filter(|(key, _)| *key != "schema_version")
            .for_each(|(_, v)| renumber(v, numbers)),
        _ => {}
    }
}

fn renumbered(path: &str, numbers: &[f32]) -> Result<String, TestCaseError> {
    let mut tree = tree(path)?;
    renumber(&mut tree, &mut numbers.iter().copied().cycle());
    Ok(tree.to_string())
}

fn leaves<'a>(at: &'a mut Value, out: &mut Vec<&'a mut Value>) {
    match at {
        Value::Array(items) => items.iter_mut().for_each(|v| leaves(v, out)),
        Value::Object(fields) => fields
            .iter_mut()
            .filter(|(key, _)| *key != "schema_version")
            .for_each(|(_, v)| leaves(v, out)),
        leaf => out.push(leaf),
    }
}

fn numbers() -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(-1e3_f32..1e3, 1..40)
}

fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<f64>().prop_map(Value::from),
        "\\PC{0,8}".prop_map(Value::from),
    ];
    leaf.prop_recursive(3, 16, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            prop::collection::btree_map("[a-z_]{1,6}", inner, 0..4).prop_map(|m| json!(m)),
        ]
    })
}

fn unsupported<T>(got: &Result<T, PlushSpecError>, version: u32) -> bool {
    matches!(got, Err(PlushSpecError::UnsupportedSchemaVersion(n)) if *n == version)
}

proptest! {
    #![proptest_config(config(24))]

    #[test]
    fn converting_twice_is_converting_once(numbers in numbers()) {
        for (path, version, convert) in FILES {
            let once = convert(&renumbered(path, &numbers)?).map_err(fail)?;
            let twice = convert(&once.json).map_err(fail)?;
            prop_assert_eq!(once.from, version, "{}", path);
            prop_assert_eq!(&twice.json, &once.json, "{}", path);
            prop_assert!(twice.from >= once.from, "{}", path);
        }
    }

    #[test]
    fn converting_a_current_file_keeps_what_it_says(numbers in numbers()) {
        let json = renumbered("neutral-plush.plush.json", &numbers)?;
        let kept = convert::plush(&json).map_err(fail)?.json;
        prop_assert_eq!(Plush::read(&kept).map_err(fail)?, Plush::read(&json).map_err(fail)?);

        let json = renumbered("neutral-outfit.outfit.json", &numbers)?;
        let kept = convert::outfit(&json).map_err(fail)?.json;
        prop_assert_eq!(
            PlushOutfit::from_json_str(&kept).map_err(fail)?,
            PlushOutfit::from_json_str(&json).map_err(fail)?
        );

        let json = renumbered("neutral-scene.scene.json", &numbers)?;
        let kept = convert::scene(&json).map_err(fail)?.json;
        prop_assert_eq!(
            SceneSpec::from_json_str(&kept).map_err(fail)?,
            SceneSpec::from_json_str(&json).map_err(fail)?
        );
    }

    #[test]
    fn a_file_written_back_reads_the_same(numbers in numbers()) {
        let plush = Plush::read(&renumbered("neutral-plush.plush.json", &numbers)?).map_err(fail)?;
        let text = serde_json::to_string(plush.spec()).map_err(fail)?;
        prop_assert_eq!(Plush::read(&text).map_err(fail)?, plush);

        let outfit = PlushOutfit::from_json_str(&renumbered("neutral-outfit.outfit.json", &numbers)?)
            .map_err(fail)?;
        let text = serde_json::to_string(&outfit).map_err(fail)?;
        prop_assert_eq!(PlushOutfit::from_json_str(&text).map_err(fail)?, outfit);

        for path in ["neutral-scene.scene.json", "neutral-yard.scene.json"] {
            let scene = SceneSpec::from_json_str(&renumbered(path, &numbers)?).map_err(fail)?;
            let text = serde_json::to_string(&scene).map_err(fail)?;
            prop_assert_eq!(SceneSpec::from_json_str(&text).map_err(fail)?, scene);
        }

        let poses = pose_library(&renumbered("neutral-poses.poses.json", &numbers)?).map_err(fail)?;
        let text = serde_json::to_string(&poses).map_err(fail)?;
        prop_assert_eq!(pose_library(&text).map_err(fail)?, poses);
    }

    #[test]
    fn a_prop_reads_the_same_however_its_json_is_laid_out(numbers in numbers()) {
        for path in ["neutral-block.prop.json", "studio.prop.json"] {
            let json = renumbered(path, &numbers)?;
            let value: Value = serde_json::from_str(&json).map_err(fail)?;
            let pretty = serde_json::to_string_pretty(&value).map_err(fail)?;
            prop_assert_eq!(Prop::read(&pretty).map_err(fail)?, Prop::read(&json).map_err(fail)?);
        }
    }

    #[test]
    fn readers_refuse_exactly_the_versions_they_have_no_step_for(
        version in prop_oneof![0_u32..8, any::<u32>()]
    ) {
        let at = |path: &str| -> Result<String, TestCaseError> {
            let mut tree = tree(path)?;
            *tree.get_mut("schema_version").ok_or_else(|| fail(path))? = version.into();
            Ok(tree.to_string())
        };
        let recipe = !(OLDEST_CONVERTED..=SUPPORTED_SCHEMA_VERSION).contains(&version);
        let scene = !(OLDEST_SCENE_CONVERTED..=SCENE_SCHEMA_VERSION).contains(&version);
        let plush = Plush::read(&at("neutral-plush.plush.json")?);
        prop_assert_eq!(unsupported(&plush, version), recipe);
        let outfit = PlushOutfit::from_json_str(&at("neutral-outfit.outfit.json")?);
        prop_assert_eq!(unsupported(&outfit, version), recipe);
        let read = SceneSpec::from_json_str(&at("neutral-scene.scene.json")?);
        prop_assert_eq!(unsupported(&read, version), scene);
        let prop = Prop::read(&at("neutral-block.prop.json")?);
        prop_assert_eq!(unsupported(&prop, version), version != SUPPORTED_SCHEMA_VERSION);
    }

    #[test]
    fn a_damaged_file_is_answered_the_same_way_twice(
        damage in any_json(),
        place in any::<prop::sample::Index>(),
    ) {
        for (path, _, convert) in FILES {
            let mut tree = tree(path)?;
            let mut all = Vec::new();
            leaves(&mut tree, &mut all);
            let at = place.index(all.len());
            if let Some(leaf) = all.into_iter().nth(at) {
                *leaf = damage.clone();
            }
            let json = tree.to_string();
            prop_assert_eq!(format!("{:?}", convert(&json)), format!("{:?}", convert(&json)));
        }
    }
}
