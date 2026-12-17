# Phase 1 readiness review · 2026-12-17

**Recommendation — continue Phase 0.** The design is coherent enough to test. No Phase 1 implementation, acceptance decision or architecture change is recorded here.

The [baseline](../source/AARVAK-Baseline-v1.0.md) approves product scope. The [roadmap](../backlog/roadmap.md) describes a usable first release. The [work register](../backlog/work.json) assigns 28 packages containing 98 clauses to *start* in Phase 1. All 64 checks remain proposals and all 236 clauses are untested. A package's start phase cannot establish its release criteria.

## What the first release needs to demonstrate

The [architecture](../docs/architecture.md) keeps identity, Galaxy scope, decisions, budget reservations, dispatch and receipts in one Rust core. PostgreSQL holds canonical state. The TypeScript Pi adapter proposes actions. Only the gateway can execute them. These boundaries fit the [governance rules](../docs/governance.md) and [recovery design](../docs/data.md). Svelte in the diagram is a candidate pending P0-08. The policy engine, vault, Pi transport and Windows placement also need measurements.

Use the following as a proposed release walkthrough for owner review. Track the listed clauses individually, including work that starts in another phase.

| Step | Relevant scope | Failure to demonstrate alongside success |
|---|---|---|
| Sign in, switch Galaxies and reopen saved chat after restart | R17-A, R03.9-A/B, R09-A, R04-A | A revoked session or foreign Galaxy cannot replay messages, events or evidence. |
| Stream a pinned Pi turn, reconnect and cancel another turn | R05-A/B, R06-A, R15-A.01, R32-A.04 | Reconnection cannot repeat an action. Cancellation leaves no orphan worker. Text remains available without voice. |
| Apply operating mode, grant, budget and approval at dispatch | R07-A, R12-B.02, R18-A, R20-A | Queue a request, then revoke access or change the target. Reject stale approval. Race reservations against a synthetic ceiling. |
| Inspect execution and verification separately, then restore into isolation | R21-B, R28-B.04, R30-A | Preserve unknown outcomes. Prevent old approvals and pending effects from resuming automatically. |

R15 starts in Phase 3 and R32 in Phase 6. The roadmap still calls for durable task handling and voice-ready events in Phase 1. Full scheduling and live voice can follow later. Record the exact accepted subset and carryovers before implementation.

## Gaps to close

1. **P0-02 and P0-03** — prove streaming, cancellation and denial of direct effects. Record the mock and pinned Pi runs separately. A mock cannot demonstrate Pi isolation. The [version register](versions.tsv) records the development tools used for the mock.
2. **P0-04, P0-05 and P0-09** — prove scoped retrieval, replay safety, policy revocation, secret recovery and a clean restore. The example receipt lacks evidence of a real readback. No recovery time or loss window has been measured.
3. **P0-06 through P0-08** — test free CE management, native and WSL2 placement, model unload, reconnect and stale approval rejection. Record unavailable paths as blocked. Keep unsupported capabilities disabled and bring material changes to the owner in P0-10.
4. **Contract details** — the [draft API](../contracts/README.md) covers tasks and receipts. Specify sign-in, Galaxy switching, chat persistence and replay, plus cancellation racing dispatch. Define how a retry key binds to the operation, target and arguments. Reusing a key for a different action with identical arguments must be distinguishable from an exact retry.
5. **Owner decisions** — [open decisions](questions.md) cover R17 login preference after passkey enrolment, R05 execution presets and R07 classification and provider clearance. The baseline already specifies password plus TOTP and optional passkeys. Confirm actual R20 budgets, grants and thresholds before paid or live use. Synthetic tests can proceed independently of those values. Confirm benchmark thresholds after measurement. Business definitions, ERPNext grants and voice rights belong to their respective activations.

## P0-01 paper trace

Using [synthetic examples](../contracts/examples.json), authenticate session `s1`, resolve the permitted Galaxy on the server and compare it to `shop` in request `q1`. Check `stock.read` for SKU `demo-1`. Associate retry key `k1` with the scoped request. The sample proposal on task `t1` at sequence 1 grants no authority. A known direct command can omit Pi.

Evaluate policy and any approval. Immediately before dispatch recheck current grants, mode, limits and cancellation. Persist intent, reservation and dispatch event together. The gateway alone reads the fixture. Record attempt `a1`, then independently compare the result with the authoritative fixture before assigning verification. The example says `succeeded` and `verified` with reference `synthetic-ledger-1`. No ledger contents or independent comparison are provided. The checker only exercises the sample allow/deny logic and task ID linkage for this trace. It cannot establish a verified receipt.

The fixture allows the granted shop read and denies the personal scope, absent grant and payment action. It does not define permanent policy. Prove revoked access at dispatch separately in P0-03.

## Next decision

The [offline P0-02 mock](p0-02-mock.md), [pinned Pi experiment](p0-02-pi.md) and [P0-03 gateway test](p0-03.md) passed their synthetic checks. The next decision is how to provision a disposable PostgreSQL and pgvector environment for P0-04. The [subscription options](pi-subscriptions.md) remain inactive.
