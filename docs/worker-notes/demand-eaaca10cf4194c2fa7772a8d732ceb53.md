# Worker notes demand-eaaca10c
Plan: the README work is on the branch. One review finding remains: tools/gate.sh exits 1 (wheel has no pyrmsky/_native_pyo3.abi3.so).
Why: find the cause, run the gate, fix only what this task allows.
Found: gate.sh:445 zipfile|grep -q race under pipefail (false failure). Fixed both checks; next: full gate.
- 2026-12-08T17:46:19Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-eaaca10cf4194c2fa7772a8d732ceb53.md, tools/gate.sh.
- 2026-12-08T17:47:21Z launcher: no commit for 61 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-eaaca10cf4194c2fa7772a8d732ceb53.md, tools/gate.sh.
- 2026-12-08T17:48:22Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-eaaca10cf4194c2fa7772a8d732ceb53.md, tools/gate.sh.
Last: tools/gate.sh run after the fix ends with GATE GREEN (wheel step passed). Nothing remains.
