# SKY-FIXTURES-4-SVERIF revision 2
Review failed: prior fix changed tests/sverif.rs only. Plan: find the real cause of "hashed 2"
(MANIFEST paths written by the oracle generator with --out DIR) and fix it in the generator
(tools/oracle) so MANIFEST paths are repo-relative to tests/fixtures; keep the test fallback.
Then run gate.
- Cause: gen_fixtures.py main wrote the --out path into MANIFEST; fixed to tests/fixtures name, regenerated (values.tsv identical), added Rust regression test. Next: gate.
