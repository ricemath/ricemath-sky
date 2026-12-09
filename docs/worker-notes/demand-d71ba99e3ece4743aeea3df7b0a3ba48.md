# Notes: SKY-NPM-PACKAGE-METADATA

- Plan: set root Cargo.toml repository to https://github.com/ricemath/ricemath-sky (only member manifests without the field are untouched; grep showed only the root names it).
- Plan: add repository, homepage, bugs, keywords to wasm/js/package.json. No authors field in root Cargo.toml, so no author key.
- Plan: add checks to wasm/tests/package.mjs for repository, homepage, bugs, version and the tarball text.
- Then run node --test wasm/tests/package.mjs and tools/gate.sh.
