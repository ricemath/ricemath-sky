This task adds user-facing rustdoc to the 18 named public functions.
I will use the repository specs and implementations for inputs, errors, and examples.
Only documentation in the seven named modules and this required work record will change.
I will run doctests, rustdoc link checks, and the declared project gate.
- 2026-12-01T16:49:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-de868665af36471b911eb2cfeadf6d0e.md.
Read the specs and implementations; added Usage and See also for the named 18 functions and changed their examples to root imports. Next: verify doctests and links.
All 36 doctests passed. Reviewed error domains, clarified bright-limb argument order and sampled event date errors, and used lunar range properties in the example. Running the complete gate next.
Gate has passed std tests, doctests, lint checks, and fixture/report checks; no_std tests are running. Structural audit confirms the 18 docs meet section order and Usage length. A baseline comparison was inconclusive because git output is truncated by the environment.
Complete: tools/gate.sh ended with GATE GREEN, including std/no_std tests, all 36 doctests, rustdoc with warnings as errors, fixture/report checks, and the microcontroller build. Changes are rustdoc for the 18 named functions plus this required work record.
