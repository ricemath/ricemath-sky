Will refactor the fixture generator to clear its listed lint findings without changing numerical operations.
Will remove only its resolved Ruff baseline entries and update only its generator-source digest in MANIFEST.
Will verify fixture bytes remain unchanged, run focused checks, and finish with the project gate.
Initial checks found the generator already lint-clean and its manifest digest correct; checking the inherited refactor rather than repeating it.
Focused oracle_density and lint_standard Rust tests passed; fixture integrity passed and the inherited changes leave fixture data and public API files unchanged. Full project gate is running.
Gate passed Clippy, lint self-tests, and Python lint; Rust workspace tests are running. An additional arithmetic AST comparison needs an unfiltered base-source read because the git wrapper truncates show output.
Compared numerical arithmetic ASTs against the authorized base: all 25 original functions match after combining split helpers. The generator was not run. Workspace tests passed; no_std tests are in progress.
no_std tests, documentation, microcontroller builds, C smoke checks, and WebAssembly replay passed (3,484 fixture rows with equal bits). Verified only the generator digest differs in MANIFEST; fixture data and Rust baseline are unchanged.
First gate stopped because staticcheck could not write its home-directory cache in the sandbox. Rerunning with XDG and golangci-lint cache locations under target/, without repository configuration changes.
