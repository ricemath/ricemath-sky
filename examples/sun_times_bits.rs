//! Prints the bits of `sun_times` for the two worked examples, one line each: noon, day length
//! and delta T as decimal `u64` bit patterns. The Python test compares them with its own result.

use ricemath_sky::whole_task::sun_times;
use std::io::Write;

fn main() {
    let mut out = std::io::stdout();
    for (month, latitude, longitude) in [(6, 51.5, -0.1), (12, 69.65, 18.96)] {
        match sun_times(2026, month, 21, 1.0, latitude, longitude) {
            Ok(t) => {
                let line = format!(
                    "{} {} {}\n",
                    t.noon.map_or(u64::MAX, f64::to_bits),
                    t.day_length.to_bits(),
                    t.delta_t.to_bits()
                );
                if out.write_all(line.as_bytes()).is_err() {
                    std::process::exit(1);
                }
            }
            Err(_) => std::process::exit(1),
        }
    }
}
