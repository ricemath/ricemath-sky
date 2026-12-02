Implement the caller-owned C error detail layout and shared Fault/finish handling.
Read the plan and existing boundary code, then add tests before implementation.
Preserve status codes and output behavior; change only the authorized code and instruction files.
Run focused C API tests, no-default-features check, and the repository gate.
Added the failing layout and behavior tests; base compilation failed on the missing detail API. Implemented Fault, finish, and all twelve signatures; now checking focused tests.
Focused tests exposed one incorrect delta_t reason expectation; corrected it. Required host no_std check exposed missing runtime for staticlib/cdylib; added a host-only runtime link and started the gate.
All 13 focused C API tests pass and the required no-default-features check passes. Gate clippy and lint checks are green; workspace tests are running.
Workspace tests and validation-report comparison passed; the gate is completing core no_std tests and documentation checks. Final review confirms no stored error state and all twelve fallible exports use the last detail argument.
Complete: all requested implementation and tests are written; focused tests and no-default-features check pass, and tools/gate.sh exited 0 with GATE GREEN. No git writes, push, or publication performed.
