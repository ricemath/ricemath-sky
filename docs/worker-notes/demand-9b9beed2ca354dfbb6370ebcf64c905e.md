I will update the crates.io release workflow to use the organisation token scoped to the publish step.
I will first update and run the release workflow checks to demonstrate the current workflow fails.
I will add a negative check for a misplaced token and preserve all other workflow checks.
I will run the focused Node checks and the declared project gate, without publishing or changing the plan.
The new release checks failed on the existing OIDC workflow as expected; I removed OIDC and scoped the organisation secret to the guarded publish step. Negative cases cover a moved job token, a moved step token and a duplicated token; next I will run the Node suite and gate.
All 57 Node prerequisite tests now pass, including the positive release check and all three misplaced-token cases. I corrected the helper's job boundary handling after its first run; the full offline gate is now running and has passed workflow, fixture and specification checks.
The full gate has passed C, JavaScript, Python and shell lint checks and is now running Rust tests. The final review confirms the workflow change is limited to the requested comments, OIDC removal and publish-step token; other release protections remain checked.
The gate is still compiling the Rust test binaries with its two-job limit; no test failure has been reported. I am waiting for the remaining gate checks before handing in the change.
Rust compilation completed and the core tests have passed so far; the gate is now testing the C API replay cases. No failures have been reported; I will continue through the remaining language and platform checks.
- 2026-12-15T01:41:41Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-9b9beed2ca354dfbb6370ebcf64c905e.md.
The default Rust, C API and WebAssembly tests passed. The no_std host test run has compiled and started successfully; remaining gate checks are still running with no reported failure.
The first gate run passed Rust, no_std and C checks but stopped in an existing WebAssembly README packaging test: npm's default cache is read-only. I will rerun the unchanged gate with npm_config_cache set to a writable temporary directory.
- 2026-12-15T01:44:13Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-9b9beed2ca354dfbb6370ebcf64c905e.md.
The rerun with a writable npm cache has passed workflow checks and lint checks and is progressing through the Rust/C tests. No source change was needed for the npm environment issue.
The second gate run passed the default Rust/C/WebAssembly suites again and is finishing no_std tests. I am waiting for the packaging and remaining language checks with the writable npm cache.
The writable npm cache fixed WebAssembly packaging. The gate then stopped because staticcheck's default cache is also read-only; I will rerun with temporary XDG, staticcheck, golangci-lint and npm caches, without changing repository configuration.
The gate rerun with all affected caches redirected to temporary directories is passing the release checks and default test suites again. I will wait for the remaining checks and preserve the existing task scope.
- 2026-12-15T01:48:46Z launcher: no commit for 60 s; 760 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-9b9beed2ca354dfbb6370ebcf64c905e.md.
The third gate run has passed the default suites and is progressing through no_std tests with no failures. I am continuing to the cache-sensitive Go lint stage and the final gate result.
The redirected caches fixed Go linting: staticcheck/golangci-lint completed with zero issues. The gate has moved on to Go race tests and benchmarks; all earlier stages remain green.
Go race tests passed for the main sky and cgo packages; the gate is continuing through the remaining language checks. No further cache or code failures have appeared.
Go linting, race tests, benchmarks and cross builds passed. The gate stopped at its existing git-archive extraction for the standalone Go module; I am checking the archive output to identify whether this is another runner limitation.
