I will inspect the retained implementation and the cross-target subprocess failure.
I will preserve fixtures, tolerances, and the authorized branch while fixing the underlying execution path.
I will run the focused regression tests and the configured project gate.
The retained fix only changed tests; the failure comes from restarting a foreign executable without its runner. I am adding a production Ruff launcher and testing it through the host Python interpreter; cross Rust targets and static QEMU runners are unavailable.
