# Worker notes demand-eaaca10c
Plan: the README work is on the branch. One review finding remains: tools/gate.sh exits 1 (wheel has no pyrmsky/_native_pyo3.abi3.so).
Why: find the cause, run the gate, fix only what this task allows.
Found: gate.sh:445 zipfile|grep -q race under pipefail (false failure). Fixed both checks; next: full gate.
