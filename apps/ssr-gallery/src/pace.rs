//! How much CPU time a frame costs while the engine runs: the meters move 30
//! times a second; every sixth time the whole page is drawn again, otherwise
//! only the sounds on the map. The GPU's part is not in it.

use std::time::{Duration, Instant};

use anyhow::Result;
use screen_kit::stage::Stage;
use ssr_types::status::EngineStatus;

use crate::scenes::Shot;

const FRAMES: usize = 120;

/// The shell's.
pub const PACE: u32 = 30;

/// Moves everything that does while something plays, a little each time.
pub fn plays(engine: &mut EngineStatus, n: usize) {
    let turn = n as f32 / PACE as f32;
    for (at, object) in engine.scene.iter_mut().enumerate() {
        let phase = turn * (0.5 + 0.2 * at as f32);
        let (sin, cos) = phase.sin_cos();
        (object.x, object.y) = (
            object.x * cos - object.y * sin,
            object.x * sin + object.y * cos,
        );
        object.level_dbfs = -24. + 18. * (phase * 3.).sin();
    }
    engine.ring_level_ms += turn.sin();
    engine.output_periods += n as u64;
    engine.capture_reads += n as u64;
}

fn measure(shot: Shot) -> Option<[Duration; 3]> {
    let scene = shot.scene.stage(shot.skin, shot.language, shot.scheme);
    let engine = scene.snapshot.engine.clone()?;
    let mut stage = Stage::open(scene, |screen, window, cx| {
        screen::view(screen, window, cx).into()
    });
    let mut frames = Vec::with_capacity(FRAMES);
    for n in 0..FRAMES {
        let mut engine = engine.clone();
        plays(&mut engine, n);
        let start = Instant::now();
        stage.act(|screen, cx| screen.meter(engine, cx));
        frames.push(start.elapsed());
    }
    let second = frames.iter().sum::<Duration>() * PACE / FRAMES as u32;
    frames.sort();
    Some([frames[FRAMES / 2], frames[FRAMES * 95 / 100], second])
}

pub fn run(shots: &[Shot]) -> Result<()> {
    println!("middle\t95%\tin a second\tpicture");
    for &shot in shots {
        let Some(times) = measure(shot) else { continue };
        let [middle, most, second] = times.map(|t| format!("{:.2} ms", t.as_secs_f64() * 1e3));
        println!("{middle}\t{most}\t{second}\t{}", shot.path());
    }
    Ok(())
}
