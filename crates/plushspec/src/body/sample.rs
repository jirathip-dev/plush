use super::BodyError;
use super::eval::{Env, eval};
use super::resolve::{ResolvedBody, ResolvedRule};
use super::typing::CHANNELS;
use super::value::Value;
use crate::rig::PlushRigSkeleton;
use crate::types::PlushPalette;
use std::collections::BTreeMap;

/// The host's channel values (BODY.md §3); unset floats are 0 except the scales and blush size.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyChannels {
    pub floats: BTreeMap<String, f32>,
    pub poke_at: [f32; 3],
    pub look: [f32; 2],
}

impl Default for BodyChannels {
    fn default() -> Self {
        let floats = ["head_scale", "fur_scale", "eye_scale", "blush_size"]
            .iter()
            .map(|n| ((*n).to_string(), 1.0))
            .collect();
        Self {
            floats,
            poke_at: [0.0; 3],
            look: [0.0; 2],
        }
    }
}

/// A painted surface (BODY.md §4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    pub alb: [f32; 3],
    pub spec: f32,
    pub gloss: f32,
    pub wrap: f32,
    pub sheen: f32,
    pub emit: [f32; 3],
}

impl Default for Surface {
    fn default() -> Self {
        Self {
            alb: [0.5; 3],
            spec: 0.0,
            gloss: 8.0,
            wrap: 0.0,
            sheen: 0.0,
            emit: [0.0; 3],
        }
    }
}

/// The figure at one point: distance, winning part (material index) and its surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodySample {
    pub distance: f32,
    pub part: Option<usize>,
    pub surface: Surface,
}

impl ResolvedBody {
    /// Evaluates the body at `p` (figure space) for a posed skeleton, palette and channels.
    pub fn sample(
        &self,
        p: [f32; 3],
        skeleton: &PlushRigSkeleton,
        palette: &PlushPalette,
        channels: &BodyChannels,
    ) -> Result<BodySample, BodyError> {
        let env = base_values(p, skeleton, palette, channels);
        self.sample_in(p, env, |bone| {
            skeleton.frames(bone).first().map_or(p, |f| f.local(p))
        })
    }

    pub(crate) fn sample_prop(
        &self,
        p: [f32; 3],
        time_of_day: f32,
    ) -> Result<BodySample, BodyError> {
        let mut env = Env::new();
        env.insert("p".into(), Value::V3(p));
        env.insert("time_of_day".into(), Value::F(time_of_day));
        self.sample_in(p, env, |_| p)
    }

    fn sample_in(
        &self,
        p: [f32; 3],
        mut env: Env,
        local: impl Fn(&str) -> [f32; 3],
    ) -> Result<BodySample, BodyError> {
        for s in &self.spaces {
            let here = if s.bone == "root" { p } else { local(&s.bone) };
            env.insert(s.name.clone(), Value::V3(here.map(|c| c / s.scale)));
        }
        for entry in &self.lets {
            let v = eval(&entry.expr, &env)?;
            env.insert(entry.name.clone(), v);
        }
        let mut distance: f32 = 1e9;
        let mut part = None;
        for candidate in &self.parts {
            let on = match &candidate.when {
                Some(w) => eval(w, &env)?.boolean()?,
                None => true,
            };
            if on {
                let d = eval(&candidate.d, &env)?.float()?;
                if d < distance {
                    distance = d;
                    part = Some(candidate.material);
                }
            }
        }
        let surface = match part {
            Some(index) => self.paint(index, &mut env)?,
            None => Surface::default(),
        };
        Ok(BodySample {
            distance,
            part,
            surface,
        })
    }

    fn paint(&self, index: usize, env: &mut Env) -> Result<Surface, BodyError> {
        let defaults = Surface::default();
        env.insert("alb".into(), Value::V3(defaults.alb));
        env.insert("spec".into(), Value::F(defaults.spec));
        env.insert("gloss".into(), Value::F(defaults.gloss));
        env.insert("wrap".into(), Value::F(defaults.wrap));
        env.insert("sheen".into(), Value::F(defaults.sheen));
        env.insert("emit".into(), Value::V3(defaults.emit));
        let Some(paint) = self.paints.get(index) else {
            return Ok(defaults);
        };
        for entry in &paint.lets {
            let v = eval(&entry.expr, env)?;
            env.insert(entry.name.clone(), v);
        }
        apply(&paint.base, env)?;
        for rule in &paint.rules {
            apply(rule, env)?;
        }
        let get = |n: &str| env.get(n).copied().unwrap_or(Value::F(0.0));
        Ok(Surface {
            alb: get("alb").vec3()?,
            spec: get("spec").float()?,
            gloss: get("gloss").float()?,
            wrap: get("wrap").float()?,
            sheen: get("sheen").float()?,
            emit: get("emit").vec3()?,
        })
    }
}

fn apply(rule: &ResolvedRule, env: &mut Env) -> Result<(), BodyError> {
    if let Some(w) = &rule.when {
        if !eval(w, env)?.boolean()? {
            return Ok(());
        }
    }
    for (field, expr) in &rule.sets {
        let v = eval(expr, env)?;
        env.insert(field.clone(), v);
    }
    Ok(())
}

fn base_values(
    p: [f32; 3],
    sk: &PlushRigSkeleton,
    palette: &PlushPalette,
    channels: &BodyChannels,
) -> Env {
    let mut env = Env::new();
    env.insert("p".into(), Value::V3(p));
    for (name, _) in CHANNELS {
        env.insert(
            name.into(),
            Value::F(channels.floats.get(name).copied().unwrap_or(0.0)),
        );
    }
    env.insert("poke_at".into(), Value::V3(channels.poke_at));
    env.insert("look".into(), Value::V2(channels.look));
    let elbow = sk.elbow();
    for (i, side) in ["L", "R"].iter().enumerate() {
        let pick = |v: &[[f32; 3]; 2]| v.get(i).copied().unwrap_or_default();
        env.insert(format!("arm_root_{side}"), Value::V3(pick(&sk.arm_root)));
        env.insert(format!("elbow_{side}"), Value::V3(pick(&elbow)));
        env.insert(format!("paw_{side}"), Value::V3(pick(&sk.paw)));
    }
    for (i, t) in sk.tail.iter().enumerate() {
        env.insert(format!("tail{i}"), Value::V3([t[0], t[1], t[2]]));
        env.insert(format!("tail{i}_r"), Value::F(t[3]));
    }
    for (key, c) in palette.named() {
        env.insert(format!("palette.{key}"), Value::V3(c));
    }
    env
}
