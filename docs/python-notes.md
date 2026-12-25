# pyrmathsky: notes for Python users

## Number types

The calculations use 64-bit floating-point numbers (Rust `f64`, C `double`).
A float argument accepts a `float`, an `int` or another real number.
The `year` and `month` arguments of `julian_day` need an `int`.
The package has no 32-bit float form of a function.

```python
from fractions import Fraction

import pyrmathsky as sky

print(sky.delta_t(2024))
print(sky.julian_day(2024, 3, Fraction(41, 2)))
```

## One value for each argument

Each function takes one number for each argument and gives one result.
A function does not take a list, a tuple, an array or a NumPy array.
Use a loop or a comprehension for many values.

```python
import pyrmathsky as sky

days = [sky.julian_day(2024, 3, day) for day in (19.0, 20.0, 21.0)]
print([round(sky.sun_position(jd).declination, 4) for jd in days])
```

## Results

A function with more than one output value gives a frozen dataclass, for example `SunPosition`.
`next_moon_quarter` gives a `MoonQuarter`, and its field `quarter` is a `Quarter` enum.
An event that does not occur is `None`, for example a sunset in a polar day.

```python
import math

import pyrmathsky as sky

events = sky.sun_rise_set(2451727.5, 64.0, math.pi / 2, 0.0)
print(events.rise, events.set)
```

## NaN and infinity

A NaN or an infinite input raises `InvalidInputError`.
In this example, `field` is the name of the argument that is not valid.

```python
import math

import pyrmathsky as sky

try:
    sky.phase_angle(0.7, math.nan, 1.0)
except sky.InvalidInputError as error:
    print(error.field, error.position, error.code)
```

## Exceptions

A calculation that fails raises a subclass of `SkyError`.
The class follows the error kind of the Rust crate and the status code of the C library:

| Rust error | C status | Python class | Also a |
| --- | --- | --- | --- |
| `Error::InvalidInput` | 1 (`RM_SKY_INVALID_INPUT`) | `InvalidInputError` | `ValueError` |
| `Error::NoValue` | 2 (`RM_SKY_NO_VALUE`) | `NoValueError` | `ArithmeticError` |
| `Error::NoConvergence` | 3 (`RM_SKY_NO_CONVERGENCE`) | `NoConvergenceError` | `ArithmeticError` |

The field `kind` is the C status.
The field `code` is the C status plus `256 * (position + 1)` when the error names an argument.
The field `position` is the index of that argument, or `-1`.
The fields `field` and `reason` give the argument name and the reason text.
A wrong argument type, for example a `str`, raises `TypeError` in the pyo3 layer.
The `ctypes` layer raises `ctypes.ArgumentError` for a wrong type.

## Keyword arguments

You can give each argument by its name.
The names are the names of the type stubs.
No argument has a default value.

```python
import pyrmathsky as sky

print(sky.julian_day(year=2024, month=3, day=20.0))
```

## Threads and the GIL

The pyo3 layer releases the GIL during each calculation.
`rise_transit_set` keeps the GIL, because the search calls your Python function `body`.
The `ctypes` layer also releases the GIL during the C call.
The C library keeps no state, so calls from many threads are safe.
The tests compare the results of eight threads with the serial results, bit for bit.

## The layer in use

`pyrmathsky.BACKEND` is `"pyo3"` or `"ctypes"`.
The package uses the compiled module `pyrmathsky._native_pyo3` when it can import it.
Otherwise it uses the `ctypes` layer over the C library.

```python
import pyrmathsky as sky

print(sky.BACKEND)
```

## Your own body for rise and set

`rise_transit_set` takes a callable `body`.
The callable takes a TT Julian day and gives a `BodyState`.
An exception in `body` goes back to the caller.
A `BodyState` with a NaN value raises `NoValueError`.

## Differences from the Rust API

- All functions are at the top level of the package. The Rust crate puts them in modules, for example `ricemath_sky::time`.
- A Rust `Result` error is a Python exception.
- An absent event is `None`.
- The `kind` argument of `twilight` accepts a `Twilight` enum or an `int`.
- The units are the same as in Rust: angles are in radians, and times are Julian days in TT or UT1.

## How the packages are built

The abi3 wheels hold the pyo3 module and the C library in `_lib/`. The source package holds only Rust sources: the pyo3 module links the C functions into its own file (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads that file as its last choice. Free-threaded Python (3.14t) uses its own wheels, built with `--no-default-features --features free-threaded`, and the module then declares that it does not need the GIL.
