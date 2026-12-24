use super::{Result, fixture, validated};
use plush_wgsl::shader;
use plushspec::body::typing::{BodyType, FUNCTIONS, function_result};
use plushspec::{Plush, PlushOutfit};
use serde_json::Value;

const TYPES: [BodyType; 4] = [
    BodyType::Float,
    BodyType::Vec2,
    BodyType::Vec3,
    BodyType::Bool,
];

fn function<'a>(wgsl: &'a str, name: &str) -> &'a str {
    let start = wgsl.find(&format!("\nfn {name}(")).unwrap_or(wgsl.len());
    let rest = wgsl.get(start + 1..).unwrap_or_default();
    rest.find("\nfn ")
        .map_or(rest, |end| rest.get(..end).unwrap_or_default())
}

#[test]
fn each_fixture_plush_bare_and_dressed_validates_in_naga() -> Result {
    let bare = Plush::read(&fixture("neutral-plush.plush.json")?)?;
    let outfit = PlushOutfit::from_json_str(&fixture("neutral-outfit.outfit.json")?)?;
    let dressed = bare.wearing(&outfit)?;
    for (plush, parts) in [
        (&bare, &["SKIN", "EYE"][..]),
        (&dressed, &["SKIN", "EYE", "BOOT", "CRATE"][..]),
    ] {
        let out = shader(plush);
        let module = validated(&out.wgsl)?;
        assert_eq!(out.materials, plush.materials());
        for (i, part) in parts.iter().enumerate() {
            let line = format!("const PLUSH_PART_{part}: i32 = {i};");
            assert!(out.wgsl.contains(&line), "{line}");
        }
        let names: Vec<&str> = module
            .functions
            .iter()
            .filter_map(|(_, f)| f.name.as_deref())
            .collect();
        for f in [
            "plush_distance",
            "plush_coarse",
            "plush_skin",
            "plush_surface",
        ] {
            assert!(names.contains(&f), "{f}");
        }
    }
    Ok(())
}

fn signatures(arity: u32) -> Vec<Vec<BodyType>> {
    (0..4_usize.pow(arity))
        .map(|mut n| {
            (0..arity)
                .map(|_| {
                    let t = TYPES.get(n % 4).copied().unwrap_or(BodyType::Float);
                    n /= 4;
                    t
                })
                .collect()
        })
        .collect()
}

fn sample(t: BodyType) -> &'static str {
    match t {
        BodyType::Float => "0.5",
        BodyType::Vec2 => "vec2(0.5, 0.25)",
        BodyType::Vec3 => "vec3(0.5, 0.25, 0.75)",
        BodyType::Bool => "(0.5 < 1.0)",
    }
}

#[test]
fn every_core_function_has_wgsl() -> Result {
    let mut tree: Value = serde_json::from_str(&fixture("neutral-plush.plush.json")?)?;
    let lets = tree
        .pointer_mut("/body/let")
        .and_then(Value::as_array_mut)
        .ok_or("let")?;
    let mut probed = Vec::new();
    for f in FUNCTIONS.iter().map(|b| b.name) {
        for args in (0..=5).flat_map(signatures) {
            let Ok(out) = function_result(f, &args) else {
                continue;
            };
            let list: Vec<&str> = args.iter().copied().map(sample).collect();
            let call = format!("{f}({})", list.join(", "));
            let probe = match out {
                BodyType::Float => call,
                BodyType::Vec2 | BodyType::Vec3 => format!("{call}.x"),
                BodyType::Bool => format!("({call} ? 1.0 : 0.0)"),
            };
            lets.push(Value::from(vec![format!("probe_{}", lets.len()), probe]));
            probed.push(f);
        }
    }
    for f in FUNCTIONS.iter().map(|b| b.name) {
        assert!(probed.contains(&f), "`{f}` has no signature");
    }
    let plush = Plush::read(&tree.to_string())?;
    let wgsl = shader(&plush).wgsl;
    validated(&wgsl)?;
    assert!(function(&wgsl, "plush_distance").contains("plush_sherpa("));
    for coarse in ["plush_coarse", "plush_skin"] {
        assert!(
            !function(&wgsl, coarse).contains("plush_sherpa("),
            "{coarse}"
        );
    }
    Ok(())
}
