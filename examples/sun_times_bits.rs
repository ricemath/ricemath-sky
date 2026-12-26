//! Prints all `sun_times` result fields as decimal bit patterns for both worked examples.
//! Missing events use `u64::MAX`; kind uses its integer code. Python and wasm compare these rows.

use ricemath_sky::whole_task::sun_times;
use std::io::Write;

fn main() {
    let mut out = std::io::stdout();
    for (month, latitude, longitude) in [(6, 51.5, -0.1), (12, 69.65, 18.96)] {
        match sun_times(2026, month, 21, 1.0, latitude, longitude) {
            Ok(t) => {
                let times = [
                    t.sunrise,
                    t.noon,
                    t.sunset,
                    t.civil_dawn,
                    t.civil_dusk,
                    t.nautical_dawn,
                    t.nautical_dusk,
                    t.astronomical_dawn,
                    t.astronomical_dusk,
                ];
                for value in times {
                    if write!(out, "{} ", value.map_or(u64::MAX, f64::to_bits)).is_err() {
                        std::process::exit(1);
                    }
                }
                let kind = match t.kind {
                    ricemath_sky::whole_task::DayKind::Normal => 0_u64,
                    ricemath_sky::whole_task::DayKind::PolarDay => 1,
                    _ => 2,
                };
                if writeln!(
                    out,
                    "{} {} {}",
                    t.day_length.to_bits(),
                    kind,
                    t.delta_t.to_bits()
                )
                .is_err()
                {
                    std::process::exit(1);
                }
            }
            Err(_) => std::process::exit(1),
        }
    }
}
