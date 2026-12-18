# Notes: SKY-X05-TOPOCENTRIC-EVENTS-WITH-CALL-PY (demand-6dc12ce8)

- Plan: the expansion doc already says Python stubs declare every listed function. Work is
  documentation in python/pyrmathsky/*.pyi so tests/sverif.rs complete_documentation_audit passes.
- Cause of the audit failure: each docstring block was followed by a blank line, so the audit's
  comment-above-def reader found no documentation. Fix: removed that blank line before each def in
  __init__.pyi (36 defs) and _native_pyo3.pyi (36 defs). No text changed, no report exception added.
- Result: `cargo test -p ricemath-sky --test sverif complete_documentation_audit` passes.
- refactory_formulas_check_specs (gate_python_lint_does_not_require_a_writable_ruff_cache) passes.
- Not run: tools/gate.sh. The launcher refused the call here for approval, so the final GATE GREEN
  line is not confirmed in this session.
- Ranges and units were kept from the existing stub text; not re-checked against the Rust code.
