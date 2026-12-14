Plan: rewrite docs/c-api.md as a user page (install, quick start, 27 function sections, errors, accuracy, release notes, technical notes at the end).
Keep the old text: build, types, 50-function table, status codes, detail layout. Python tests read the first text block (example.c output), so it stays first.
Test: capi/tests/c_page_examples.rs compiles each c block of the page, runs it, compares with the block after it.
Step 1 (now): draft the examples in a scratch file, run them to get real output, then write the page once.
- 2026-12-14T09:12:20Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/tests/c_page_examples.rs, docs/worker-notes/demand-94cfc7323ff94147a05add97cd37ed7b.md.
- 2026-12-14T09:13:20Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: capi/tests/c_page_examples.rs, docs/worker-notes/demand-94cfc7323ff94147a05add97cd37ed7b.md.
- final: page written, c_page_examples test and check_pages pass, clippy clean. Full tools/gate.sh not run here.
