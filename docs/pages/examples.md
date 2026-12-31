# Worked examples

Each example below is a task from daily sky work. Each one shows the Rust code, the Python code, the printed result and what the result means.

## Find the Julian day of a calendar date

Take 20 March 2024 at 0 h UT. The day is 2024, month 3, day 20.0. The result is a Julian day in days.

```rust
use ricemath_sky::julian_day;
let jd = julian_day(2024, 3, 20.0).unwrap();
println!("{:.1}", jd);
```

```python
from pyrmathsky import julian_day
jd = julian_day(2024, 3, 20.0)
print(f"{jd:.1f}")
```

Printed result:

```text
2460389.5
```

This number is the count of days since the start of the Julian period. Use it as the time input of the other functions.

## Find the Sun's apparent longitude on a given day

Take the Terrestrial Time day 2 460 500.5. The result is the apparent ecliptic longitude of the Sun, in degrees.

```rust
use ricemath_sky::sun_position;
let sun = sun_position(2_460_500.5).unwrap();
println!("{:.2}", sun.apparent_longitude.to_degrees());
```

```python
import math
from pyrmathsky import sun_position
sun = sun_position(2_460_500.5)
print(f"{math.degrees(sun.apparent_longitude):.2f}")
```

Printed result:

```text
107.29
```

This angle tells you where the Sun lies on the ecliptic. A value near 0 or 360 degrees means the Sun is near the March equinox.

## Find the angle between two sky points

Take two points with the same right ascension and declinations 0 and 10 degrees. The inputs are in radians. The result is an angle in degrees.

```rust
use ricemath_sky::angular_separation;
let gap = angular_separation(0.0, 0.0, 0.0, 10.0_f64.to_radians()).unwrap();
println!("{:.3}", gap.to_degrees());
```

```python
import math
from pyrmathsky import angular_separation
gap = angular_separation(0.0, 0.0, 0.0, math.radians(10.0))
print(f"{math.degrees(gap):.3f}")
```

Printed result:

```text
10.000
```

The printed angle is the gap you would measure on the sky. Use it to check that two objects fit in one field of view.

## Find how much air lifts a star at 10 degrees altitude

Take a star at 10 degrees true altitude, air pressure 1013.25 hPa and air temperature 10 degrees Celsius. The result is the lift in arcminutes, where 60 arcminutes make one degree.

```rust
use ricemath_sky::refraction_from_true;
let lift = refraction_from_true(10.0_f64.to_radians(), 1013.25, 10.0).unwrap();
println!("{:.2}", lift.to_degrees() * 60.0);
```

```python
import math
from pyrmathsky import refraction_from_true
lift = refraction_from_true(math.radians(10.0), 1013.25, 10.0)
print(f"{math.degrees(lift) * 60.0:.2f}")
```

Printed result:

```text
5.43
```

The air lifts the star by this amount, so the star looks higher than it is. Add this lift when you compare a star with the horizon.
