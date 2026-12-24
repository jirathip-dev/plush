use super::property_files::{config, fail, tree};
use plushspec::body::typing::{base_env, infer};
use plushspec::{BodyChannels, BodyType, Expr, Plush, PlushRigPose};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

const TOKENS: [&str; 24] = [
    "p", "poke", "torso", "nope", "1.0", "0.5", "2", ".5", "(", ")", ",", "+", "-", "*", "/", "<",
    "==", "&&", "?", ":", "!", ".x", "vec3(", "length(",
];

fn number() -> impl Strategy<Value = String> {
    (0_u16..400).prop_map(|n| format!("{:.2}", f32::from(n) * 0.01))
}

fn float() -> impl Strategy<Value = String> {
    let leaf = prop_oneof![
        number(),
        prop::sample::select(vec!["p.x", "p.y", "p.z", "poke", "length(p)"]).prop_map(String::from),
    ];
    leaf.prop_recursive(4, 32, 3, |inner| {
        let two = (inner.clone(), inner.clone());
        let three = (inner.clone(), inner.clone(), inner.clone());
        prop_oneof![
            (two.clone(), prop::sample::select(vec!["+", "-", "*", "/"]))
                .prop_map(|((a, b), op)| format!("({a} {op} {b})")),
            (two, prop::sample::select(vec!["min", "max", "pow", "step"]))
                .prop_map(|((a, b), f)| format!("{f}({a}, {b})")),
            (
                three.clone(),
                prop::sample::select(vec!["mix", "clamp", "smin"])
            )
                .prop_map(|((a, b, c), f)| format!("{f}({a}, {b}, {c})")),
            three
                .clone()
                .prop_map(|(a, b, c)| format!("({a} < {b} ? {c} : -{a})")),
            three.prop_map(|(a, b, c)| format!("length(vec3({a}, {b}, {c}))")),
        ]
    })
}

fn soup() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(TOKENS.to_vec()), 0..14).prop_map(|t| t.join(" "))
}

fn recipe_with(d: &str) -> Result<String, TestCaseError> {
    let mut tree = tree("neutral-plush.plush.json")?;
    *tree
        .pointer_mut("/body/parts/0/d")
        .ok_or_else(|| fail("no first part"))? = d.into();
    Ok(tree.to_string())
}

fn sampled(plush: &Plush, p: [f32; 3]) -> String {
    let skeleton = plush.skeleton(&PlushRigPose::default(), [0.0, 0.0]);
    format!("{:?}", plush.sample(p, &skeleton, &BodyChannels::default()))
}

proptest! {
    #![proptest_config(config(256))]

    #[test]
    fn parsing_any_text_gives_one_answer(text in prop_oneof!["\\PC{0,40}", soup()]) {
        let first = format!("{:?}", Expr::parse(&text));
        prop_assert_eq!(first, format!("{:?}", Expr::parse(&text)));
    }

    #[test]
    fn a_generated_float_expression_types_as_a_float(text in float()) {
        let expr = Expr::parse(&text).map_err(|e| fail(format!("{text}: {e}")))?;
        let ty = infer(&expr, &base_env()).map_err(|e| fail(format!("{text}: {e}")))?;
        prop_assert_eq!(ty, BodyType::Float, "{}", text);
    }
}

proptest! {
    #![proptest_config(config(64))]

    #[test]
    fn a_generated_part_resolves_and_samples_the_same_twice(
        text in float(),
        p in prop::array::uniform3(-1.5_f32..1.5),
    ) {
        let json = recipe_with(&text)?;
        let first = Plush::read(&json).map_err(|e| fail(format!("{text}: {e}")))?;
        let second = Plush::read(&json).map_err(|e| fail(format!("{text}: {e}")))?;
        prop_assert_eq!(first.body(), second.body());
        let sample = sampled(&first, p);
        prop_assert!(sample.starts_with("Ok"), "{}: {}", text, sample);
        prop_assert_eq!(sample, sampled(&second, p));
    }

    #[test]
    fn a_part_of_any_tokens_is_answered_the_same_way_twice(text in soup()) {
        let json = recipe_with(&text)?;
        let read = |json: &str| match Plush::read(json) {
            Ok(plush) => sampled(&plush, [0.1, 0.2, 0.3]),
            Err(e) => e.to_string(),
        };
        prop_assert_eq!(read(&json), read(&json));
    }
}
