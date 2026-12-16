# X06 worker notes
- Found: `next_solar_eclipse` (geocentric) exists in src/phases.rs; no local circumstances anywhere.
- Plan: add `local_solar_eclipse` to src/phases.rs (check_specs allows no new module), with spec, mpmath generator, tsv, tests, doc.
- Next: tests and generator first, then code, then gate.
