use super::{load_neutral_plush, spec_root};
use plushspec::body::typing::{BodyType, base_env};
use plushspec::{BodyChannels, BodySample, Plush, PlushOutfit, PlushRigPose, PlushRigSkeleton};
use serde_json::{Value, json};
use std::error::Error;
use std::fs;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const AT: [f32; 3] = [0.25, -0.5, 2.0];

fn plush_with(edits: &[(&str, Value)]) -> Result<Plush> {
    let raw = fs::read_to_string(spec_root().join("fixtures/neutral-plush.plush.json"))?;
    let mut tree: Value = serde_json::from_str(&raw)?;
    for (at, value) in edits {
        *tree.pointer_mut(at).ok_or(*at)? = value.clone();
    }
    Ok(Plush::read(&tree.to_string())?)
}

fn sampled(plush: &Plush) -> Result<BodySample> {
    let skeleton = plush.skeleton(&PlushRigPose::default(), [0.0; 2]);
    Ok(plush.sample(AT, &skeleton, &BodyChannels::default())?)
}

fn part(d: &str) -> Value {
    json!([{ "material": "skin", "d": d, "layer": 0.0 }])
}

fn distance_of(d: &str) -> Result<f32> {
    Ok(sampled(&plush_with(&[("/body/parts", part(d))])?)?.distance)
}

fn bits(s: &BodySample) -> Vec<u32> {
    let u = &s.surface;
    let floats = [s.distance, u.spec, u.gloss, u.wrap, u.sheen];
    let all = floats.iter().chain(&u.alb).chain(&u.emit);
    all.map(|f| f.to_bits()).collect()
}

#[test]
fn both_sides_of_every_branch_give_their_value() -> Result {
    for (d, want) in [
        ("p.x < 1.0 ? 3.0 : 4.0", 3.0),
        ("p.x > 1.0 ? 3.0 : 4.0", 4.0),
        ("poke == 0.0 ? 3.0 : p.z", 3.0),
        ("poke != 0.0 ? 3.0 : p.z", 2.0),
        ("p.x < 1.0 && p.y < 0.0 ? 3.0 : 4.0", 3.0),
        ("p.x < 1.0 && p.y > 0.0 ? 3.0 : 4.0", 4.0),
        ("p.x > 1.0 && p.y < 0.0 ? 3.0 : 4.0", 4.0),
        ("p.x > 1.0 || p.y < 0.0 ? 3.0 : 4.0", 3.0),
        ("p.x < 1.0 || p.y > 0.0 ? 3.0 : 4.0", 3.0),
        ("p.x > 1.0 || p.y > 0.0 ? 3.0 : 4.0", 4.0),
        ("!(p.x < 1.0) ? 3.0 : p.x < 0.0 ? 5.0 : p.zyx.x + 4.0", 6.0),
        ("length(vec3(p.xy, 1.0).yx * 0.0 + vec2(3.0, 4.0))", 5.0),
        ("dot(p.xy, vec2(4.0, 2.0)) + 1.0", 1.0),
    ] {
        assert_eq!(distance_of(d)?.to_bits(), f32::to_bits(want), "{d}");
    }
    Ok(())
}

#[test]
fn a_part_whose_when_fails_is_not_there() -> Result {
    let parts = |when: &str| {
        json!([
            { "material": "skin", "d": "2.0", "layer": 0.0 },
            { "material": "eye", "d": "1.0", "when": when, "layer": 1.0 }
        ])
    };
    for (when, want) in [
        ("p.x < 1.0", (1.0, Some(1))),
        ("p.x > 1.0", (2.0, Some(0))),
        ("props == 0.0", (1.0, Some(1))),
        ("props != 0.0", (2.0, Some(0))),
    ] {
        let s = sampled(&plush_with(&[("/body/parts", parts(when))])?)?;
        assert_eq!(
            (s.distance.to_bits(), s.part),
            (f32::to_bits(want.0), want.1),
            "{when}"
        );
    }
    let none = json!([{ "material": "skin", "d": "1.0", "when": "p.x > 1.0", "layer": 0.0 }]);
    assert_eq!(sampled(&plush_with(&[("/body/parts", none)])?)?.part, None);
    Ok(())
}

#[test]
fn a_rule_sees_the_fields_set_before_it_and_a_let_keeps_the_ones_it_read() -> Result {
    let paint = json!({
        "base": {
            "alb": "vec3(1.0, 2.0, 3.0)", "spec": "alb.y", "gloss": "8.0", "wrap": "was",
            "sheen": "0.0", "emit": "vec3(0.0, 0.0, 0.0)"
        },
        "let": [["was", "gloss * 2.0"]],
        "rules": [
            { "when": "p.x < 1.0", "set": { "alb": "alb * 2.0", "spec": "spec + alb.x" } },
            { "when": "p.x > 1.0", "set": { "alb": "alb * 9.0", "sheen": "1.0" } },
            { "when": "poke == 0.0", "set": { "gloss": "gloss + spec" } },
            { "set": { "emit": "alb" } }
        ]
    });
    let edits = [("/body/parts", part("1.0")), ("/body/paint/skin", paint)];
    let s = sampled(&plush_with(&edits)?)?;
    let want = [1.0, 4.0, 12.0, 16.0, 0.0, 2.0, 4.0, 6.0, 2.0, 4.0, 6.0];
    assert_eq!(bits(&s), want.map(f32::to_bits));
    Ok(())
}

fn marked() -> (PlushRigSkeleton, BodyChannels, Vec<(String, [f32; 3])>) {
    let mut sk = PlushRigSkeleton::default();
    let mut channels = BodyChannels::default();
    let mut want = Vec::new();
    let mut next = 0.0_f32;
    let mut mark = || {
        next += 1.0;
        [next, next + 0.25, next + 0.5]
    };
    for (i, side) in ["L", "R"].iter().enumerate() {
        let [root, elbow, paw] = [mark(), mark(), mark()];
        for (slot, value) in [(&mut sk.arm_root, root), (&mut sk.paw, paw)] {
            slot.iter_mut().skip(i).take(1).for_each(|s| *s = value);
        }
        let fore = sk.fore.iter_mut().skip(i).take(1);
        fore.for_each(|f| f.origin = elbow);
        for (name, value) in [("arm_root", root), ("elbow", elbow), ("paw", paw)] {
            want.push((format!("{name}_{side}"), value));
        }
    }
    for (i, tail) in sk.tail.iter_mut().enumerate() {
        let ([x, y, z], [r, ..]) = (mark(), mark());
        *tail = [x, y, z, r];
        want.push((format!("tail{i}"), [x, y, z]));
        want.push((format!("tail{i}_r"), [r; 3]));
    }
    channels.poke_at = mark();
    want.push(("poke_at".into(), channels.poke_at));
    let [x, y, _] = mark();
    channels.look = [x, y];
    want.push(("look".into(), [x, y, 0.0]));
    for (name, ty) in base_env() {
        if ty == BodyType::Float && !name.starts_with("tail") {
            let [x, ..] = mark();
            channels.floats.insert(name.clone(), x);
            want.push((name, [x; 3]));
        }
    }
    (sk, channels, want)
}

#[test]
fn every_name_reads_its_own_value() -> Result {
    let (sk, channels, mut want) = marked();
    let palette = load_neutral_plush()?.spec().palette.clone();
    let colours = palette
        .named()
        .map(|(key, c)| (format!("palette.{key}"), c));
    want.extend(colours);
    want.push(("p".into(), AT));
    let env = base_env();
    assert_eq!(want.len(), env.len());
    for (name, value) in want {
        let lanes: &[&str] = match env.get(&name).ok_or(name.clone())? {
            BodyType::Float | BodyType::Bool => &[""],
            BodyType::Vec2 => &[".x", ".y"],
            BodyType::Vec3 => &[".x", ".y", ".z"],
        };
        for (lane, x) in lanes.iter().zip(value) {
            let read = format!("{name}{lane}");
            let plush = plush_with(&[("/body/parts", part(&read))])?;
            let s = plush.sample(AT, &sk, &channels)?;
            assert_eq!(s.distance.to_bits(), x.to_bits(), "{read}");
        }
    }
    Ok(())
}

#[test]
fn a_posed_body_samples_as_the_plush_and_its_materials_make_it_up() -> Result {
    let outfit = fs::read_to_string(spec_root().join("fixtures/neutral-outfit.outfit.json"))?;
    let plush = load_neutral_plush()?.wearing(&PlushOutfit::from_json_str(&outfit)?)?;
    let sk = plush.skeleton(&PlushRigPose::default(), [0.2, -0.1]);
    let channels = BodyChannels::default();
    let posed = plush.posed(&sk, &channels);
    let own: Vec<_> = (0..plush.materials().len())
        .map(|m| posed.only(m))
        .collect();
    for i in 0..125_u8 {
        let axis = |n: u8| f32::from(n % 5) * 0.3 - 0.6;
        let p = [axis(i), axis(i / 5) + 0.6, axis(i / 25)];
        let whole = posed.sample(p);
        assert_eq!(bits(&whole), bits(&plush.sample(p, &sk, &channels)?));
        assert_eq!(posed.distance(p).to_bits(), whole.distance.to_bits());
        let nearest = own.iter().map(|o| o.distance(p)).fold(f32::MAX, f32::min);
        assert_eq!(nearest.to_bits(), whole.distance.to_bits());
        let winner = whole.part.and_then(|m| own.get(m)).ok_or("no part")?;
        assert_eq!(bits(&winner.sample(p)), bits(&whole));
    }
    Ok(())
}

#[test]
fn a_number_that_is_no_number_is_refused_as_it_is_read() {
    let why = plush_with(&[("/body/parts", part("p.x < 9.0 ? 1.0 : 1.2.3"))]);
    let why = why.map_or_else(|e| e.to_string(), |_| String::new());
    assert!(why.contains("bad number `1.2.3`"), "{why}");
}
