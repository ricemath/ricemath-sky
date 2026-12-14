Plan: rewrite docs/c-api.md as a user page (install, quick start, 27 function sections, errors, accuracy, release notes, technical notes at the end).
Keep the old text: build, types, 50-function table, status codes, detail layout. Python tests read the first text block (example.c output), so it stays first.
Test: capi/tests/c_page_examples.rs compiles each c block of the page, runs it, compares with the block after it.
Step 1 (now): draft the examples in a scratch file, run them to get real output, then write the page once.
