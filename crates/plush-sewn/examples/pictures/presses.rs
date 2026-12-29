use loom_render::{Instance, Mat4, Vec3, Vertex};
use plush_loom::{Activity, Expression, Look, activity_pose};
use plush_sewn::{Outfit, Pattern, Place};

use super::pressed::{Press, SECONDS, film, named};
use super::stage::Failed;
use super::{Shop, toys};

const PRESSED: [(&str, &str, Place, f32); 4] = [
    ("presses-belly", "shaggy", Place::Belly, 0.5),
    ("presses-nose", "velvet", Place::Nose, 0.9),
    ("presses-cheek", "knitted", Place::RightCheek, -0.2),
    ("presses-sole", "winged", Place::LeftSole, 0.3),
];
const FRAMES: u16 = 72;
const SHOWN: [(u16, bool); 4] = [(23, true), (23, false), (36, true), (71, true)];

fn way(seconds: f32) -> f32 {
    (1.0 - (seconds - 1.0).abs() * 2.4).max(-1.0) * 1.2
}

fn ball(radius: f32) -> (Vec<Vertex>, Vec<u32>) {
    let mut mesh = (Vec::new(), Vec::new());
    let (rings, sides) = (24_u16, 48_u16);
    for ring in 0..=rings {
        for side in 0..=sides {
            let down = f32::from(ring) / f32::from(rings) * std::f32::consts::PI;
            let round = f32::from(side) / f32::from(sides) * std::f32::consts::TAU;
            let out = Vec3::new(
                down.sin() * round.cos(),
                down.cos(),
                -down.sin() * round.sin(),
            );
            mesh.0.push(Vertex {
                at: (out * radius).to_array(),
                normal: out.to_array(),
                uv: [0.0; 2],
                colour: [255; 4],
            });
            if ring < rings && side < sides {
                let (row, own) = (u32::from(sides) + 1, u32::from(ring));
                let here = own * row + u32::from(side);
                mesh.1.extend([
                    here,
                    here + row,
                    here + 1,
                    here + 1,
                    here + row,
                    here + row + 1,
                ]);
            }
        }
    }
    mesh
}

impl Shop {
    pub(crate) fn presses(&mut self, wants: impl Fn(&str) -> bool) -> Result<(), Failed> {
        for (word, toy, place, turn) in PRESSED {
            let found = toys::all().into_iter().find(|(name, _)| *name == toy);
            if let Some((_, pattern)) = found.filter(|_| wants(word)) {
                self.press(word, &pattern, place, turn)?;
            }
        }
        Ok(())
    }

    fn press(
        &mut self,
        word: &str,
        pattern: &Pattern,
        place: Place,
        turn: f32,
    ) -> Result<(), Failed> {
        let shown = self.sew(word, pattern, &Outfit::default());
        let tall = shown.sewn.height();
        let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        let look = Look::default();
        let press = Press {
            place,
            ball: 0.055,
            deep: 0.055,
        };
        let motion = film(&shown.sewn, |_| pose.clone(), press, FRAMES, way);
        let follower = shown.sewn.follower(&motion, true);
        let patches = follower.upload(&mut self.stage.gpu.device, &shown.toy);
        let palette = shown.sewn.palette(&pose, &look);
        let (rest, out) = named(&shown.sewn, place);
        let [at, away] = [rest, rest + out * 0.1 * tall];
        let [at, away] = [at, away].map(|at| shown.sewn.carried(&palette, at));
        let out = (away - at).normalize();
        let (vertices, indices) = ball(press.ball * tall);
        let mesh = self.stage.gpu.mesh(&vertices, &indices);
        let paint = self.stage.paint([0.10, 0.16, 0.30]);
        let aside = Mat4::from_rotation_y(turn).transform_vector3(out);
        let middle = Vec3::Y * at.y;
        let from = middle + Vec3::new(0.0, 0.35 + aside.y.min(0.0), 2.9) * tall;
        let mut scene = self.stage.scene(from, middle, 0.47);
        for (x, (frame, ball)) in [-0.75, -0.25, 0.25, 0.75].into_iter().zip(SHOWN) {
            let own = motion.frames.get(usize::from(frame)).ok_or("no frame")?;
            let centre = Mat4::from_rotation_y(turn).transform_point3(at.with_y(0.0));
            let there = Vec3::X * x * tall * 1.15 - centre;
            let stand = Mat4::from_translation(there) * Mat4::from_rotation_y(turn);
            let bent = follower.bent(&shown.sewn, own, &pose, &look);
            for figure in patches.figures(&shown.toy, &bent, Instance::new(stand, [1.0; 4])) {
                scene.figure(figure);
            }
            let deep = way(f32::from(frame + 1) * SECONDS);
            if ball && deep > 0.0 {
                let to = at + out * (press.ball - deep * press.deep) * tall;
                let to = stand * Mat4::from_translation(to);
                scene.draw(mesh, paint, &[Instance::new(to, [1.0; 4])]);
            }
        }
        let path = self.out.join(format!("{word}.bmp"));
        self.stage.shoot(&scene, &path)?;
        patches.free(&mut self.stage.gpu.device);
        Ok(())
    }
}
