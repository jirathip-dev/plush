use std::ops::RangeInclusive;

use loom_render::Vec3;
use plush_sewn::{Place, Sewn};
use plushspec::{PlushRigPose, SoftFrame, SoftMotion};

use super::dents::beside;
use super::idle;
use super::pressed::{Press, SECONDS, STEPS, film, named};
use crate::toys;

const PRESS: Press = Press {
    place: Place::Belly,
    ball: 0.055,
    deep: 0.045,
};
const FRAMES: u16 = 5;
const FIRST: u16 = 13;

fn still(_: f32) -> PlushRigPose {
    idle()
}

fn turning(seconds: f32) -> PlushRigPose {
    PlushRigPose {
        view: seconds * 400.0,
        ..idle()
    }
}

fn jabbed(
    toy: &Sewn,
    pose: impl Fn(f32) -> PlushRigPose,
    press: Press,
    steps: RangeInclusive<u16>,
) -> SoftMotion {
    let step = SECONDS / f32::from(STEPS);
    let from = (f32::from(*steps.start()) - 0.5) * step;
    let to = (f32::from(*steps.end()) + 0.5) * step;
    let way = |t: f32| if (from..to).contains(&t) { 1.0 } else { -1.0 };
    film(toy, pose, press, FRAMES, way)
}

fn frame_of(step: u16) -> usize {
    usize::from((step - 1) / u16::from(STEPS))
}

fn strongest(frame: &SoftFrame) -> Option<Vec3> {
    let marks = frame.marks.iter();
    let most = marks.max_by(|a, b| a.pressed.total_cmp(&b.pressed))?;
    Some(most.at.into())
}

fn marked(motion: &SoftMotion, steps: &RangeInclusive<u16>, told: &str) -> Vec3 {
    let (first, last) = (frame_of(*steps.start()), frame_of(*steps.end()));
    for (i, frame) in motion.frames.iter().enumerate() {
        let most = frame.marks.iter().map(|mark| mark.pressed);
        let most = most.fold(0.0, f32::max);
        if i < first {
            assert!(frame.is_still(), "{told}: frame {i} before the touch");
        } else if i >= last {
            assert!(most > 0.2, "{told}: frame {i} has {most} of a mark");
        }
        let dented = !frame.moved.is_empty();
        assert!(!dented || most > 0.0, "{told}: frame {i} dented, no mark");
    }
    assert!(motion.frames.iter().any(|frame| !frame.moved.is_empty()));
    let own = motion.frames.get(last).and_then(strongest);
    own.unwrap_or_else(|| unreachable!("{told}: no mark"))
}

#[test]
fn a_touch_that_ends_before_its_frame_does_still_marks_the_fibres() {
    let toy = Sewn::new(&toys::all().remove(0).1);
    let (at, _) = named(&toy, Place::Belly);
    let last = FIRST + u16::from(STEPS) - 1;
    let one = (FIRST..=last).map(|step| step..=step);
    let more = [
        FIRST..=last - 1,
        FIRST + 1..=last - 1,
        FIRST..=last,
        last..=last + 1,
        last - 1..=last + 3,
    ];
    let told = beside(one.chain(more), |steps| {
        let told = format!("{steps:?}");
        let calm = marked(&jabbed(&toy, still, PRESS, steps.clone()), &steps, &told);
        assert!(calm.distance(at) < 0.06 * toy.height(), "{told}: {calm}");
        let told = format!("{steps:?}, turning");
        let own = marked(&jabbed(&toy, turning, PRESS, steps.clone()), &steps, &told);
        let off = own.distance(calm) / toy.height();
        assert!(off < 0.01, "{told}: {off} from where it is held still");
    });
    assert_eq!(told.len(), 9);
}

#[test]
fn a_short_touch_marks_the_fibres_with_a_thin_ball_and_a_wide_one() {
    let toy = Sewn::new(&toys::all().remove(0).1);
    for (ball, deep) in [(0.03, 0.025), (0.11, 0.045)] {
        let press = Press {
            ball,
            deep,
            ..PRESS
        };
        let steps = FIRST..=FIRST;
        let told = format!("a ball of {ball}");
        marked(&jabbed(&toy, still, press, steps.clone()), &steps, &told);
    }
}
