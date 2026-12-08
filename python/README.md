# pyrmathsky

Python package of ricemath-sky: Sun and Moon positions, rise, transit and set, twilight, Moon
phases, time scales and frame conversions. The numerical work runs in the Rust core through its
C library, which the platform wheel holds in `pyrmathsky/_lib/`. The package uses ctypes and the
Python standard library only.

```sh
pip install pyrmathsky
```

```python
import pyrmathsky as sky
```

See `docs/python.md` in the source repository for the API.

Licence: MIT OR Apache-2.0. Source: https://github.com/ricemath/ricemath-sky-rust
