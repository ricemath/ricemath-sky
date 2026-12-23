Implement Java jar packaging, native extraction, and the Maven Central workflow within the assigned scope.
Read the repository plan and provenance before changing code; preserve the platform matrix and existing API.
Start with loader/package checks, then implement and run the focused Java checks and offline project gate.
No publication, network fetch, or git writes will be performed.
Confirmed the five-target C matrix and existing loader fallbacks; the new workflow contract test fails because maven.yml is absent. Updating the resource path and adding jar-only replay next.
Implemented the POM, private platform resource extraction, metadata check, workflow assembly/replay/publish jobs, and jar-only gate replay. The original loader failed the new platform diagnostic check as expected; compiling the implementation and checking cleanup next.
Focused loader, metadata, and workflow checks passed. Started the full offline gate; added process-exit cleanup and private-directory checks plus a missing-platform jar probe.
The gate passed workflow contracts, metadata-independent repository checks, and Rust lint stages. Reviewing release assembly and exercising the JDK installer with local mocked archives while the remaining gate stages run.
Loader cleanup/private permissions pass; actionlint reports no workflow errors. Offline JDK installer tests cover all five platforms and checksum failures. Maven cannot use its default external cache here; checking with a workspace cache and keeping the gate independent of Maven downloads.
Added six POM rejection cases and ensured the gate jar contains production classes with tests outside it. Publication now checks byte equality against the jar replayed on all runners; the full gate is still progressing through the existing cross-language checks.
