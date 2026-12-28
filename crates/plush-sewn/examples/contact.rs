#![allow(clippy::print_stdout, reason = "the example reports each distance")]

#[path = "../tests/sewn/toys/mod.rs"]
mod toys;

use loom_render::{Level, Mat4, Posed, Spot, Touchable, Vec3, touch};
use plush_loom::{Activity, Expression, Look, activity_pose};
use plush_sewn::pattern::Bone;
use plush_sewn::toy::seated;
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Place, Probe, Sewn, Surface};
use plushspec::PlushRigPose;

type Failed = Box<dyn std::error::Error>;

const FRAME: f32 = 1.0 / 24.0;
const FRAMES: u8 = 16;
const REACH: f32 = 2.0;
const TOUCHING: f32 = 1e-4;

struct Actor {
    patch: Touchable,
    place: Spot,
    palette: Vec<Mat4>,
}

impl Actor {
    fn new(toy: &Sewn, surface: &Surface, name: &str, pose: &PlushRigPose) -> Result<Self, Failed> {
        let patch = surface.around(name, 0.08 * toy.height());
        Ok(Self {
            patch: patch.ok_or("this toy has no such place")?,
            place: surface.named(name).ok_or("this toy has no such place")?,
            palette: toy.palette(pose, &Look::default()),
        })
    }

    fn at(&self, place: Mat4) -> Result<(Posed, Vec3), Failed> {
        let posed = self.patch.pose(place, &self.palette).ok_or("no pose")?;
        let spot = posed.at(self.place).ok_or("no such place")?;
        Ok((posed, spot.at))
    }
}

fn apart(seconds: f32) -> f32 {
    let from_rest = (seconds - 0.33).abs() - 0.08;
    from_rest.max(0.0) * 0.6
}

fn act(title: &str, one: &Actor, other: &Actor) -> Result<(), Failed> {
    println!("{title}\n  frame  places    skin  fibres");
    let there = Mat4::from_rotation_y(std::f32::consts::PI);
    let (still, to) = other.at(there)?;
    let (_, from) = one.at(Mat4::IDENTITY)?;
    let sample = |seconds: f32| -> Result<[f32; 3], Failed> {
        let step = to - from - Vec3::Z * apart(seconds);
        let (moving, at) = one.at(Mat4::from_translation(step))?;
        let met = touch(&moving, &still, REACH, Level::Exact).ok_or("out of reach")?;
        let skin = met.skin.gap;
        Ok([
            at.distance(to),
            skin,
            met.tips.map_or(skin, |tips| tips.gap),
        ])
    };
    let mut before: Option<[f32; 3]> = None;
    for frame in 0..FRAMES {
        let now = f32::from(frame) * FRAME;
        let gaps = sample(now)?;
        let [places, skin, fibres] = gaps.map(|gap| gap * 1e3);
        println!("  {frame:>5} {places:4.0} mm {skin:4.0} mm {fibres:4.0} mm");
        if let Some(before) = before
            && before[2] > TOUCHING
            && gaps[2] <= TOUCHING
        {
            let (mut open, mut shut) = (now - FRAME, now);
            for _ in 0..8 {
                let middle = f32::midpoint(open, shut);
                if sample(middle)?[2] > TOUCHING {
                    open = middle;
                } else {
                    shut = middle;
                }
            }
            let speed = (before[0] - gaps[0]) / FRAME;
            println!("        sound at {shut:.3} s, met at {speed:.2} m/s");
        }
        before = Some(gaps);
    }
    Ok(())
}

fn named(wanted: &str) -> Result<Pattern, Failed> {
    let found = toys::all().into_iter().find(|(name, _)| *name == wanted);
    Ok(found.ok_or("no such toy")?.1)
}

fn main() -> Result<(), Failed> {
    let (standing, sitting) = (named("shaggy")?, named("person")?);
    let boots = Garment::boots(Fabric::LEATHER.dyed([0.3, 0.2, 0.1]));
    let one = Sewn::new(&standing);
    let friend = Sewn::dressed(&sitting, &Outfit::default().with(boots));
    let toe = Probe::new(Bone::Foot, Vec3::ZERO, Vec3::Z);
    let own = one.surface(true).marked("right toe", toe);
    let theirs = friend.surface(true);
    let idle = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let seat = seated(&sitting.shape(), &idle, 0.0);
    act(
        "nose to nose",
        &Actor::new(&one, &own, Place::Nose.name(), &idle)?,
        &Actor::new(&friend, &theirs, Place::Nose.name(), &seat)?,
    )?;
    act(
        "a soft toe to the sole of a boot",
        &Actor::new(&one, &own, "right toe", &idle)?,
        &Actor::new(&friend, &theirs, Place::LeftSole.name(), &seat)?,
    )
}
