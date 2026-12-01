I will inspect the existing root exports, validation report example, and gate changes.
I will preserve the task plan and verify all 27 report entries against the replay helpers.
I will run the project gate, test rejection of a changed report number, and restore generated output.
The launcher owns commits; this run will leave verified changes and evidence on disk.
Existing implementation covers all 27 functions; root imports and report comparison are present. Checking clippy to identify only the shared-helper lints for the authorized exception.
Clippy failed on exactly clippy::panic, clippy::indexing_slicing, and clippy::print_stderr in the included helper. Added one expect attribute on mod common and the baseline count of three lint names; clippy now passes.
Regenerated docs/validation-report.json using the example; all 27 replays passed. Full gate is running with the lint baseline check passing.
Full gate passed, including default/no_std tests, root-import doctest, documentation, and microcontroller build: GATE GREEN. Report order and key order match all 27 functions and 3484 fixture rows; an initial ad hoc total assertion was corrected to the measured count.
Negative gate trial (commit-message evidence): changed the first report rows count from 32 to 33; tools/gate.sh exited 1 at cmp (byte 38, line 2), before no_std tests. Restored the generated report byte for byte. Running the final gate after restoration.
Complete: final restored-output gate exited 0 with GATE GREEN; default/no_std tests, 34 doctests per mode, report comparison, docs, and microcontroller build passed. No fixture or shared-helper edits; no git writes. Negative-trial evidence above is ready for the launcher commit message.
