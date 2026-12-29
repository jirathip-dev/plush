use loom_render::{Gpu, Instance, Mat4, Vec3};
use plush_sewn::{Fabrics, Place, Sewn};
use plushspec::{PlushRigPose, SoftFrame, SoftMark, SoftMotion, SoftPlace};

use super::dents::beside;
use super::follows::cast;
use super::pressed::SECONDS;
use super::{idle, plain};

const MOST: f32 = f32::MAX;

fn turned() -> PlushRigPose {
    PlushRigPose {
        view: 40.0,
        lean: 11.0,
        ..idle()
    }
}

fn read(grain: f32, frames: Vec<SoftFrame>) -> SoftMotion {
    let own = SoftMotion {
        schema_version: 1,
        id: "far".into(),
        seconds: SECONDS,
        grain,
        frames,
    };
    let read = own.to_json();
    let read = read.and_then(|json| SoftMotion::from_json_str(&json));
    let read = read.unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(read, own);
    read
}

fn places(by: impl Fn(i32) -> [f32; 3]) -> SoftFrame {
    let all = (-9..=9).flat_map(|x| (-1..=18).flat_map(move |y| (-9..=9).map(move |z| [x, y, z])));
    let moved = all.map(|on: [i32; 3]| SoftPlace {
        on,
        by: by(on.iter().sum()),
    });
    SoftFrame {
        moved: moved.collect(),
        ..SoftFrame::default()
    }
}

fn motions() -> Vec<(&'static str, SoftMotion)> {
    let one = |on, by| SoftFrame {
        moved: vec![SoftPlace { on, by }],
        ..SoftFrame::default()
    };
    let mark = |at, radius| SoftMark {
        at,
        radius,
        pressed: 1.0,
        wet: 1.0,
    };
    let marked = SoftFrame {
        marks: vec![
            mark([MOST; 3], MOST),
            mark([0.0; 3], MOST),
            mark([-MOST, 0.5, 0.0], 0.1),
            mark([0.0, 0.5, 0.0], f32::from_bits(1)),
        ],
        ..places(|_| [MOST; 3])
    };
    let swap = |i: i32| if i % 2 == 0 { MOST } else { -MOST };
    vec![
        ("one place", read(4.0, vec![one([0; 3], [0.0, 0.0, MOST])])),
        ("a corner", read(4.0, vec![one([0; 3], [MOST; 3])])),
        ("all, with marks", read(0.1, vec![marked])),
        ("to and fro", read(0.1, vec![places(|i| [swap(i); 3])])),
        ("large", read(0.1, vec![places(|i| [swap(i) * 1e-19; 3])])),
    ]
}

fn sound(name: &str, toy: &Sewn, motion: &SoftMotion, near: bool) {
    let follower = toy.follower(motion, near);
    let gpu = Gpu::recording((64, 64));
    let mut gpu = gpu.unwrap_or_else(|e| unreachable!("{e}"));
    let shown = toy.upload(&mut gpu.device, &mut Fabrics::default());
    let patches = follower.upload(&mut gpu.device, &shown);
    let surface = toy.surface(near);
    for frame in &motion.frames {
        let bent = follower.bent(toy, frame, &turned(), &plain());
        let all = follower.vertices(toy, &bent);
        let number = |own: &[f32; 3]| own.iter().all(|x| x.is_finite());
        let wrong = all.iter();
        let wrong = wrong.filter(|own| !number(&own.at) || !number(&own.normal));
        assert_eq!(wrong.count(), 0, "{name}: vertices of {}", all.len());
        let long = |own: [f32; 3]| (Vec3::from(own).length() - 1.0).abs() < 1e-3;
        assert!(all.iter().all(|own| long(own.normal)), "{name}: normals");
        let figures = patches.figures(&shown, &bent, Instance::new(Mat4::IDENTITY, [1.0; 4]));
        let mut joints = figures.iter().flat_map(|own| &own.figure.palette);
        assert!(joints.all(Mat4::is_finite), "{name}: a joint");
        let posed = surface.touchable().bent(Mat4::IDENTITY, &all);
        let spot = surface.named(Place::Belly).zip(posed.as_ref());
        let touch = spot.and_then(|(spot, posed)| posed.at(spot));
        let touch = touch.map(|own| own.at.is_finite() && own.faces.is_finite());
        assert_eq!(touch, Some(true), "{name}: touch");
        let fibres = follower.fibres(toy, &bent, 0.002);
        let fibres = fibres.unwrap_or_else(|e| unreachable!("{name}: {e}"));
        let mut points = fibres.iter().flat_map(|own| own.points.iter().flatten());
        assert!(points.all(|x| x.is_finite()), "{name}: a fibre");
    }
}

#[test]
fn the_furthest_that_a_file_can_tell_leaves_every_vertex_joint_and_fibre_a_number() {
    let motions = motions();
    let told = beside(cast().step_by(5), |(name, toy)| {
        for (far, motion) in &motions {
            for near in [true, false] {
                sound(&format!("{name}, {far}, {near}"), &toy, motion, near);
            }
        }
    });
    assert_eq!(told.len(), 4);
}
