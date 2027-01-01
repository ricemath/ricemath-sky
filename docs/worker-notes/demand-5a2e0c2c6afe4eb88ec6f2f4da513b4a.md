I will inspect the existing batch implementation and benchmark page before changing them.
I will preserve scalar bit behavior, caller-owned buffers, and no_std support.
I will reproduce the reported Python lint issue and use focused checks rather than the full gate.

Existing implementation passes focused ruff and refurb; the reported structured-report errors do not reproduce as code findings. I am checking the function budget and focused batch tests.

Focused Rust batch tests pass (2 tests). mw-test supplied unrelated Python paths to cargo and failed; direct cargo succeeded. Shared C validation removes repeated length branches, with regression checks for null-before-length precedence.

C library builds and clippy passes. Rust batch tests also pass without default features. Bibliography, specs, header and keep generators pass; correcting number-form checker invocation to its documented syntax.

Finished: C/Python batch gate step exits 0; C API unit tests pass (39), Rust batch tests pass in both feature modes (2 each), and clippy, formatting, generators, bibliography, specs, ruff and refurb pass. Whole gate remains for the factory as instructed.
