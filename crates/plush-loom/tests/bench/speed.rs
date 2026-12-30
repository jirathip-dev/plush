use std::error::Error;
use std::hint::black_box;
use std::io::Write;
use std::time::{Duration, Instant};

use plushspec::walk::{Feet, Level, Walk, Walker};
use plushspec::{PlushGait, PlushRigPose, PlushRigSpec};
use serde::Deserialize;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const SPAN: Duration = Duration::from_millis(100);
const RUNS: u32 = 2;
const STEPS: usize = 2000;
const DT: f32 = 1.0 / 60.0;
const FIGURE: &str = include_str!("../../../../spec/fixtures/neutral-figure.json");

#[derive(Deserialize)]
struct Figure {
    gait: PlushGait,
    rig: PlushRigSpec,
}

fn time(name: &str, mut work: impl FnMut()) -> Result {
    work();
    let (begun, mut runs, mut best) = (Instant::now(), 0, Duration::MAX);
    while runs < RUNS || begun.elapsed() < SPAN {
        let start = Instant::now();
        work();
        best = best.min(start.elapsed());
        runs += 1;
    }
    writeln!(std::io::stdout(), "{name} {}", best.as_nanos())?;
    Ok(())
}

fn walk(figure: &Figure, pose: &PlushRigPose) {
    let mut walker = Walker::new(&figure.rig, figure.gait, [0.0; 2], 0.0);
    let ask = Walk {
        towards: Some([100.0, 100.0]),
        pose,
        feet: Feet::Placed,
    };
    for _ in 0..STEPS {
        black_box(walker.step(DT, &ask, &Level(0.0)));
    }
}

fn main() -> Result {
    let figure = serde_json::from_str(FIGURE)?;
    let stand = PlushRigPose::default();
    time("walk", || walk(&figure, &stand))
}
