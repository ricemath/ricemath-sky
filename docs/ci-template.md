# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files come from `ricemath/ricemath-roots` at commit
`15fc77b485c44db343662499f8178473234f911f`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-sky` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-sky-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_sky_capi` | all three |
| `LIB_HEADER` | `ricemath_sky.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-sky-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathsky` | `release-ci.yml`, `wheels.yml` |

The wheel tests use the wasm example `fixture_results`.
They write `fixture_results.tsv` and run `python/tests/test_replay.py`.
The tests check the installed wheel with the `pyo3` backend.
The wheel also holds the C library in its `_lib` folder.

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` is separate from the platform template.
Its `check` job runs the gate and a package check.
Its `publish-crate` job runs only for a pushed `v*` tag.
It uses the organisation token in the publish step.
The platform workflow does not publish a crate.
