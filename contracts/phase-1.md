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

Use two disposable Galaxies with the same item label. Inject duplicate delivery, a cancellation race, stale approval, revocation and restart. No inferred timeout, retention or recovery policy. The owner chose password plus TOTP first with enrolled passkeys as an alternative. The disposable scoped read subset is approved. Real authentication and ERP access are excluded.
