use loom_render::{Fibres, MAX_WORN, Vec3, Worn};
use plushspec::SoftMark;

use crate::count::finite;

const FAINT: f32 = 0.01;
const SAME: f32 = 0.25;
const FURTHEST: f32 = 1e15;

/// The places of `marks` as loom takes them, on any figure with fibres: a toy, moss or a carpet. One that does nothing is left out. Of more than one figure takes, [`MAX_WORN`], these are the strongest, and of equals the first, in the order they were in. One so far off or so wide that the squares of its numbers would be too large for a 32-bit float is told nearer and smaller, as the same share of its radius away: no fibre can tell the two apart.
#[must_use]
pub fn worn(marks: &[SoftMark]) -> Vec<Worn> {
    let own = |mark: &SoftMark| {
        let at = Vec3::from(mark.at);
        let far = at.abs().max_element().max(mark.radius);
        let less = (FURTHEST / far).min(1.0);
        Worn {
            at: at * less,
            radius: mark.radius * less,
            pressed: mark.pressed,
            wet: mark.wet,
        }
    };
    strongest(marks).iter().map(own).collect()
}

fn strongest(marks: &[SoftMark]) -> Vec<SoftMark> {
    let own = marks.iter().copied().enumerate();
    let mut all: Vec<_> = own.filter(|(_, own)| acts(own)).collect();
    all.sort_by(|(_, a), (_, b)| strength(b).total_cmp(&strength(a)));
    all.truncate(MAX_WORN);
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, own)| own).collect()
}

/// Where fibres were pressed or wet, while they rise and dry again. It knows no toy: its places are those of any mesh at rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Marks {
    /// The seconds in which a pressed fibre comes half the way up.
    pub rises: f32,
    /// The seconds in which a wet one dries by half.
    pub dries: f32,
    held: Vec<SoftMark>,
}

impl Default for Marks {
    fn default() -> Self {
        let Fibres { rises, .. } = Fibres::default();
        Self {
            rises,
            dries: 60.0,
            held: Vec::new(),
        }
    }
}

impl Marks {
    /// Something presses or wets the fibres in `mark` now. They stay as flat and as wet as anything has made them. A share past 0 or 1 counts as that. A mark that does neither, or has no radius or no place, leaves all as it was.
    pub fn press(&mut self, mark: SoftMark) {
        let share = |x: f32| finite(x, 0.0).clamp(0.0, 1.0);
        let mark = SoftMark {
            pressed: share(mark.pressed),
            wet: share(mark.wet),
            ..mark
        };
        let placed = mark.at.iter().all(|x| x.is_finite()) && mark.radius.is_finite();
        if !placed || !acts(&mark) {
            return;
        }
        let near = |own: &&mut SoftMark| {
            let wide = own.radius.max(mark.radius);
            let apart = (Vec3::from(own.at) - Vec3::from(mark.at)) / wide;
            apart.length() <= SAME && (own.radius - mark.radius).abs() <= SAME * wide
        };
        if let Some(own) = self.held.iter_mut().find(near) {
            own.pressed = own.pressed.max(mark.pressed);
            own.wet = own.wet.max(mark.wet);
        } else {
            self.held.push(mark);
        }
    }

    /// Lets `seconds` go by without a touch.
    pub fn pass(&mut self, seconds: f32) {
        let half = |rises| Fibres {
            rises,
            ..Fibres::default()
        };
        let (up, dry) = (half(self.rises), half(self.dries));
        for own in &mut self.held {
            own.pressed = up.risen(own.pressed, seconds);
            own.wet = dry.risen(own.wet, seconds);
        }
        self.held.retain(|own| strength(own) >= FAINT);
    }

    /// The marks as they are now, for a frame of a motion: the strongest, if there are more than one figure takes.
    #[must_use]
    pub fn now(&self) -> Vec<SoftMark> {
        strongest(&self.held)
    }
}

fn strength(mark: &SoftMark) -> f32 {
    mark.pressed.max(mark.wet)
}

fn acts(mark: &SoftMark) -> bool {
    mark.radius > 0.0 && strength(mark) > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(x: f32, radius: f32, pressed: f32, wet: f32) -> SoftMark {
        SoftMark {
            at: [x, 0.0, 0.0],
            radius,
            pressed,
            wet,
        }
    }

    #[test]
    fn a_pressed_place_rises_by_half_in_its_time_and_a_wet_one_dries_in_its_own() {
        let mut marks = Marks {
            rises: 2.0,
            dries: 8.0,
            ..Marks::default()
        };
        marks.press(mark(0.0, 0.1, 1.0, 0.8));
        assert_eq!(marks.now(), [mark(0.0, 0.1, 1.0, 0.8)]);
        let mut last = 1.0;
        for _ in 0..8 {
            marks.pass(0.25);
            let now = marks.now().first().map_or(0.0, |own| own.pressed);
            assert!(now < last, "{now} after {last}");
            last = now;
        }
        let [own] = marks.now()[..] else {
            unreachable!("one mark")
        };
        assert!((own.pressed - 0.5).abs() < 1e-5, "{own:?}");
        assert!((own.wet - 0.8 * 0.25_f32.exp2().recip()).abs() < 1e-5);
        marks.pass(1000.0);
        assert_eq!(marks.now().len(), 0);
    }

    #[test]
    fn one_place_pressed_again_stays_one_mark_and_a_slide_leaves_a_trail() {
        let mut marks = Marks::default();
        marks.press(mark(0.0, 0.1, 0.4, 0.5));
        marks.press(mark(0.02, 0.1, 0.7, 0.0));
        assert_eq!(marks.now(), [mark(0.0, 0.1, 0.7, 0.5)]);
        marks.press(mark(0.0, 0.1, 0.2, 0.1));
        assert_eq!(marks.now(), [mark(0.0, 0.1, 0.7, 0.5)]);
        marks.press(mark(0.0, 0.2, 0.3, 0.0));
        marks.press(mark(0.03, 0.1, 0.3, 0.0));
        assert_eq!(marks.now().len(), 3);
    }

    #[test]
    fn a_mark_that_does_nothing_changes_none_that_come_before_or_after_it() {
        let real = [
            mark(0.024, 0.1, 1.0, 0.0),
            mark(0.3, 0.1, 0.0, 0.7),
            mark(0.31, 0.1, 0.004, 0.0),
        ];
        let mut alone = Marks::default();
        for own in real {
            alone.press(own);
        }
        assert_eq!(alone.now().first(), Some(&real[0]));
        for idle in [
            mark(0.0, 0.1, 0.0, 0.0),
            mark(0.0, 0.1, -0.0, -0.5),
            mark(0.0, 0.0, 1.0, 1.0),
            mark(0.3, 0.1, 0.0, 0.0),
        ] {
            let mut both = Marks::default();
            for own in real {
                both.press(idle);
                both.press(own);
            }
            both.press(idle);
            assert_eq!(both, alone, "{idle:?}");
            both.pass(0.5);
            both.press(idle);
            let mut later = alone.clone();
            later.pass(0.5);
            assert_eq!(both, later, "{idle:?}");
        }
    }

    #[test]
    fn whatever_is_pressed_is_a_mark_that_a_file_can_hold() {
        let mut marks = Marks::default();
        marks.press(mark(0.0, 0.1, 7.0, -0.5));
        marks.press(mark(1.0, 0.1, f32::NAN, 0.5));
        assert_eq!(
            marks.now(),
            [mark(0.0, 0.1, 1.0, 0.0), mark(1.0, 0.1, 0.0, 0.5)]
        );
        let held = marks.clone();
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            marks.press(mark(bad, 0.1, 1.0, 1.0));
            marks.press(mark(3.0, bad, 1.0, 1.0));
        }
        assert_eq!(marks, held);
    }

    #[test]
    fn a_mark_however_far_and_wide_is_told_as_the_same_share_of_its_radius_away() {
        for far in [1.0, 1e14, 1e16, 1e20, 1e30, 1e38] {
            for side in [1.0, -1.0] {
                let own = worn(&[mark(far * side, far * 3.0, 0.4, 0.3)]);
                let [own] = own[..] else {
                    unreachable!("one mark")
                };
                assert_eq!((own.pressed, own.wet), (0.4, 0.3));
                assert!((own.at.length() / own.radius - 1.0 / 3.0).abs() < 1e-6);
                assert!(own.at.x * side > 0.0 && own.radius <= far * 3.0, "{own:?}");
                assert_eq!(own.radius >= far * 3.0, far < 1e15, "{own:?}");
            }
        }
    }

    #[test]
    fn a_wide_mark_pressed_again_nearby_stays_one_and_another_does_not() {
        for wide in [1e-30, 1e-3, 1e3, 1e20, 1e38] {
            let mut marks = Marks::default();
            marks.press(mark(wide, wide, 0.4, 0.0));
            marks.press(mark(wide * 1.2, wide, 0.7, 0.0));
            assert_eq!(marks.now(), [mark(wide, wide, 0.7, 0.0)]);
            marks.press(mark(-wide, wide, 0.7, 0.0));
            assert_eq!(marks.now().len(), 2, "{wide}");
        }
    }

    #[test]
    fn no_more_marks_than_a_figure_takes_are_told_and_the_strongest_stay() {
        let mut marks = Marks::default();
        let mut at = 0.0;
        for i in 0..=u16::try_from(MAX_WORN).unwrap_or(0) {
            at += 1.0;
            marks.press(mark(at, 0.1, if i == 3 { 0.2 } else { 0.9 }, 0.0));
        }
        let now = marks.now();
        assert_eq!(now.len(), MAX_WORN);
        assert!(now.iter().all(|own| own.pressed > 0.5));
        assert_eq!(worn(&now).len(), MAX_WORN);
        let one = worn(&[mark(0.5, 0.1, 0.4, 0.3)]);
        let told = one
            .first()
            .map(|own| (own.at, own.radius, own.pressed, own.wet));
        assert_eq!(told, Some((Vec3::X * 0.5, 0.1, 0.4, 0.3)));
    }

    #[test]
    fn a_strong_mark_is_shown_however_many_are_told_before_it() {
        for (told, shown) in [(255, 255), (256, 256), (257, 256)] {
            let mut marks = vec![mark(0.0, 0.1, 0.2, 0.1); told - 1];
            marks.push(mark(1.0, 0.1, 0.0, 0.9));
            let own = worn(&marks);
            assert_eq!(own.len(), shown);
            assert_eq!(own.iter().filter(|own| own.wet > 0.5).count(), 1);
            assert_eq!(own.last().map(|own| own.at), Some(Vec3::X), "{told}");
        }
    }

    #[test]
    fn of_equal_marks_the_first_stay_and_one_that_does_nothing_takes_no_place() {
        let mut marks = vec![mark(0.0, 0.0, 1.0, 1.0), mark(0.0, 0.1, 0.0, 0.0)];
        for x in 0..=u16::try_from(MAX_WORN).unwrap_or(0) {
            marks.push(mark(f32::from(x), 0.1, 0.5, 0.0));
        }
        let all: Vec<f32> = worn(&marks).iter().map(|own| own.at.x).collect();
        let first = (0..u16::try_from(MAX_WORN).unwrap_or(0)).map(f32::from);
        assert_eq!(all, first.collect::<Vec<_>>());
    }
}
