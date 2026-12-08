# Worker notes: SKY-PYPI-NAME-PYRMATH

Plan: move the Python package folder and files from the old prefix to the new one (git mv), then replace the prefix in every tracked file that names it (Edit tool, not perl -pi or xargs, per owner rule), add the gate step `Python: package name prefix is pyrmath` before the first Python step, then run tools/gate.sh.
Why: owner order 2026-12-08, "rm" reads as the remove command. No alias or shim is kept.
