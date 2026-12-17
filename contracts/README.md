# Draft API v1

Synthetic examples only. Proposed surface for a first local integration. Authentication and scope resolution happen before business validation. IDs are opaque strings. The server constructs the trusted context in the fixture file. Never accept the fixture's trusted fields as client claims.

| Method and resource | Input | Result |
|---|---|---|
| POST /v1/tasks | request_id, session_id, galaxy_id, action, args, idempotency_key | 202 with task ID or previous result on exact retry. 409 on changed payload with same key. |
| GET /v1/tasks/{id} | authenticated scope | state, revision and latest receipt reference |
| GET /v1/tasks/{id}/events | last authorised sequence | ordered server events, reconnectable by sequence |
| POST /v1/tasks/{id}/cancel | expected revision and request ID | cancellation requested or already terminal |
| POST /v1/approvals/{id}/decision | approve, reject or request changes, expected digest and revision | authenticated decision or 409 if stale |
| GET /v1/receipts/{id} | authenticated scope | execution state, verification state and permitted evidence |
| POST /v1/voice/{playback_id}/stop | current device session | playback ended, task unaffected |

Use 401 for missing authentication, 403 for denied authority and 422 for malformed arguments. Avoid leaking existence across scopes. Event envelopes require v, task_id, seq, type and data. Reject unknown major versions, unregistered operations and unbounded payloads. Persist the fingerprint of canonical arguments, not raw secrets. An unknown external result must never become success solely on HTTP acceptance.

Map adapter commands run, cancel and tool_result to Pi’s pinned interface. Accept text_delta, tool_proposal, usage, complete and error internally. This is an AARVAK contract proposal, not a claim about Pi wire names. Map final execution and verification independently using the examples.
