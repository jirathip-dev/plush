use super::cycles::config;
use super::tree;
use plushspec::pose_library;
use proptest::prelude::*;
use serde_json::Value;

fn fail(e: impl std::fmt::Display) -> TestCaseError {
    TestCaseError::fail(e.to_string())
}

fn renumber(at: &mut Value, numbers: &mut impl Iterator<Item = f32>) {
    match at {
        Value::Number(n) => {
            if let Some(next) = numbers.next() {
                *n = serde_json::Number::from_f64(f64::from(next)).unwrap_or(n.clone());
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| renumber(v, numbers)),
        Value::Object(fields) => fields.iter_mut().for_each(|(_, v)| renumber(v, numbers)),
        _ => {}
    }
}

fn numbers() -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(-1e3_f32..1e3, 1..40)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_file_written_back_reads_the_same(numbers in numbers()) {
        let mut tree = tree("neutral-poses.poses.json").map_err(fail)?;
        renumber(&mut tree, &mut numbers.iter().copied().cycle());
        let poses = pose_library(&tree.to_string()).map_err(fail)?;
        let text = serde_json::to_string(&poses).map_err(fail)?;
        prop_assert_eq!(pose_library(&text).map_err(fail)?, poses);
    }
}
