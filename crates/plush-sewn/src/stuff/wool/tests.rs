use super::*;

fn plain() -> Wool {
    Wool {
        length: 0.02,
        width: 0.001,
        curl: 2.0,
        stand: 0.5,
        waves: 0.25,
        tuft: 0.01,
        clump: 0.5,
        lock: 0.002,
        splay: 0.75,
        stray: [0.125, 0.03],
        fuzz: 0.375,
        under: [0.5, 0.008],
        tint: [0.5, 1.5, 2.5],
        density: 200_000.0,
        clear: 0.04,
        seed: 9,
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= b.abs() * 1e-6
}

#[test]
fn a_live_coat_is_thicker_and_thinner_sown_than_its_wool() {
    let pile = plain().pile();
    let wanted = [
        (pile.length, 0.02),
        (pile.width, 0.006),
        (pile.curl, 0.4),
        (pile.lean, 0.75),
        (pile.density, 13_000.0),
        (pile.wool, 0.01),
        (pile.clear, 0.04),
    ];
    for (own, wanted) in wanted {
        assert!(close(own, wanted), "{own} {wanted}");
    }
    let tight = Wool {
        curl: 50.0,
        stand: 9.0,
        ..plain()
    };
    assert!(close(tight.pile().curl, 1.0) && close(tight.pile().lean, 0.3));
}

#[test]
fn a_wool_in_its_range_stays_as_it_is_and_grows_with_its_toy() {
    assert_eq!(plain().cleaned(), plain());
    assert_eq!(plain().sized(1.0), Some(plain()));
    let twice = Wool {
        length: 0.04,
        width: 0.002,
        tuft: 0.02,
        lock: 0.004,
        stray: [0.125, 0.06],
        under: [0.5, 0.016],
        density: 50_000.0,
        clear: 0.08,
        ..plain()
    };
    assert_eq!(plain().sized(2.0), Some(twice));
}

#[test]
fn numbers_out_of_range_are_held_and_broken_ones_are_none() {
    let all = |x: f32| Wool {
        length: x,
        width: x,
        curl: x,
        stand: x,
        waves: x,
        tuft: x,
        clump: x,
        lock: x,
        splay: x,
        stray: [x; 2],
        fuzz: x,
        under: [x; 2],
        tint: [x; 3],
        density: x,
        clear: x,
        seed: 9,
    };
    let held = |size: f32, most: f32, share: f32, tint: f32, density: f32| Wool {
        length: size,
        width: size,
        curl: most,
        stand: most,
        waves: share,
        tuft: size,
        clump: share,
        lock: size,
        splay: most,
        stray: [share, size],
        fuzz: share,
        under: [share, size],
        tint: [tint; 3],
        density,
        clear: size,
        seed: 9,
    };
    assert_eq!(all(1e30).cleaned(), held(10.0, 100.0, 1.0, 100.0, 1e12));
    assert_eq!(all(-1.0).cleaned(), held(0.0, 0.0, 0.0, 0.0, 0.0));
    assert_eq!(all(f32::NAN).cleaned(), held(0.0, 0.0, 0.0, 1.0, 0.0));
    assert_eq!(
        all(f32::INFINITY).cleaned(),
        held(10.0, 100.0, 1.0, 1.0, 0.0)
    );
}

#[test]
fn strays_without_length_are_no_strays_and_wool_without_size_does_not_grow() {
    let none = Wool {
        stray: [0.5, 0.0],
        under: [0.5, FINEST],
        ..plain()
    };
    let own = none.cleaned();
    assert_eq!((own.stray, own.under), ([0.0, 0.0], [0.0, FINEST]));
    let sized = |length, width, unit| {
        let own = Wool {
            length,
            width,
            ..plain()
        };
        own.sized(unit).is_some()
    };
    assert!(sized(0.02, 0.001, 1.0));
    assert!(!sized(0.0, 0.001, 1.0) && !sized(0.02, 0.0, 1.0));
    assert!(!sized(FINEST, 0.001, 1.0) && !sized(0.02, FINEST, 1.0));
    assert!(!sized(0.02, 0.001, 0.0) && !sized(0.02, 0.001, f32::INFINITY));
}
