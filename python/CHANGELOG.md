# pyrmathsky release notes

## Unreleased

### Breaking changes

- None. The lint exceptions PLR0913 and PLR0917 are removed from `python/ruff.toml`. No function needed them: ruff passes without them, so no call changed. Each old call is the same as the new call.

