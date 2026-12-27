I read PLAN.md and the release workflow; all three platform groups already use package-wide C test commands.
I will inspect the checker and exact test-file list to confirm the gap and fix the reported lint failure.
I will run focused C workflow tests and the local native package command in an isolated target directory.
The whole gate is excluded by the session budget and will be run by the factory after this attempt.
- 2026-12-27T02:22:42Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: .github/workflows/release-ci.yml, capi/tests/c_page_examples.rs, capi/tests/c_release_workflow.rs, capi/tests/measured.rs, capi/tests/release_ci_package.rs, capi/tests/tool_present/mod.rs, capi/tests/uncertain.rs, docs/worker-notes/demand-e21915fc5c094aaea9e3e6cd9c3125cf.md.
The focused workflow contract test passed (4/4), and the fresh-target native release build plus full C package test run passed, including sun_times (39 unit, 56 integration, and docs).
Package Clippy passed with warnings denied; the supplied map_unwrap_or finding is fixed with map_or_else.
I will record the final diff and result; I did not start the hosted workflow because this environment is offline.
