#![allow(
    clippy::print_stdout,
    reason = "the example reports each picture and its cost"
)]

mod acts;
mod cost;
mod meets;
#[path = "../../tests/sewn/outfits/mod.rs"]
mod outfits;
#[path = "../../tests/sewn/pressed.rs"]
mod pressed;
mod presses;
mod stage;
#[path = "../../tests/sewn/toys/mod.rs"]
mod toys;

use std::path::PathBuf;
use std::time::Instant;

use loom_render::{Instance, Mat4, Vec3};
use plush_loom::{Activity, Expression, Look, Reaction, Talk, activity_pose};
use plush_sewn::toy::{Stride, airborne, seated, swimming};
use plush_sewn::{Fabrics, Outfit, Pattern, Sewn, SewnMesh, Toy, pattern};
use plushspec::PlushRigPose;
use stage::{Failed, Stage};

struct Shop {
    stage: Stage,
    fabrics: Fabrics,
    out: PathBuf,
}

struct Shown {
    sewn: Sewn,
    wide: f32,
    toy: Toy,
}

fn quick(pattern: &Pattern) -> Vec<(PlushRigPose, Look, f32)> {
    let (shape, stride) = (pattern.shape(), Stride::of(pattern));
    let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let ran = |part: f32| stride.run(&base, stride.leap() * part, 1.0);
    let poses = [
        (ran(0.30), 0.9),
        (ran(0.75), 0.9),
        (ran(1.10), 0.4),
        (airborne(&shape, &base, 0.9, 1.0), 0.7),
        (airborne(&shape, &base, -0.8, 1.0), 0.3),
        (swimming(&shape, &base, [0.2, 1.0], 1.0), 0.9),
    ];
    let shown = poses.into_iter();
    shown
        .map(|(pose, turn)| (pose, Look::default(), turn))
        .collect()
}

impl Shop {
    fn sew(&mut self, name: &str, pattern: &Pattern, outfit: &Outfit) -> Shown {
        let start = Instant::now();
        let sewn = Sewn::dressed(pattern, outfit);
        let took = start.elapsed();
        for near in [true, false] {
            let meshes = sewn.meshes(near);
            let tris: usize = meshes.iter().map(SewnMesh::triangles).sum();
            let roots: usize = meshes
                .iter()
                .filter_map(|m| m.coat.as_ref())
                .map(|(_, r)| r.len())
                .sum();
            println!(
                "{name} near={near} tris={tris} fibres={roots} meshes={} bake={took:.0?}",
                meshes.len()
            );
        }
        let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        let start = Instant::now();
        let joints = sewn.palette(&pose, &Look::default()).len();
        println!("{name} joints={joints} palette={:.0?}", start.elapsed());
        let toy = sewn.upload(&mut self.stage.gpu.device, &mut self.fabrics);
        Shown {
            sewn,
            wide: head_width(pattern),
            toy,
        }
    }

    fn turns(
        &mut self,
        name: &str,
        shown: &Shown,
        pose: &PlushRigPose,
        look: &Look,
    ) -> Result<(), Failed> {
        let palette = shown.sewn.palette(pose, look);
        let tall = shown.sewn.height().max(top(&shown.sewn) / 1.12);
        let mut scene = self.stage.scene(
            Vec3::new(0.0, 0.8, 4.2) * tall,
            Vec3::new(0.0, 0.48, 0.0) * tall,
            0.34,
        );
        for (x, turn) in [(-0.78, 0.35), (0.0, 1.57), (0.78, 3.4)] {
            let place = Mat4::from_translation(Vec3::X * x * tall) * Mat4::from_rotation_y(turn);
            for figure in shown
                .toy
                .figures(&palette, Instance::new(place, [1.0; 4]), true)
            {
                scene.figure(figure);
            }
        }
        self.stage
            .shoot(&scene, &self.out.join(format!("{name}.bmp")))
    }

    fn moves(&mut self, name: &str, shown: &Shown, pattern: &Pattern) -> Result<(), Failed> {
        let shape = pattern.shape();
        let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        let stride = Stride::of(pattern);
        let face = |kind: Expression| Look {
            face: kind.face(),
            ..Look::default()
        };
        let mut wave = base.clone();
        (wave.arm_r, wave.elbow_r) = ([-160.0, 34.0], 18.0);
        let mut speech = face(Expression::Neutral);
        speech.face = Talk::Explain.face(speech.face, 0.3);
        let calm = vec![
            (
                stride.pose(&base, stride.step * 0.02, 1.0),
                face(Expression::Neutral),
                0.9,
            ),
            (
                stride.pose(&base, stride.step * 0.55, 1.0),
                face(Expression::Neutral),
                0.5,
            ),
            (seated(&shape, &base, 0.0), face(Expression::Happy), 0.6),
            (
                Reaction::Knockdown.sample(&shape, &base, 1.0),
                face(Expression::Strain),
                0.8,
            ),
            (wave, face(Expression::Happy), 0.2),
            (Talk::Explain.sample(&base, 0.3), speech, -0.3),
        ];
        let shots = if name.ends_with("quick") {
            quick(pattern)
        } else {
            calm
        };
        let tall = shown.sewn.height();
        let mut scene = self.stage.scene(
            Vec3::new(0.0, 3.2, 7.2) * tall,
            Vec3::new(0.0, 0.42, 0.0) * tall,
            0.31,
        );
        for (i, (pose, look, turn)) in shots.iter().enumerate() {
            let (column, row) = (u8::try_from(i % 3)?, u8::try_from(i / 3)?);
            let x = ((f32::from(column) - 1.0) * (1.40 - 0.28 * f32::from(row))
                + (f32::from(row) - 0.5) * 0.5)
                * tall;
            let z = (f32::from(row) - 0.6) * 1.7 * tall;
            let palette = shown.sewn.palette(pose, look);
            let place = Mat4::from_translation(Vec3::new(x, 0.0, z)) * Mat4::from_rotation_y(*turn);
            for figure in shown
                .toy
                .figures(&palette, Instance::new(place, [1.0; 4]), true)
            {
                scene.figure(figure);
            }
        }
        self.stage
            .shoot(&scene, &self.out.join(format!("{name}.bmp")))
    }

    fn group(&mut self, name: &str) -> Result<(), Failed> {
        let mut cast = Vec::new();
        for (i, (_, pattern)) in toys::all().into_iter().enumerate() {
            let outfits = outfits::all();
            for step in [0, 2] {
                let wears = outfits.get((i + step) % outfits.len());
                let outfit = wears.map_or_default(|(_, outfit)| outfit.clone());
                let toy = self.sew(name, &pattern, &outfit);
                cast.push((toy, Stride::of(&pattern)));
            }
        }
        let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        for (word, near, from, fov) in [
            ("near", true, Vec3::new(0.0, 5.2, 11.0), 0.42),
            ("far", false, Vec3::new(0.0, 5.2, 11.0), 0.42),
            ("table", false, Vec3::new(0.0, 14.0, 17.0), 0.42),
        ] {
            let mut scene = self.stage.scene(from, Vec3::Y * 0.5, fov);
            for (i, (shown, stride)) in cast.iter().enumerate() {
                let (column, row) = (u8::try_from(i % 6)?, u8::try_from(i / 6)?);
                let (x, z) = (f32::from(column) - 2.5, f32::from(row) - 0.5);
                let pose = match i % 3 {
                    0 => stride.pose(&base, stride.step * 0.3 * f32::from(column), 1.0),
                    1 => Talk::Explain.sample(&base, 0.3),
                    _ => base.clone(),
                };
                let palette = if near {
                    shown.sewn.palette(&pose, &Look::default())
                } else {
                    shown.sewn.far_palette(&pose, &Look::default())
                };
                let place = Vec3::new(x * 1.15 + z * 0.5, 0.0, z * 2.0);
                let place = Mat4::from_translation(place) * Mat4::from_rotation_y(-x * 0.16);
                for figure in shown
                    .toy
                    .figures(&palette, Instance::new(place, [1.0; 4]), near)
                {
                    scene.figure(figure);
                }
            }
            let path = self.out.join(format!("{name}-{word}.bmp"));
            self.stage.shoot(&scene, &path)?;
        }
        Ok(())
    }

    fn faces(&mut self, name: &str, shown: &Shown) -> Result<(), Failed> {
        let kinds = [Expression::Neutral, Expression::Happy, Expression::Focused];
        let tall = shown.sewn.height();
        let wide = shown.wide / tall;
        let middle = Vec3::Y * shown.sewn.eye_height();
        let mut scene = self.stage.scene(
            middle + Vec3::new(0.0, 0.05, 2.75) * tall,
            middle - Vec3::Y * 0.04 * tall,
            0.82 * wide.max(0.25),
        );
        for (x, kind) in [-0.58_f32, 0.0, 0.58].into_iter().zip(kinds) {
            let mut pose = plush_loom::portrait_pose(kind);
            pose.view = 0.0;
            let look = Look {
                face: kind.face(),
                ..Look::default()
            };
            let palette = shown.sewn.palette(&pose, &look);
            let place = Mat4::from_translation(Vec3::X * x * 2.1 * wide * tall)
                * Mat4::from_rotation_y(0.22 - x * 0.35);
            for figure in shown
                .toy
                .figures(&palette, Instance::new(place, [1.0; 4]), true)
            {
                scene.figure(figure);
            }
        }
        self.stage
            .shoot(&scene, &self.out.join(format!("{name}.bmp")))
    }
}

fn top(sewn: &Sewn) -> f32 {
    let meshes = sewn.meshes(true);
    let ends = meshes.iter().flat_map(|m| &m.vertices).map(|v| v.at[1]);
    ends.fold(0.0, f32::max)
}

fn head_width(pattern: &Pattern) -> f32 {
    let head = pattern
        .pieces
        .iter()
        .find(|piece| piece.bone == pattern::Bone::Head);
    match head.map(|piece| piece.form) {
        Some(pattern::Form::Ball(size) | pattern::Form::Block { size, .. }) => size.x,
        _ => 0.6,
    }
}

fn main() -> Result<(), Failed> {
    let asked: Vec<String> = std::env::args().skip(1).collect();
    let wants = |word: &str| asked.is_empty() || asked.iter().any(|a| word.contains(a.as_str()));
    let out = PathBuf::from(std::env::var("SEWN_OUT").unwrap_or_else(|_| ".".into()));
    let stage = Stage::new((1500, 900))?;
    let fabrics = Fabrics::default();
    let mut shop = Shop {
        stage,
        fabrics,
        out,
    };
    let mut still = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    still.head = [0.0; 3];
    for (name, pattern) in toys::all() {
        let word = format!("{name}-bare");
        if wants(&word) {
            let shown = shop.sew(name, &pattern, &Outfit::default());
            shop.turns(&word, &shown, &still, &Look::default())?;
        }
        let word = format!("{name}-bare-moves");
        if wants(&word) {
            let shown = shop.sew(name, &pattern, &Outfit::default());
            shop.moves(&word, &shown, &pattern)?;
        }
        let word = format!("{name}-quick");
        if wants(&word) {
            let farmer = outfits::all().pop().map_or_default(|(_, outfit)| outfit);
            let shown = shop.sew(name, &pattern, &farmer);
            shop.moves(&word, &shown, &pattern)?;
        }
        let word = format!("{name}-face");
        if wants(&word) {
            let shown = shop.sew(name, &pattern, &Outfit::default());
            shop.faces(&word, &shown)?;
        }
        let word = format!("{name}-acts");
        if wants(&word) {
            shop.acts(&word, &pattern)?;
        }
        for (wears, outfit) in outfits::all() {
            let word = format!("{name}-{wears}-moves");
            if wants(&word) {
                let shown = shop.sew(&word, &pattern, &outfit);
                shop.moves(&word, &shown, &pattern)?;
            }
            let word = format!("{name}-{wears}");
            if wants(&word) {
                let shown = shop.sew(&word, &pattern, &outfit);
                shop.turns(&word, &shown, &still, &Look::default())?;
            }
        }
    }
    shop.meets(wants)?;
    shop.presses(wants)?;
    if wants("group") {
        shop.group("group")?;
    }
    if asked.iter().any(|word| word == "cost") {
        cost::costs(&mut shop.stage, &mut shop.fabrics)?;
    }
    Ok(())
}
