# Logical persistence design · proposed

The following is a design for validation. No migration has been applied. Use internal immutable IDs. Every scoped table carries its scope, and composite references must prevent linking an object to the wrong Galaxy. Reserve explicit global scope for approved global records.

| Records | Critical fields and constraints |
|---|---|
| galaxies, projects, grants | owner, lifecycle, parent scope, object, action, grant version, expiry, revocation. Index active scope and resource. |
| sessions, branches, turns | channel, memory policy, parent turn, branch, ordinal, source, revision. Unique branch ordinal. Compaction adds a summary with covered turn IDs. |
| tasks, attempts, events | actor, objective, state, lease expiry, operation key, sequence, deadline. Unique scoped idempotency key and task sequence. |
| schedules, occurrences, outbox | trigger owner, zone, due time, missed policy, occurrence ID, delivery state. Unique trigger and occurrence. |
| approvals, usage_reservations | canonical action digest, scope, policy version, validity, consumption, amount, currency, status. Serialize competing reservations against all applicable ceilings. |
| receipts, audit_entries | correlation, attempt, actor, outcome, verification, evidence, version, correction link. Append linked corrections. |
| documents, artifacts, chunks | external ID and revision, digest, access classification, storage key, page and span. Only issue a link after a fresh grant check. |
| memories, decisions, embeddings | source, authority, freshness, superseded ID, expiry, embedding model and dimensions. Filter by permitted scope before context composition. |
| models, skills, workflows, connectors | version, scope, lifecycle, dependency and credential references. Pin versions used by each run. |
| tests, evidence | criterion revision, build, environment, outcome, evidence hash and location. Restrict sensitive artifacts. |

## Transaction and recovery rules

Write task intent, reservation and dispatch event together. Claim work with bounded leases. Use database notifications only to wake consumers. Persist unknown outcomes before retry. Never hold a database transaction across a remote call. Reconcile authoritative status before retrying a write. A local idempotency key alone cannot guarantee exactly-once behaviour at another system.

Use exact decimals with explicit currency, units and owner-confirmed rounding. Preserve UTC instants and original scheduling zone. Keep credentials in the vault. Store external references and minimum necessary snapshots. ERPNext owns accounting and stock. AARVAK owns decisions and receipts.

Version migrations and run them against a restored copy. Use compatible additive changes first. Back up before destructive steps. Verify old and new readers, record a forward repair or restore plan and test it. On restore reconcile deletion markers, revocations and new external state before serving content.
