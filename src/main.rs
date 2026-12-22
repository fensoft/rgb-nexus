use plugins::*;
use rgb_hub::plugins;
use std::{
    io, thread,
    time::{Duration, Instant},
};
fn main() -> io::Result<()> {
    let a: Vec<_> = std::env::args().skip(1).collect();
    if a.is_empty() || a[0] == "list" {
        println!("rgb-hub INPUT OUTPUT [seconds] [brightness 0..100] [speed 0.1..5]");
        for p in INPUTS {
            println!("input {}", p.id)
        }
        for p in OUTPUTS {
            println!("output {}", p.id)
        }
        for e in rgb_hub::EFFECTS {
            println!("effect:{}", e.id)
        }
        return Ok(());
    }
    let number = |i: usize, default: f32, min: f32, max: f32| -> io::Result<f32> {
        match a.get(i) {
            None => Ok(default),
            Some(s) => s
                .parse()
                .ok()
                .filter(|v| (min..=max).contains(v))
                .ok_or_else(|| io::Error::other("Paramètre hors limites")),
        }
    };
    let limit = number(2, 0., 0., 86400.)?;
    let gain = number(3, 100., 0., 100.)? / 100.;
    let speed = number(4, 1., 0.1, 5.)?;
    let mut source = open(INPUTS, &a[0])?;
    let mut sink = open(OUTPUTS, a.get(1).map_or("preview", String::as_str))?;
    let start = Instant::now();
    let mut next = start;
    loop {
        let elapsed = start.elapsed().as_secs_f32();
        if limit > 0. && elapsed >= limit {
            break;
        }
        let Some(mut frame) = source(elapsed * speed)? else {
            break;
        };
        if gain != 1. {
            for c in frame.as_flattened_mut() {
                *c = (*c as f32 * gain).round() as u8;
            }
        }
        sink(&frame)?;
        next += Duration::from_nanos(16_666_667);
        if next < Instant::now() {
            next = Instant::now();
        }
        thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    Ok(())
}
