I will inspect the retained review failure and current number-form changes.
I will trace the README wording check to its expected user text.
I will fix only files inside packet scope and run focused checks, not the full gate.
CodeGraph has no indexed nodes, so its query cannot locate this test; I used the named review path.
The retained finding is README wording rejected by guide_uncertainty; next I will inspect its exact text contract.
Review test requires README text before the uncertainty section to avoid the word “uncertain”; number types currently precede it.
I will move that paragraph block into the existing numbers-with-uncertainty section, preserving the no-new-heading constraint.
Moved the added user text into the existing Number types section and removed the old f64-only claim.
Next I will run the targeted Rust tests and number-form completeness check, then investigate any remaining gate evidence.
First focused run exposed the exact wording assertion; revised phrase now avoids the blocked term before its heading.
The guide and number-forms tests pass (7 total); I will check page and README link/example tests next.
The first docs test command named nonexistent targets because this package does not declare them; I found the declared README tests.
Next I will run those existing tests and package-test the new test as required by the task text.
