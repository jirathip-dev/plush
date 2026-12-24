use std::error::Error;
use std::hint::black_box;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use plush_loom::{Bake, bake};
use plushspec::walk::{Feet, Level, Walk, Walker};
use plushspec::{BodyChannels, Plush, PlushRigPose, pose_library};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const SPAN: Duration = Duration::from_millis(100);
const RUNS: u32 = 2;
const READS: usize = 20;
const GRID: u8 = 6;
const STEPS: usize = 2000;
const DT: f32 = 1.0 / 60.0;
const CELL: f32 = 0.12;

fn fixture(name: &str) -> Result<String> {
    let own = || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures");
    let dir = std::env::var_os("PLUSH_BENCH_FIXTURES").map_or_else(own, PathBuf::from);
    Ok(std::fs::read_to_string(dir.join(name))?)
}

fn time(name: &str, mut work: impl FnMut() -> Result) -> Result {
    work()?;
    let (begun, mut runs, mut best) = (Instant::now(), 0, Duration::MAX);
    while runs < RUNS || begun.elapsed() < SPAN {
        let start = Instant::now();
        work()?;
        best = best.min(start.elapsed());
        runs += 1;
    }
    writeln!(std::io::stdout(), "{name} {}", best.as_nanos())?;
    Ok(())
}

fn sample_grid(plush: &Plush, pose: &PlushRigPose) -> Result {
    let skeleton = plush.skeleton(pose, [0.0; 2]);
    let [low, high] = plush.bounds(&skeleton);
    let at = |axis: [f32; 2], i: u8| {
        let [low, high] = axis;
        low + (high - low) * f32::from(i) / f32::from(GRID - 1)
    };
    let ([x0, y0, z0], [x1, y1, z1]) = (low, high);
    let channels = BodyChannels::default();
    for i in 0..GRID {
        for j in 0..GRID {
            for k in 0..GRID {
                let p = [at([x0, x1], i), at([y0, y1], j), at([z0, z1], k)];
                black_box(plush.sample(black_box(p), &skeleton, &channels)?);
            }
        }
    }
    Ok(())
}

fn walk(plush: &Plush, pose: &PlushRigPose) {
    let mut walker = Walker::new(plush, [0.0; 2], 0.0);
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
    let recipe = fixture("neutral-plush.plush.json")?;
    let plush = Plush::read(&recipe)?;
    let mut poses = pose_library(&fixture("neutral-poses.poses.json")?)?;
    let mut pose = |name: &str| poses.remove(name).ok_or(format!("no pose {name}"));
    let (stand, wave) = (pose("stand")?, pose("wave")?);
    time("read", || {
        for _ in 0..READS {
            black_box(Plush::read(black_box(&recipe))?);
        }
        Ok(())
    })?;
    time("sample", || sample_grid(&plush, &wave))?;
    time("walk", || {
        walk(&plush, &stand);
        Ok(())
    })?;
    let settings = Bake {
        cell: CELL,
        ..Bake::default()
    };
    time("bake", || {
        black_box(bake(&plush, std::slice::from_ref(&wave), &settings)?);
        Ok(())
    })
}
