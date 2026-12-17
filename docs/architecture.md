# Proposed technical architecture

## Initial deployment

A Windows 11 host runs one Rust application with internal modules for identity, scope, sessions, tasks, resource accounting, decisions, gateway and receipts. Axum serves compiled client assets and authenticated APIs. The UI subscribes to scoped events. PostgreSQL stores canonical records. Keep artifact bytes in access-controlled storage behind opaque IDs. Avoid a separate service per named feature.

Use a bounded TypeScript adapter to operate Pi. Keep model workers separate and register only capabilities that have passed verification. Place components natively or in WSL2 after measurements. Restrict child processes independently of prompt instructions. A separate worker may process untrusted content. No model, workflow, connector or client obtains direct database authority. Remote worker availability is optional.

## Scoped read example

1. An authenticated session requests a known report in one Galaxy. Resolve the owner, effective grants and project server-side. Reject any conflict between submitted and authenticated scope.
2. The router resolves a known command directly. For ambiguous questions the Context Engine retrieves scoped evidence and Pi may propose a structured action. Ask the owner to resolve unknown business semantics.
3. The Decision Engine checks active mode, risk, classification, destination, budget, revocation and capability. An approval requirement persists the request and releases the worker.
4. At dispatch the gateway reloads relevant state and reserves resources. It records intent, sends only typed arguments to a scoped connector and records the observed outcome.
5. Validate returned totals against the authoritative result. Persist execution and verification separately. Return a permitted summary, timestamp, source reference and receipt. An independently verified result can be used in future comparisons.

## Component boundaries

| Producer | Consumer | Contract |
|---|---|---|
| Svelte PWA | Core API | Request IDs, session and desired Galaxy. Server resolves truth. |
| Core | Pi adapter | Versioned run, scope handle, context references, tools and limits. |
| Pi adapter | Gateway | Proposed tool call with arguments. No direct effects. |
| Gateway | Connectors | Scoped operation, deadline, idempotency key and short-lived secret handle. |
| Scheduler | Task Manager | Unique trigger occurrence and durable task ID. |
| Core | UI and TARDIS | Ordered, redacted events and outcome evidence. |
| Voice Interface | Core | Same session, turn and task protocol. Audio controls use a separate playback ID. |

Start with the local adapter transport validated by P0-02. Compare RPC with a thin SDK bridge if required. Preserve the same domain types across transport changes. Stream partial text as provisional. Persist final messages and receipt links. On disconnect resume from the last authorised sequence or fetch canonical state. Do not reissue a tool action to reconstruct output.
