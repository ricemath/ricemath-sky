I will update the crates.io release workflow to use the organisation token scoped to the publish step.
I will first update and run the release workflow checks to demonstrate the current workflow fails.
I will add a negative check for a misplaced token and preserve all other workflow checks.
I will run the focused Node checks and the declared project gate, without publishing or changing the plan.
The new release checks failed on the existing OIDC workflow as expected; I removed OIDC and scoped the organisation secret to the guarded publish step. Negative cases cover a moved job token, a moved step token and a duplicated token; next I will run the Node suite and gate.
