I will add the CPAN tag workflow, install instructions, and a repository-only workflow test.
I will keep edits within the task file set and preserve the Perl distribution checks.
I will run focused Perl checks, then tools/gate.sh if the focused checks permit.
Added CPAN install details and the README Perl install pointer; added workflow assertions to perl/t/00-dist.t.
Created the tag workflow with test artifact handoff, version checks, MetaCPAN lookup, and protected publish job.
Next I will run the Perl distribution tests and format/lint checks, then the gate.
The first MANIFEST update command had a quoting error and made no change. MANIFEST does not list files outside perl/.
I will now run the repository-only Perl test and style checks; the workflow test may expose YAML/regex adjustments.
The initial workflow test showed that its prior root path was perl/; corrected it to the repository root.
Pinned action comment formatting now matches the gate's SHA-and-version check. Next: rerun the workflow test and documentation test.
The corrected workflow path now resolves; one assertion omitted the YAML colon after workflow_dispatch and failed.
Fixed the assertion to match the actual key, and rerun focused checks now.
- 2026-12-14T21:42:21Z launcher: no commit for 60 s; 277 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-fb76e1d1409a4ebdb55b1ca46f5448d4.md, perl/t/00-dist.t.
The full gate reached Rust docs tests and rejected README's relative docs/perl.md link; changed it to an absolute GitHub link.
I will rerun the README test and workflow assertions, then attempt the gate once more to record remaining environment blockers.
- 2026-12-14T21:43:56Z launcher: no commit for 60 s; 372 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-fb76e1d1409a4ebdb55b1ca46f5448d4.md, perl/t/00-dist.t.
- 2026-12-14T21:44:59Z launcher: no commit for 60 s; 435 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-fb76e1d1409a4ebdb55b1ca46f5448d4.md, perl/t/00-dist.t.
The second gate passed Rust tests/docs, C checks, and wasm build/replay, then failed in the Node README test because npm's cache under /home/kevin/.npm is read-only.
Perl::Critic and FFI::Platypus are absent, so Perl lint/docs checks also cannot run here. I will review diff and record the final status.
