use std::path::Path;

use loom_render::{
    ContactShadows, EnvironmentLight, Eye, Gpu, Instance, Light, LightBounce, Look, Mat4, Material,
    MaterialId, MeshId, Scene, SmoothEdges, Stylised, Vec3, Vertex,
};

pub struct Stage {
    pub gpu: Gpu,
    size: (u16, u16),
    ground: MeshId,
    paper: MaterialId,
}

pub type Failed = Box<dyn std::error::Error>;

fn perspective(fov: f32, aspect: f32) -> Mat4 {
    let (near, far) = (0.05, 60.0);
    let tall = 1.0 / (fov * 0.5).tan();
    let deep = far / (near - far);
    Mat4::from_cols_array(&[
        tall / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        tall,
        0.0,
        0.0,
        0.0,
        0.0,
        deep,
        -1.0,
        0.0,
        0.0,
        deep * near,
        0.0,
    ])
}

fn looking(from: Vec3, to: Vec3) -> Mat4 {
    let back = (from - to).normalize();
    let right = Vec3::Y.cross(back).normalize();
    let up = back.cross(right);
    Mat4::from_cols(
        right.extend(0.0),
        up.extend(0.0),
        back.extend(0.0),
        from.extend(1.0),
    )
    .inverse()
}

fn painted(gpu: &mut Gpu, colour: [f32; 3]) -> MaterialId {
    let fibre = gpu.texture(&[128, 128, 255, 255], (1, 1));
    gpu.material(&Material {
        colour,
        sheen: [0.0; 3],
        roughness: 0.95,
        fuzz: 0.5,
        fibre,
        stylised: Stylised::default(),
    })
}

impl Stage {
    pub(crate) fn paint(&mut self, colour: [f32; 3]) -> MaterialId {
        painted(&mut self.gpu, colour)
    }

    pub fn new(size: (u16, u16)) -> Result<Self, Failed> {
        let mut gpu = Gpu::offscreen((size.0.into(), size.1.into()))?;
        (gpu.modules.exposure.min, gpu.modules.exposure.max) = (1.0, 1.0);
        let paper = painted(&mut gpu, [0.62, 0.55, 0.45]);
        let corner = |x: f32, z: f32| Vertex {
            at: [x, 0.0, z],
            normal: [0.0, 1.0, 0.0],
            uv: [x, z],
            colour: [255; 4],
        };
        let far = 30.0;
        let ground = gpu.mesh(
            &[
                corner(-far, -far),
                corner(far, -far),
                corner(far, far),
                corner(-far, far),
            ],
            &[0, 3, 2, 0, 2, 1],
        );
        Ok(Self {
            gpu,
            size,
            ground,
            paper,
        })
    }

    pub(crate) fn scene(&self, from: Vec3, to: Vec3, fov: f32) -> Scene {
        let eye = Eye {
            view: looking(from, to),
            proj: perspective(fov, f32::from(self.size.0) / f32::from(self.size.1)),
        };
        let light = Light {
            towards: Vec3::new(-0.55, 0.85, 0.75),
            colour: [3.1, 2.85, 2.45],
        };
        let mut scene =
            Scene::new(eye, light, [0.62, 0.60, 0.56], [0.30, 0.29, 0.30]).with_shadow_range(14.0);
        scene.draw(
            self.ground,
            self.paper,
            &[Instance::new(Mat4::IDENTITY, [1.0; 4])],
        );
        scene.look(Look {
            environment: Some(EnvironmentLight::default()),
            contact: Some(ContactShadows { length: 0.12 }),
            bounce: Some(LightBounce::default()),
            soft_occlusion: true,
            edges: Some(SmoothEdges::default()),
            ..Look::default()
        });
        scene
    }

    pub(crate) fn shoot(&mut self, scene: &Scene, path: &Path) -> Result<(), Failed> {
        for _ in 0..24 {
            self.gpu.render(scene)?;
        }
        let stats = self.gpu.render(scene)?;
        println!(
            "{} triangles={} gpu={:.1}ms",
            path.display(),
            stats.triangles,
            stats.gpu_ms
        );
        let image = self.gpu.pixels()?;
        let (wide, tall) = (u32::from(self.size.0), u32::from(self.size.1));
        let mut out = b"BM".to_vec();
        let long = 54 + wide * tall * 4;
        for word in [long, 0, 54, 40, wide, tall] {
            out.extend(word.to_le_bytes());
        }
        out.extend([1, 0, 32, 0]);
        out.extend([0_u8; 24]);
        let row = usize::from(self.size.0) * 4;
        for line in image.chunks(row).rev() {
            for pixel in line.chunks(4) {
                if let [r, g, b, _] = pixel {
                    out.extend([*b, *g, *r, 255]);
                }
            }
        }
        std::fs::write(path, out)?;
        Ok(())
    }
}
