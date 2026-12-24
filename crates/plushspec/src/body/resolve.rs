use super::BodyError;
use super::expr::Expr;
use super::inputs::{figure_names, prop_names};
use super::lower::lower;
use super::model::{PlushBody, PlushLet, PlushPaint, PlushPaintRule, PlushSpace};
use super::program::Program;
use super::typing::{BONES, BodyType, base_env, infer, prop_env, require};
use std::collections::BTreeMap;

/// The surface fields a paint rule may set, in their fixed order.
pub const SURFACE_FIELDS: [(&str, BodyType); 6] = [
    ("alb", BodyType::Vec3),
    ("spec", BodyType::Float),
    ("gloss", BodyType::Float),
    ("wrap", BodyType::Float),
    ("sheen", BodyType::Float),
    ("emit", BodyType::Vec3),
];

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedLet {
    pub name: String,
    pub expr: Expr,
    pub ty: BodyType,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSpace {
    pub name: String,
    pub bone: String,
    pub scale: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPart {
    pub material: usize,
    pub d: Expr,
    pub when: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedRule {
    pub when: Option<Expr>,
    pub sets: Vec<(String, Expr)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPaint {
    pub base: ResolvedRule,
    pub lets: Vec<ResolvedLet>,
    pub rules: Vec<ResolvedRule>,
}

/// A body ready to evaluate or compile: every name expanded, parsed and typed (BODY.md §3–4); a copy with changed trees samples as before.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedBody {
    pub spaces: Vec<ResolvedSpace>,
    pub lets: Vec<ResolvedLet>,
    pub parts: Vec<ResolvedPart>,
    pub materials: Vec<String>,
    pub paints: Vec<ResolvedPaint>,
    pub bound: Vec<[f32; 3]>,
    pub(crate) program: Program,
}

impl ResolvedBody {
    pub fn new(body: &PlushBody) -> Result<Self, BodyError> {
        let mut out = Self::within(body, base_env(), &BONES)?;
        out.program = lower(&out, figure_names(), true)?;
        Ok(out)
    }

    pub(crate) fn prop(body: &PlushBody) -> Result<Self, BodyError> {
        let mut out = Self::within(body, prop_env(), &["root"])?;
        out.program = lower(&out, prop_names(), false)?;
        Ok(out)
    }

    fn within(
        body: &PlushBody,
        mut env: BTreeMap<String, BodyType>,
        bones: &[&str],
    ) -> Result<Self, BodyError> {
        let spaces = expand_spaces(&body.spaces, bones)?;
        for s in &spaces {
            env.insert(s.name.clone(), BodyType::Vec3);
        }
        let lets = typed(&body.lets, &mut env)?;
        let parts = body
            .parts
            .iter()
            .map(|part| {
                let material = body
                    .materials
                    .iter()
                    .position(|m| *m == part.material)
                    .ok_or_else(|| BodyError::UnknownName(format!("material {}", part.material)))?;
                let d = Expr::parse(&part.d)?;
                require(infer(&d, &env)?, BodyType::Float, "a part's `d`")?;
                let when = part.when.as_deref().map(Expr::parse).transpose()?;
                if let Some(w) = &when {
                    require(infer(w, &env)?, BodyType::Bool, "a part's `when`")?;
                }
                Ok(ResolvedPart { material, d, when })
            })
            .collect::<Result<Vec<_>, BodyError>>()?;
        let paints = body
            .materials
            .iter()
            .map(|m| paint(body.paint.get(m), &env))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            spaces,
            lets,
            parts,
            materials: body.materials.clone(),
            paints,
            bound: body.bound.clone(),
            program: Program::default(),
        })
    }
}

fn expand_spaces(
    spaces: &BTreeMap<String, PlushSpace>,
    bones: &[&str],
) -> Result<Vec<ResolvedSpace>, BodyError> {
    let mut out = Vec::new();
    for (name, space) in spaces {
        let sides: &[&str] = if name.contains("{side}") {
            &["L", "R"]
        } else {
            &[""]
        };
        for side in sides {
            let bone = if side.is_empty() {
                space.bone.clone()
            } else {
                space.bone.replace("{side}", side)
            };
            if !bones.contains(&bone.as_str()) {
                return Err(BodyError::UnknownName(format!("bone {bone}")));
            }
            out.push(ResolvedSpace {
                name: name.replace("{side}", side),
                bone,
                scale: space.scale,
            });
        }
    }
    Ok(out)
}

#[must_use]
pub(crate) fn expand_sides(lets: &[PlushLet]) -> Vec<PlushLet> {
    lets.iter()
        .flat_map(|e| {
            if e.name.contains("{side}") {
                ["L", "R"]
                    .iter()
                    .map(|s| PlushLet {
                        name: e.name.replace("{side}", s),
                        expr: e.expr.replace("{side}", s),
                    })
                    .collect()
            } else {
                vec![e.clone()]
            }
        })
        .collect()
}

fn typed(
    lets: &[PlushLet],
    env: &mut BTreeMap<String, BodyType>,
) -> Result<Vec<ResolvedLet>, BodyError> {
    expand_sides(lets)
        .into_iter()
        .map(|e| {
            let expr = Expr::parse(&e.expr)?;
            let ty = infer(&expr, env)?;
            env.insert(e.name.clone(), ty);
            Ok(ResolvedLet {
                name: e.name,
                expr,
                ty,
            })
        })
        .collect()
}

fn paint(
    paint: Option<&PlushPaint>,
    body_env: &BTreeMap<String, BodyType>,
) -> Result<ResolvedPaint, BodyError> {
    let empty = PlushPaint::default();
    let paint = paint.unwrap_or(&empty);
    let mut env = body_env.clone();
    for (field, ty) in SURFACE_FIELDS {
        env.insert(field.to_string(), ty);
    }
    let lets = typed(&paint.lets, &mut env)?;
    let base_rule = PlushPaintRule {
        name: None,
        when: None,
        sides: None,
        set: paint.base.clone(),
    };
    let base = rule(&base_rule, &env)?;
    let mut rules = Vec::new();
    for r in &paint.rules {
        if r.sides == Some(true) {
            for side in ["L", "R"] {
                let expanded = PlushPaintRule {
                    name: r.name.clone(),
                    when: r.when.as_ref().map(|w| w.replace("{side}", side)),
                    sides: None,
                    set: r
                        .set
                        .iter()
                        .map(|(k, v)| (k.clone(), v.replace("{side}", side)))
                        .collect(),
                };
                rules.push(rule(&expanded, &env)?);
            }
        } else {
            rules.push(rule(r, &env)?);
        }
    }
    Ok(ResolvedPaint { base, lets, rules })
}

fn rule(r: &PlushPaintRule, env: &BTreeMap<String, BodyType>) -> Result<ResolvedRule, BodyError> {
    let when = r.when.as_deref().map(Expr::parse).transpose()?;
    if let Some(w) = &when {
        require(infer(w, env)?, BodyType::Bool, "a rule's `when`")?;
    }
    let mut sets = Vec::new();
    for (field, ty) in SURFACE_FIELDS {
        if let Some(source) = r.set.get(field) {
            let expr = Expr::parse(source)?;
            require(infer(&expr, env)?, ty, field)?;
            sets.push((field.to_string(), expr));
        }
    }
    if sets.len() != r.set.len() {
        let keys: Vec<&String> = r.set.keys().collect();
        return Err(BodyError::UnknownName(format!(
            "a surface field in {keys:?}"
        )));
    }
    Ok(ResolvedRule { when, sets })
}
