I will inspect release-ci.yml and the existing C workflow contract tests.
I will make the native, musl, and emulated jobs run the C package's Rust tests and keep library-dependent tests able to locate the built artifact.
I will add an offline contract test that catches unaccounted capi/tests Rust files, including against the old workflow shape.
I will run focused C package tests and the relevant local gate checks; the hosted workflow cannot run from this offline session.
