# SKY-FIXTURES-4-SVERIF revision 2
Review failed: prior fix changed tests/sverif.rs only. Plan: find the real cause of "hashed 2"
(MANIFEST paths written by the oracle generator with --out DIR) and fix it in the generator
(tools/oracle) so MANIFEST paths are repo-relative to tests/fixtures; keep the test fallback.
Then run gate.
- Cause: gen_fixtures.py main wrote the --out path into MANIFEST; fixed to tests/fixtures name, regenerated (values.tsv identical), added Rust regression test. Next: gate.
- 2026-12-07T12:04:37Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-a37b9c4c9f2d4a9ca1df1f0ced3a2cc4.md, tests/fixtures/MANIFEST, tests/sverif.rs, tools/oracle/gen_fixtures.py.
- 2026-12-07T12:05:37Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-a37b9c4c9f2d4a9ca1df1f0ced3a2cc4.md, tests/fixtures/MANIFEST, tests/sverif.rs, tools/oracle/gen_fixtures.py.
- 2026-12-07T12:06:38Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-a37b9c4c9f2d4a9ca1df1f0ced3a2cc4.md, tests/fixtures/MANIFEST, tests/sverif.rs, tools/oracle/gen_fixtures.py.
- 2026-12-07T12:07:38Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-a37b9c4c9f2d4a9ca1df1f0ced3a2cc4.md, tests/fixtures/MANIFEST, tests/sverif.rs, tools/oracle/gen_fixtures.py.
- 2026-12-07T12:08:39Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-a37b9c4c9f2d4a9ca1df1f0ced3a2cc4.md, tests/fixtures/MANIFEST, tests/sverif.rs, tools/oracle/gen_fixtures.py.
- 2026-12-07T12:09:39Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-a37b9c4c9f2d4a9ca1df1f0ced3a2cc4.md, tests/fixtures/MANIFEST, tests/sverif.rs, tools/oracle/gen_fixtures.py.
- 2026-12-07T12:10:39Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: docs/worker-notes/demand-a37b9c4c9f2d4a9ca1df1f0ced3a2cc4.md, tests/fixtures/MANIFEST, tests/sverif.rs, tools/oracle/gen_fixtures.py.
- Gate: GATE GREEN; cargo test --test sverif 20 passed. Done.
