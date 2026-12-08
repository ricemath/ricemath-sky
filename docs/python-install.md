# Install pyrmathsky

## Install from PyPI

```sh
pip install pyrmathsky
```

`pyrmathsky` needs CPython 3.11 or later (`requires-python = ">=3.11"`).
The wheels use the stable ABI (`abi3`).
One wheel, with the tag `cp311-abi3`, works on CPython 3.11 and all later versions.
A wheel has no runtime dependency.
See [the wheel notes](python-wheels.md) for the list of platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathsky
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathsky
```

## Check the installation

This script imports the package and calculates one Julian day.

```python
import pyrmathsky as sky

print(sky.__version__, sky.BACKEND)
print(sky.julian_day(2024, 3, 20.0))
```

`sky.BACKEND` is `"pyo3"` when the compiled module of the wheel is in use.

## Build from source

Do these steps when no wheel matches your platform.
You need a Rust toolchain of the `stable` channel (`rust-toolchain.toml`) and `maturin` 1.9 or later.

1. Get the source code from <https://github.com/ricemath/ricemath-sky>.
2. Go to the root folder of the source code.
3. Build the C library:

   ```sh
   cargo build --release --locked -p ricemath-sky-capi
   ```

4. Copy the C library into the package.
   On Linux the file is `libricemath_sky_capi.so`.
   On macOS it is `libricemath_sky_capi.dylib`, and on Windows it is `ricemath_sky_capi.dll`.

   ```sh
   mkdir -p python/pyrmathsky/_lib
   cp target/release/libricemath_sky_capi.so python/pyrmathsky/_lib/
   ```

5. Build the wheel. The test script of the repository uses this command:

   ```sh
   python -m pip install "maturin>=1.9,<2"
   maturin build --release --locked --compatibility linux --interpreter python3 \
     --manifest-path python/pyo3/Cargo.toml --out target/wheels
   ```

   On macOS and Windows, remove `--compatibility linux`.

6. Install the wheel:

   ```sh
   python -m pip install target/wheels/pyrmathsky-*.whl
   ```

## Use your own C library

The environment variable `RICEMATH_SKY_LIB` gives the full path of a C library that you built.
When it is set, the package loads that file.
When it is not set, the package loads the library in `pyrmathsky/_lib/` of the wheel.
When that file does not exist, the package loads `target/release/` of the source tree.

```sh
export RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so"
```

The package loads the C library at import time.
When it cannot load a library, `import pyrmathsky` raises `pyrmathsky.LibraryNotFoundError`.
This error is an `OSError`.
Its message starts with `Cannot load RICEMATH_SKY_LIB=`.
The message also gives the path of the wheel library and the path of the repository library.

## Uninstall

```sh
python -m pip uninstall pyrmathsky
```
