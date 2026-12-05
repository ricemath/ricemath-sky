I will inspect the repository rules and C API quarter error packing.
I will add a focused exported API regression test and document mutant results.
I will verify the reported mutations and run the required project gate.
Production code and fixtures will remain unchanged in the final diff.
The quarter fallback is unreachable for every valid current enum value; the copy_text division mutant has no progress bound. The first sweep needed target/ created; it is now running.
Added the boundary/all-quarter success-detail regression and equivalence/timeout documentation. The focused test passes in 0.07 s; rustfmt requested one signature wrap, now fixed. The initial mutation sweep is still running.
