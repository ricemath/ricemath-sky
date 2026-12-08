# pyrmathsky wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds these wheels with maturin.
Each wheel has the tag `cp311-abi3`.
It works on CPython 3.11 and all later versions.

| Operating system | CPU | Wheel platform tag | ABI tag |
| --- | --- | --- | --- |
| Linux | x86_64 | `manylinux_*_x86_64` | `cp311-abi3` |
| Linux | aarch64 | `manylinux_*_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` |

The Linux wheels build in a manylinux container (`manylinux: auto`).
The workflow sets no minimum glibc version and no minimum macOS version.
No workflow builds a `musllinux` wheel.

## Contents of a wheel

- `pyrmathsky/_native_pyo3`: the compiled pyo3 module. The package uses it when it can import it.
- `pyrmathsky/*.py`: the `ctypes` layer. The package uses it when the pyo3 module is not available.
- `pyrmathsky/_lib/`: the C library of `ricemath-sky`. The package loads it at import time.
- `pyrmathsky/__init__.pyi` and `pyrmathsky/_native_pyo3.pyi`: the type stubs.
- `pyrmathsky/py.typed`: the marker for type checkers.

The two layers have the same public names, signatures, results and errors.
`pyrmathsky.BACKEND` gives the layer in use.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).
You do not need a Rust toolchain or a C compiler to use a wheel.

## Source distribution

No workflow builds a source distribution.
To build the package from source, see [the install guide](python-install.md#build-from-source).

## How the workflow runs

A pushed tag `v<version>` or a manual run starts `wheels.yml`.
Each job installs its wheel in a new virtual environment.
It then checks that `pyrmathsky.BACKEND` is `"pyo3"`.
It also replays the test fixtures with the installed wheel.
The workflow keeps the wheels as workflow artifacts with the name `wheels-<platform>`.
The workflow has no step that uploads the wheels to PyPI.
