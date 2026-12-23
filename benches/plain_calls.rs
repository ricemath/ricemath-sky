//! Time per call of the three most used scalar functions, with no dependency.
//! Run: `cargo bench --offline --bench plain_calls`. The method is in `docs/benchmarks.md`.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_sky::frames::equatorial_to_horizontal;
use ricemath_sky::moon::moon_position;
use ricemath_sky::sun::sun_position;

const CALLS: u32 = 200_000;
const ROUNDS: usize = 7;

/// Median over `ROUNDS` rounds of the nanoseconds per call of `f`.
fn time_per_call(mut f: impl FnMut(f64) -> f64) -> f64 {
    let mut rounds = [0.0_f64; ROUNDS];
    for slot in &mut rounds {
        let start = Instant::now();
        let mut sink = 0.0;
        for i in 0..CALLS {
            sink += f(black_box(2_451_545.0 + f64::from(i) * 0.01));
        }
        black_box(sink);
        *slot = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    }
    rounds.sort_by(f64::total_cmp);
    rounds.get(ROUNDS / 2).copied().unwrap_or(0.0)
}

fn main() {
    let sun = time_per_call(|jd| sun_position(jd).map_or(0.0, |s| s.true_longitude));
    let moon = time_per_call(|jd| moon_position(jd).map_or(0.0, |m| m.longitude));
    let horizontal = time_per_call(|x| {
        equatorial_to_horizontal(x.fract() * 6.0, 0.3, 0.8).map_or(0.0, |h| h.altitude)
    });
    let mut out = std::io::stdout().lock();
    for (name, ns) in [
        ("sun_position", sun),
        ("moon_position", moon),
        ("equatorial_to_horizontal", horizontal),
    ] {
        if writeln!(out, "{name}: {ns:.1} ns per call").is_err() {
            break;
        }
    }
}
