I will inspect the current task head, repository instructions, and focused gate failure.
I will fix only the retained audit mismatch within the packet scope.
I will run the relevant audit and tests, avoiding the full long gate as directed.
The source head already has the stub declarations and AST name test, but the stub currently sets `__all__` to an empty list and the parity test does not compare it. The review failure is also the report audit missing Python stub declarations. Next I am checking the compiled export list and audit's exact name lists.
I added the 19 missing public names to the three Python unresolved lists and replaced the empty stub __all__ with the sorted export set plus the private helpers. The parity test now compares the parsed stub __all__ to the compiled module. I am running the focused sverif test now, then will check the Python test and diff.
