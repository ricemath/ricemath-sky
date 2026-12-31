Inspect the five language folders and their existing coverage and replay tests.
Resolve the twelve named gaps through existing names, technical coverage reasons, or bindings.
Regenerate only the assigned language gap lists and run focused language checks.
The full gate is reserved for factory validation by the task instructions.

Initial Excel replay test written; it must fail until SUN_TIMES is exported. Next add bindings and callback reasons.
Added Excel and Fortran bindings, COBOL result layout and CALL documentation, and six worksheet callback reasons. Next implement Ada and XLL.
Ada Sun_Times composes the existing calendar, solar and twilight searches; inputs and polar day lengths follow the Rust model.
Added generated-row replay to Ada, COBOL and Fortran tests; XLL Sun times and version exports are written. Next compile and correct focused failures.
Generated gap lists now omit the twelve targets. Added package README entry points and user-page sections; focused builds are running.
Excel replay passes all 45 generated rows and invalid inputs. Native test scripts launched; correcting compiler and lint failures next.
Fortran tests passed, including 45 Sun times rows. Corrected COBOL paragraph placement; Ada build still running.
Focused native and Node tests are running; no Rust implementation, C header, fixture, or plan file changed.
COBOL and Fortran replays pass. Excel documentation checks exposed two follow-up failures; checking their assertions before the final rerun.
Parity and uncertainty coverage Rust tests pass (11 tests). Fixed Excel registration and metadata count; XLL cross compilation passed with warnings as errors.
Excel metadata required adding SUN_TIMES to the registration map; XLL link needs the Rust-reported native libraries. Applying both focused fixes.
Ada lint has no findings; XLL C code compiles under the gate warning flags. Final metadata count fix is applied.
Excel: 32 tests passed. XLL: 1127 checks, 0 failures and 0 replay differences. Gap lists remove exactly the 12 target entries and add none.
Final focused checks: parity, TypeScript types, metadata, manifest, add-in build and formatting are being rechecked. Full gate remains factory-only.
Final lint found the added XLL date branch pushed an existing helper past its complexity limit; moved Sun times validation to its dedicated oracle replay. Base legacy gap names require prefix normalization for comparison.
XLL lint required explicit numeric parsing and separate declarations; Ada compile required wrapping five long test lines. Both fixes preserve the checks. The legacy base gap file ends in a truncated row, so compare complete rows only.
Final gap comparison passes for all complete legacy base rows: exactly 12 removals, no added gap in those rows. XLL final lint and harness rerun are in progress.
Corrected comparison for the truncated legacy base tail: all 12 targets absent and every complete base entry otherwise unchanged. The extra tail names are inherited from the merged migration. COBOL generation is checked by its passing run script, which selects the source output explicitly.
Final state: all twelve gaps resolved, focused Excel/Fortran/COBOL/XLL and parity checks passed; final Ada rerun pending after style-only test fixes. Full gate is reserved for factory validation.
Final verification remains active: awaiting the quiet Ada AUnit build; other focused checks and diff whitespace checks are green.
The final Ada AUnit rerun is still being monitored; no further source change is planned unless it reports a failure.
Final gap checker and whitespace check pass; awaiting the Ada incremental compile and AUnit run.
Ada verification remains active; all other focused checks have completed successfully.
Ada generic test suite rebuild is still active after the style fixes; other focused tests and lint are green.
Ada generic test suite rebuild is still active after the style fixes; other focused tests and lint are green.
Ada generic test suite rebuild is still active after the style fixes; other focused tests and lint are green.
Rebuilt the last clean Ada object folder after wrapping the remaining two test lines; checking its AUnit result.
COMPLETE: Ada passed 115 AUnit tests, Excel 32 Node tests, Fortran and COBOL scripts passed, XLL passed 1101 checks with no replay differences, and 11 parity/uncertainty coverage Rust tests passed. Type checks, generation checks, formatting, Ada coding rules, XLL clang-tidy/cppcheck and whitespace checks passed. Full tools/gate.sh is factory-only and was not run.
