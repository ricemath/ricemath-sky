I will inspect the Perl distribution conventions and existing release workflow patterns.
I will add the CPAN workflow, install guidance, and the named repository-only workflow test.
I will run focused Perl checks and the project gate if the offline dependencies are available.
The merged checkout already has the workflow, docs, and workflow assertions; focused docs testing failed because no local C library was built first.
Next I will build the C library and rerun the Perl tests with RICEMATH_SKY_LIB set, then run the gate.
- 2026-12-14T22:02:08Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T22:03:08Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T22:04:09Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
The gate reached a workspace restriction: a WebAssembly README test's npm pack attempted to write the default read-only npm cache; its code was not related to this row.
I will rerun the gate with npm's cache directed to /tmp, keeping package operations local and offline.
- 2026-12-14T22:06:10Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
The npm cache adjustment worked; this gate pass then stopped at staticcheck's default read-only cache.
Next I will set XDG_CACHE_HOME under /tmp as well and rerun the full gate.
- 2026-12-14T22:08:11Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T22:09:12Z launcher: no commit for 60 s; 545 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T22:10:13Z launcher: no commit for 60 s; 606 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T22:11:13Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
The CPAN tarball tests initially exposed that the repository-only workflow assertion ran outside a checkout; I guarded it on the workflow file's presence.
The adjusted repository test passes, and the unpacked tarball passes all applicable tests with the built C library.
The prior full gate stopped at git archive; a direct archive check now succeeds, so I will make one final full gate run.
- 2026-12-14T22:16:17Z launcher: no commit for 60 s; 970 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 2026-12-14T22:17:17Z launcher: no commit for 60 s; 1030 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 2026-12-14T22:18:18Z launcher: no commit for 60 s; 1091 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-09be4fd8fd344a658ae835eecbcc218a.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
The full gate still fails before Perl at `git archive HEAD go | tar -xf -`; direct `git archive ... >/tmp/file` works, but the pipeline emits invalid tar in this sandbox.
I will leave tools/gate.sh unchanged, retain the passing direct Perl and tarball checks, and record the gate limitation.
