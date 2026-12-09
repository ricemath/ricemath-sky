# Releasing the pyrmathsky Python package

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v*` is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## Version

The Python version follows the crate version (`version` in the root `Cargo.toml`). `tools/gate.sh` fails
when they differ. The first PyPI release is 0.1.1 and its tag is `py-v0.1.1`.

## Release steps

1. Set `version` in `python/pyproject.toml` to the crate version (the tag must equal this version, without
   `py-v`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`. This starts the `wheels` jobs and then
   the `publish` job.

The `publish` job stops if the `version` in `python/pyproject.toml` does not equal the tag, or if a file in
`dist` does not start with `pyrmathsky-`.

## Trusted publisher (set up once, before the first tag)

Add a trusted publisher on PyPI for the project with these fields:

- PyPI project: `pyrmathsky`
- Owner: `ricemath`
- Repository: `ricemath-sky`
- Workflow: `wheels.yml`
- Environment: `pypi`
