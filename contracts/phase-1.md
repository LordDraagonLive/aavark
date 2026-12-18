# First local integration · proposed checks

Extend the [draft API](README.md) with one synthetic scoped conversation and read. R03.9-A/B, R04-A.01, R09-A.02–03, R12-B.02, R17-A, R18-A.02–03. These are review proposals. No live identity, ERP, external side effects or policy defaults.

| Proposed operation | Trusted checks | Evidence |
|---|---|---|
| Begin and finish sign-in | Server binds the challenge to a device and purpose. Validate the selected enrolled method before issuing a session. | Missing proof, expired or replayed challenge and revoked device fail. No raw proof in logs. |
| Select Galaxy | Resolve session on the server. Check current membership before changing active scope. | Reject requests carrying the former scope after switching. Never transfer a task into another Galaxy. |
| Append and replay chat | Resolve Galaxy, conversation and device authority before each read or write. Persist original messages with scoped server sequence. | Restart and resume from the last authorised cursor. A second device cannot use a cursor to bypass membership. |
| Request synthetic stock.read | Bind scoped retry lookup to the authenticated principal and Galaxy. Compare action, target and canonical argument fingerprint before returning any prior result. | Exact retry returns one task. Same key with different operation, target or arguments conflicts. Revoked authority cannot retrieve old evidence. |
| Cancel and dispatch | Serialize the intent and cancellation race on the scoped task revision. Recheck expiry, grants and current approved arguments immediately before dispatch. | Cancellation winning before dispatch leaves no read. If dispatch already began, reconcile the actual outcome without claiming reversal. |
| Record a receipt | Tie the attempt to the scoped task and independently compare readback with the synthetic ledger. | A missing or contradictory ledger cannot yield verified status. Retry and reconnect expose one ordered history. |

Use two disposable Galaxies with the same item label. Inject duplicate delivery, a cancellation race, stale approval, revocation and restart. No inferred timeout, retention or recovery policy. The disposable scoped read subset excludes real authentication and ERP access. The separate local Windows sign-in prototype uses username and password only, with same-account UAC approval for initial setup.

## Local chat demonstration

The [Phase 1 harness](../tracking/p1-chat.md) uses POST /chat on loopback with a test-only bearer grant scoped to one device. The operation names below describe the fixture protocol. They do not replace the proposed public API.

| Operation | Binding and result |
|---|---|
| open, switch | Resolve the device grant and membership. A switch takes the previous revision and returns a new revision and scoped thread. |
| send, page | Bind Galaxy, thread and revision. A request ID identifies an exact send retry. The page cursor is the last scoped message sequence. |
| task | Bind the same scope plus task ID and argument. Plan captures the pinned model, action, grant generation and reservation amount. Approve and dispatch require the same digest. Cancel and events inspect current authority. |
| Receipt | Return execution state, verification state, model and synthetic units. Stream events have version, scoped task ID, sequence and type. Cursor replay never dispatches an action. |
| Backup | Record per-scope digests and row counts. Restore to an empty target, revoke old sessions and pause outstanding approvals before any worker starts. |

For later voice support, a playback reference must bind to the authorised device, Galaxy, conversation, turn and task. Stopping playback cannot cancel the task. Text events remain usable when no audio engine is installed. This contract has no live voice implementation.
