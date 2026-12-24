use plushspec::body::ir::{Formula, Op};
use plushspec::body::typing::{BodyType, CHANNELS, JOINTS, PALETTE};

const LANES: [&str; 4] = ["x", "y", "z", "w"];

pub(crate) fn rig_names() -> Vec<String> {
    let mut names = vec!["p".to_string()];
    let mut floats = (0..).flat_map(|i| LANES.map(|lane| format!("rig.channels[{i}].{lane}")));
    names.extend(CHANNELS.iter().filter_map(|(name, _)| match *name {
        "poke_at" => Some("rig.poke_at.xyz".into()),
        "look" => Some("rig.look.xy".into()),
        _ => floats.next(),
    }));
    names.extend(JOINTS.iter().map(|joint| {
        let point = match (joint.strip_prefix("tail"), joint.rsplit_once('_')) {
            (Some(i), _) => format!("tail[{i}]"),
            (_, Some((field, side))) => sided(field, side),
            _ => (*joint).to_string(),
        };
        format!("rig.{point}.xyz")
    }));
    names.extend((0..4).map(|i| format!("rig.tail[{i}].w")));
    names.extend((0..PALETTE.len()).map(|i| format!("rig.palette[{i}].xyz")));
    names
}

pub(crate) fn sided(field: &str, side: &str) -> String {
    format!("{field}[{}]", u8::from(side == "R"))
}

pub(crate) fn print(formula: &Formula, names: &mut Vec<String>, coarse: bool) -> String {
    formula.run(names, |op, regs| spelled(op, regs, coarse))
}

fn spelled(op: &Op, regs: &[String], coarse: bool) -> String {
    let at = |i: usize| regs.get(i).map_or("", String::as_str);
    match op {
        Op::Number { text, .. } => literal(text),
        Op::Swizzle { of, lanes } => format!("{}.{lanes}", at(*of)),
        Op::Splat { of, ty } => format!("{}({})", wgsl_type(*ty), at(*of)),
        Op::Call { builtin, .. } if coarse && builtin.name == "sherpa" => "0.0".into(),
        Op::Call { builtin, args, ty } => {
            let args: Vec<&str> = args.iter().map(|a| at(a.at)).collect();
            let width = match ty {
                BodyType::Vec2 => "2",
                BodyType::Vec3 => "3",
                BodyType::Float | BodyType::Bool => "",
            };
            let text = builtin
                .wgsl(*ty)
                .replace("$*", &args.join(", "))
                .replace("$T", wgsl_type(*ty))
                .replace("$N", width);
            args.iter()
                .enumerate()
                .fold(text, |text, (i, arg)| text.replace(&format!("${i}"), arg))
        }
    }
}

pub(crate) fn wgsl_type(t: BodyType) -> &'static str {
    match t {
        BodyType::Float => "f32",
        BodyType::Vec2 => "vec2<f32>",
        BodyType::Vec3 => "vec3<f32>",
        BodyType::Bool => "bool",
    }
}

pub(crate) fn literal(lexeme: &str) -> String {
    if lexeme.contains(['.', 'e', 'E']) {
        format!("{lexeme}f")
    } else {
        format!("{lexeme}.0f")
    }
}
