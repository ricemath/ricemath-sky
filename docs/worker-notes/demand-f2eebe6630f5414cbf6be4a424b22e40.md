Continue the solar-eclipse implementation and preserve its acceptance criteria.
Read repository rules and reproduce the retained lint gate failure.
Fix the permitted solar-eclipse files, then run focused tests and the project gate.
Keep changes on disk only; do not publish or change git metadata.
Reproduced gate failure: ANN401 on the solar generator's _load_quarter return; replaced Any with its callable signature without changing lint rules.
Focused solar-eclipse tests pass (3 tests); generator Ruff passes after placing the callable import under TYPE_CHECKING. Full gate now passes the previously failing lint check and is running remaining checks.
Generator import passes with mpmath and numpy; full standard-mode tests and validation-report comparison pass. Waiting for no_std tests and documentation checks to finish.
Finished: tools/gate.sh exited 0 with final line GATE GREEN, including standard/no_std tests, documentation and microcontroller build. Focused tests: 3 passed; generator Ruff and import checks passed. Only generator typing and required worker notes changed.
