use super::load_neutral_plush;
use plushspec::body::{hash1, hash3};
use plushspec::walk::{Feet, Level, Walk, Walker};
use plushspec::{
    GaitPose, LightingInput, PlushGait, PlushPrimitive, PlushRigPose, PrimitiveKind, Vec3,
    evaluate_plush_lighting, evaluate_primitive, sample_gait, sd_capsule, sd_cylinder,
    sd_ellipsoid, sd_round_box, sd_round_cone, sd_sphere,
};

const ORIGIN: Vec3 = Vec3::new(0.0, 0.0, 0.0);

fn grid(lo: i8, hi: i8, step: f32) -> Vec<f32> {
    (lo..=hi).map(|n| f32::from(n) * step).collect()
}

fn points(lo: i8, hi: i8, step: f32) -> Vec<Vec3> {
    let g = grid(lo, hi, step);
    g.iter()
        .flat_map(|&x| g.iter().map(move |&y| (x, y)))
        .flat_map(|(x, y)| g.iter().map(move |&z| Vec3::new(x, y, z)))
        .collect()
}

fn mirrors(p: Vec3) -> [Vec3; 3] {
    [
        Vec3::new(-p.x, p.y, p.z),
        Vec3::new(p.x, -p.y, p.z),
        Vec3::new(p.x, p.y, -p.z),
    ]
}

fn same(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.0
}

#[test]
fn ellipsoid_side_and_mirror_on_the_grid() {
    for radii in points(1, 4, 0.25) {
        assert!(same(sd_ellipsoid(ORIGIN, radii), 0.0));
        for p in points(-4, 4, 0.25) {
            let d = sd_ellipsoid(p, radii);
            let q = Vec3::new(p.x / radii.x, p.y / radii.y, p.z / radii.z);
            let side = q.dot(q);
            assert!(d.is_finite(), "{p:?} {radii:?}");
            assert!(side < 1.0 + 1e-5 || d > 0.0, "{p:?} {radii:?} {d}");
            assert!(side > 1.0 - 1e-5 || d <= 0.0, "{p:?} {radii:?} {d}");
            for m in mirrors(p) {
                assert!(same(sd_ellipsoid(m, radii), d), "{p:?} {radii:?}");
            }
        }
    }
}

#[test]
fn round_cone_ends_bound_and_swap_on_the_grid() {
    for len in grid(3, 8, 0.25) {
        let b = Vec3::new(0.0, len, 0.0);
        for r1 in grid(0, 2, 0.25) {
            for r2 in grid(0, 2, 0.25) {
                assert!(same(sd_round_cone(ORIGIN, ORIGIN, b, r1, r2), -r1));
                assert!((sd_round_cone(b, ORIGIN, b, r1, r2) + r2).abs() <= 1e-5);
                for p in points(-4, 4, 0.25) {
                    let d = sd_round_cone(p, ORIGIN, b, r1, r2);
                    let swapped = sd_round_cone(p, b, ORIGIN, r2, r1);
                    let at = format!("{len} {r1} {r2} {p:?} {d} {swapped}");
                    assert!(d.is_finite() && d >= -r1.max(r2) - 1e-5, "{at}");
                    assert!((d - swapped).abs() <= 1e-4, "{at}");
                    let capsule = sd_capsule(p, ORIGIN, b, r1);
                    assert!(!same(r1, r2) || (d - capsule).abs() <= 1e-4, "{at}");
                }
            }
        }
    }
}

#[test]
fn cylinder_bound_center_and_mirror_on_the_grid() {
    for r in grid(1, 4, 0.25) {
        for h in grid(1, 4, 0.25) {
            let deepest = -r.min(h);
            assert!(same(sd_cylinder(ORIGIN, r, h), deepest));
            for p in points(-4, 4, 0.25) {
                let d = sd_cylinder(p, r, h);
                assert!(d.is_finite() && d >= deepest, "{p:?} {r} {h} {d}");
                for m in mirrors(p) {
                    assert!(same(sd_cylinder(m, r, h), d), "{p:?} {r} {h}");
                }
            }
        }
    }
}

fn primitive(kind: PrimitiveKind) -> PlushPrimitive {
    PlushPrimitive {
        id: String::new(),
        kind,
        center: Some([0.25, -0.5, 0.75]),
        radii: Some([0.5, 0.75, 1.0]),
        half_extents: Some([0.75, 1.0, 0.5]),
        a: Some([0.0, -0.5, 0.25]),
        b: Some([0.25, 1.0, 0.0]),
        r: Some(0.25),
        r1: Some(0.5),
        r2: Some(0.125),
        h: Some(0.625),
        smin_k: 0.0,
        material: String::new(),
    }
}

#[test]
fn evaluate_primitive_is_the_kernel_of_its_kind_on_the_grid() {
    let center = Vec3::new(0.25, -0.5, 0.75);
    let (a, b) = (Vec3::new(0.0, -0.5, 0.25), Vec3::new(0.25, 1.0, 0.0));
    for p in points(-4, 4, 0.25) {
        let q = p - center;
        let wants = [
            (PrimitiveKind::Sphere, sd_sphere(q, 0.25)),
            (
                PrimitiveKind::Ellipsoid,
                sd_ellipsoid(q, Vec3::new(0.5, 0.75, 1.0)),
            ),
            (
                PrimitiveKind::RoundBox,
                sd_round_box(q, Vec3::new(0.75, 1.0, 0.5), 0.25),
            ),
            (PrimitiveKind::Capsule, sd_capsule(p, a, b, 0.25)),
            (PrimitiveKind::RoundCone, sd_round_cone(p, a, b, 0.5, 0.125)),
            (PrimitiveKind::Cylinder, sd_cylinder(q, 0.25, 0.625)),
        ];
        for (kind, want) in wants {
            let got = evaluate_primitive(&primitive(kind), p);
            assert!(same(got, want), "{kind:?} {p:?}: {got} {want}");
        }
    }
}

#[test]
fn lighting_srgb_stays_in_the_unit_interval_on_a_sample() {
    let dirs = points(-1, 1, 1.0);
    for normal in &dirs {
        for light_dir in &dirs {
            for (level, share) in [(0.0, 0.0), (0.5, 0.25), (1.0, 1.0), (4.0, 0.5)] {
                let color = Vec3::new(level, level * 0.5, level * 2.0);
                let lit = evaluate_plush_lighting(&LightingInput {
                    normal: *normal,
                    light_dir: *light_dir,
                    view_dir: Vec3::new(0.0, 0.0, 1.0),
                    albedo_linear: Vec3::new(share, 1.0 - share, 1.0),
                    key_color: color,
                    ambient_color: color,
                    rim_color: color,
                    wrap: share,
                    rim_strength: level,
                    fuzz: share,
                    ao: 1.0 - share,
                });
                for c in <[f32; 3]>::from(lit.srgb) {
                    assert!((0.0..=1.0).contains(&c), "{normal:?} {light_dir:?} {c}");
                }
            }
        }
    }
}

#[test]
fn a_surface_facing_the_viewer_has_a_finite_color_and_no_rim() {
    for facing in points(-8, 8, 0.25) {
        if facing == ORIGIN {
            continue;
        }
        let rim_lit = |rim_strength: f32| {
            evaluate_plush_lighting(&LightingInput {
                normal: facing,
                light_dir: Vec3::new(0.0, 1.0, 0.0),
                view_dir: facing,
                albedo_linear: Vec3::new(0.5, 0.5, 0.5),
                key_color: Vec3::new(1.0, 1.0, 1.0),
                ambient_color: Vec3::new(0.25, 0.25, 0.25),
                rim_color: Vec3::new(1.0, 1.0, 1.0),
                wrap: 0.5,
                rim_strength,
                fuzz: 0.0,
                ao: 1.0,
            })
        };
        let (lit, plain) = (rim_lit(1.0), rim_lit(0.0));
        let rim = (lit.linear.x - plain.linear.x).abs();
        assert!(rim <= 1e-6, "{facing:?}: {lit:?}");
        assert!((0.0..=1.0).contains(&lit.srgb.x), "{facing:?}: {lit:?}");
    }
}

#[test]
fn hashes_stay_in_the_half_open_unit_interval() {
    let large = [-1e6_f32, -4096.5, 4096.5, 1e6];
    let axis: Vec<f32> = grid(-16, 16, 0.375).into_iter().chain(large).collect();
    for &x in &axis {
        for &y in &axis {
            for &z in &axis {
                let h = hash3([x, y, z]);
                for v in [hash1([x, y, z]), h[0], h[1], h[2]] {
                    assert!((0.0..1.0).contains(&v), "{x} {y} {z}: {v}");
                }
            }
        }
    }
}

fn channels(g: &GaitPose) -> [f32; 10] {
    [
        g.foot_l_z,
        g.foot_r_z,
        g.foot_l_y,
        g.foot_r_y,
        g.pelvis_y_offset,
        g.torso_roll,
        g.arm_l_swing,
        g.arm_r_swing,
        g.ear_bounce,
        g.tail_yaw,
    ]
}

#[test]
fn gait_rests_mirrors_and_stays_bounded_on_a_sample() {
    let gait = PlushGait {
        stride_length: 0.25,
        step_height: 0.125,
        hop_bias: 0.375,
        body_bob: 0.0625,
        arm_swing: 0.5,
        ear_bounce: 0.75,
        tail_sway: 0.875,
        pace: 0.62,
    };
    let limits = [
        0.25, 0.25, 0.125, 0.125, 0.0625, 0.085, 0.5, 0.5, 0.75, 0.875,
    ];
    for phase in grid(-64, 64, 0.125) {
        for speed in grid(-2, 10, 0.125) {
            let g = sample_gait(&gait, phase, speed);
            for (c, limit) in channels(&g).into_iter().zip(limits) {
                assert!(c.abs() <= limit + 1e-6, "{phase} {speed}: {g:?}");
                assert!(speed > 0.0 || same(c, 0.0), "{phase} {speed}: {g:?}");
            }
            assert!(same(g.foot_l_z, -g.foot_r_z) && same(g.arm_l_swing, -g.arm_r_swing));
            assert!(g.foot_l_y >= 0.0 && g.foot_r_y >= 0.0);
            assert!(
                same(g.foot_l_y.min(g.foot_r_y), 0.0),
                "{phase} {speed}: {g:?}"
            );
        }
    }
}

#[test]
fn a_walk_on_level_ground_never_lifts_the_figure() -> Result<(), Box<dyn std::error::Error>> {
    let plush = load_neutral_plush()?;
    for height in [-0.5, 0.0, 0.25] {
        for y in [-0.25, 0.0, 0.25] {
            let pose = PlushRigPose {
                y,
                ..PlushRigPose::default()
            };
            let walk = Walk {
                towards: Some([0.4, 1.5]),
                pose: &pose,
                feet: Feet::Placed,
            };
            let mut walker = Walker::new(&plush, [0.0, 0.0], 0.0);
            for step in 0..240 {
                let stance = walker.step(1.0 / 60.0, &walk, &Level(height));
                let at = stance.place.world.origin[1];
                assert!(at <= height, "{height} {y} step {step}: {at}");
            }
        }
    }
    Ok(())
}
