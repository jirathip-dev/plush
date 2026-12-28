use loom_render::{Instance, Mat4, Spot, Touchable, Vec3, Vertex};
use plush_loom::{Activity, Expression, Look, activity_pose};
use plush_sewn::{Outfit, Pattern, Place, When};
use plushspec::PlushRigPose;

use super::stage::Failed;
use super::{Shop, toys};

type Mesh = (Vec<Vertex>, Vec<u32>);

struct Thing {
    mesh: Mesh,
    colour: [f32; 3],
    meets: Vec<(Place, Vec3, Spot)>,
}

fn block(low: Vec3, high: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    let (middle, half) = ((low + high) * 0.5, (high - low) * 0.5);
    for way in [Vec3::X, Vec3::Y, Vec3::Z]
        .into_iter()
        .flat_map(|w| [w, -w])
    {
        let side = way.any_orthonormal_vector();
        let up = way.cross(side);
        let first = u32::try_from(mesh.0.len()).unwrap_or(0);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            mesh.0.push(Vertex {
                at: (middle + (way + side * x + up * y) * half).to_array(),
                normal: way.to_array(),
                uv: [x, y],
                colour: [255; 4],
            });
        }
        mesh.1
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    mesh
}

fn joined(parts: impl IntoIterator<Item = Mesh>) -> Mesh {
    parts.into_iter().fold(Mesh::default(), |mut all, part| {
        let first = u32::try_from(all.0.len()).unwrap_or(0);
        all.0.extend(part.0);
        all.1.extend(part.1.iter().map(|corner| corner + first));
        all
    })
}

fn side(block: u32, side: u32) -> Spot {
    Spot {
        triangle: block * 12 + side * 2,
        share: [0.0, 0.5],
        out: Vec3::ZERO,
    }
}

fn leaf() -> Thing {
    let blade = Vec3::new(0.14, 0.006, 0.30);
    let blade = block(-blade, blade);
    let stem = block(Vec3::new(-0.012, -2.0, 0.27), Vec3::new(0.012, 0.0, 0.29));
    Thing {
        mesh: joined([blade, stem]),
        colour: [0.16, 0.42, 0.12],
        meets: vec![(Place::RightPalm, Vec3::new(0.05, 0.09, 0.07), side(0, 3))],
    }
}

fn tool() -> Thing {
    let grip = |x: f32| {
        block(
            Vec3::new(x - 0.05, -0.024, -0.024),
            Vec3::new(x + 0.05, 0.024, 0.024),
        )
    };
    let shaft = block(Vec3::new(-0.55, -0.02, -0.02), Vec3::new(0.55, 0.02, 0.02));
    let head = block(Vec3::new(0.50, -0.16, -0.05), Vec3::new(0.60, 0.16, 0.05));
    let apart = Vec3::new(0.0, 0.05, 0.05);
    Thing {
        mesh: joined([grip(-0.20), grip(0.16), shaft, head]),
        colour: [0.45, 0.24, 0.10],
        meets: vec![
            (Place::LeftPalm, apart, side(0, 5)),
            (Place::RightPalm, apart, side(1, 5)),
        ],
    }
}

fn rough(arms: [[f32; 2]; 2], elbow: f32) -> PlushRigPose {
    PlushRigPose {
        view: 0.0,
        arm_l: arms[0],
        arm_r: arms[1],
        elbow_l: elbow,
        elbow_r: elbow,
        ..activity_pose(Activity::Idle, Expression::Neutral, 0.0)
    }
}

impl Shop {
    pub(crate) fn meets(&mut self, wants: impl Fn(&str) -> bool) -> Result<(), Failed> {
        let one = rough([[-20.0, -14.0], [-78.0, 12.0]], 12.0);
        let both = rough([[-52.0, 4.0], [-52.0, -4.0]], 24.0);
        for (word, toy, pose, thing) in [
            ("meets-leaf", "shaggy", one, leaf()),
            ("meets-tool", "robot", both, tool()),
        ] {
            let found = toys::all().into_iter().find(|(name, _)| *name == toy);
            if let Some((_, pattern)) = found.filter(|_| wants(word)) {
                self.meet(word, &pattern, &pose, &thing)?;
            }
        }
        Ok(())
    }

    fn meet(
        &mut self,
        word: &str,
        pattern: &Pattern,
        rough: &PlushRigPose,
        thing: &Thing,
    ) -> Result<(), Failed> {
        let shown = self.sew(word, pattern, &Outfit::default());
        let (tall, look) = (shown.sewn.height(), Look::default());
        let surface = shown.sewn.surface(true);
        let touchable = Touchable::mesh(&thing.mesh.0, &thing.mesh.1);
        let still = surface.touchable();
        let mesh = self.stage.gpu.mesh(&thing.mesh.0, &thing.mesh.1);
        let paint = self.stage.paint(thing.colour);
        let from = Vec3::new(1.3, 1.15, 3.6) * tall;
        let mut scene = self.stage.scene(from, Vec3::Y * 0.5 * tall, 0.40);
        for (x, seconds) in [(-0.62, 0.0), (0.62, 1.0)] {
            let place = Mat4::from_translation(Vec3::X * x * tall) * Mat4::from_rotation_y(0.35);
            let palette = shown.sewn.palette(rough, &look);
            let posed = still.pose(place, &palette).ok_or("no pose")?;
            let flat = touchable.pose(
                Mat4::from_quat(place.to_scale_rotation_translation().1),
                &[],
            );
            let flat = flat.ok_or("no pose")?;
            let mut apart = Vec3::ZERO;
            for (own, by, spot) in &thing.meets {
                let at = surface.named(own).and_then(|spot| posed.at(spot));
                let to = flat.at(*spot).ok_or("no such place")?.at;
                let own = at.ok_or("no such place")?.at + place.transform_vector3(*by);
                apart += (own - to) / f32::from(u8::try_from(thing.meets.len())?);
            }
            let there = Mat4::from_translation(apart)
                * Mat4::from_quat(place.to_scale_rotation_translation().1);
            let there_posed = touchable.pose(there, &[]).ok_or("no pose")?;
            let mut meetings = Vec::new();
            for (own, _, spot) in &thing.meets {
                let to = there_posed.at(*spot).ok_or("no such place")?.at;
                let contact = surface.contact(own).ok_or("no such place")?;
                meetings.push(contact.meets(to, When::new(1.0, 1.0, 0.4)));
            }
            let done = shown.sewn.finished(rough, &look, place, &meetings, seconds);
            for ((own, ..), met) in thing.meets.iter().zip(&done.met) {
                let [gap, amount] = [met.gap * 1e3, met.amount];
                println!(
                    "{word}: {} at {seconds} s: {gap:.3} mm off, amount {amount}",
                    own.name()
                );
            }
            let palette = shown.sewn.palette(&done.pose, &look);
            let own = Instance::new(place, [1.0; 4]);
            for figure in shown.toy.figures(&palette, own, true) {
                scene.figure(figure);
            }
            scene.draw(mesh, paint, &[Instance::new(there, [1.0; 4])]);
        }
        let path = self.out.join(format!("{word}.bmp"));
        self.stage.shoot(&scene, &path)
    }
}
