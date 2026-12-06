I will inspect the repository plan and listed Go lint sites, then remove the targeted exceptions with behavior preserved.
I will keep arithmetic order and public signatures unchanged and reduce only the matching lint baseline entries.
I will run focused Go checks and the declared project gate, recording results and any environment limitations here.
The inherited baseline already has zero exceptions and the nine Go files have no suppression markers. The gate and Go lint are running; I am checking remaining discarded errors for a focused source change that resolves the retained no-diff review.
Go lint passed on the inherited source, but six error-returning calls still discarded errors (four in logexp.go, two in gamma.go). Those now propagate errors; no successful-path arithmetic or public signature changed. Existing fixture and identity tests are running rather than adding tests for unreachable internal failures.
