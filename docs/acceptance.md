# Acceptance and evidence

Every AT scenario is a proposed minimum check. Confirm criteria with the owner before implementing affected behaviour. Expand multi-capability clauses into child test cases with immutable IDs and explicit positive, negative and boundary coverage. Keep mappings to original parents. Document optional capabilities separately. Never mark an entire group passed because one example passed.

1. Isolate fixtures. Use two identical SKU labels in distinct Galaxies and synthetic access grants. Capture versions, scope, mode and initial state.
2. Execute a positive path and a denied or interrupted path. Record expected and actual results plus external readback where relevant.
3. Use Passed, Failed, Inconclusive, Not tested, Skipped or Blocked. Require evidence for a pass and a reason for skipped or blocked work.
4. Record tests and redacted evidence in tracking/matrix.json. Record builds, datasets, costs, latency, known limits and rollback in the progress log.
5. Block applicable critical security, data integrity or recovery failures. Require owner approval for production promotion. Verify after deployment and record recovery decisions in TARDIS.

Use comparable fixtures for each benchmark. Separate cold start from warmed operation, declare sample counts and report median and tail latency, RAM, VRAM, failure rate, tokens and cost per verified success. Compare against the same Windows workload with the platform stopped, normal and in Gaming Profile. Set thresholds after baseline measurement. Protect test data sent to any commercial comparator.
