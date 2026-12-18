# Phase 1 · Scoped chat and task demonstration

2026-12-18 · Local synthetic checks on Windows. [Bastion](../windows/bastion/README.md) is a separate sign-in prototype. This demonstration uses a temporary browser grant and two synthetic devices. No real conversations, account, paid inference, external connector or voice sample.

## Reproduce

From the project root use the staged [PostgreSQL tools](p0-04.md), Rust, Node, TypeScript, Python and installed Edge. Restore [Pi dependencies](../experiments/p0-02/pi/package-lock.json) in their existing directory if missing. The chat build uses [npm](../experiments/p1-chat/package-lock.json) and [Cargo](../experiments/p1-chat/Cargo.lock) locks. Axum 0.8.9, SQLx 0.8.6, Tokio 1.54.2, Svelte 5.61.1, esbuild 0.28.2, Playwright Core 1.66.1 and Pi SDK 1.10.0.

```powershell
npm.cmd ci --prefix experiments/p1-chat --ignore-scripts --no-audit --no-fund
cargo fetch --locked --manifest-path experiments/p1-chat/Cargo.toml --target x86_64-pc-windows-msvc
python -B experiments/p1-chat/run.py
```

For an interactive synthetic demonstration, run `python -B experiments/p1-chat/run.py --preview`. Select Studio or Garden, enter test messages and try Preview Pi task → Approve → Run sample. The scripted reply is independent of message content. Closing the preview or reaching ten minutes discards the test database. The app uses a random IPv4 loopback port. No regular browser or Bastion credential is needed.

## Observations

| Check | Result |
|---|---|
| P1-CHAT-01 · R03.9-A.02, R04-A.01–02, R09-A.02 | Passed. Edge sent literal markup via keyboard, switched Galaxy, cleared an unsent draft, rejected the previous revision and reopened at 375 px width. Two Studio turns and one Garden turn survived a server and database restart. |
| P1-CHAT-02 · R17-A.02, R12-B.02 | Passed. Missing and unrecognised grants, direct table reads, foreign threads, prior revisions after switching back, and revoked access were denied. Visible history and draft cleared on revalidation. Polling every two seconds is a fixture choice. |
| P1-CHAT-03 · R05-A.01–02, R15-A.01 | Passed. Two concurrent sends returned the same sequence. Changed retry payload failed. A scripted Pi task produced two deltas. Reconnect after sequence 4 returned 5 and 6. A second task cancelled after its first delta produced an abort acknowledgement, child exit and no second delta. |
| P1-CHAT-04 · R06-A.01, R18-A.02–03, R20-A.01–02 | Passed. An approved model stayed pinned after a registry change. Unavailable fallback, forged completion, expired approval, altered input, stale digest and revoke/regrant were denied. Only one of two 60-unit reservations fit the global 100 and per-Galaxy 80 ceilings. After completion and cancellation, zero remained reserved and ten were spent. Units are synthetic. |
| P1-CHAT-05 · R21-B.01–02, R28-B.04 | Passed. The browser inspected a verified receipt. Restart returned the original receipt and refused redispatch. Restored message and job digests matched in a separate cluster. Restored device sessions were disabled and pending work remained paused after restart. Final restore check took 8.66 seconds including teardown. The source remained unchanged. |

## Limits

The [test runner](../experiments/p1-chat/run.py) supplies synthetic browser grants, controls the database and verifies listener cleanup. [Rust](../experiments/p1-chat/src/main.rs) serves the [Svelte UI](../experiments/p1-chat/Chat.svelte) and calls restricted [chat](../experiments/p1-chat/schema.sql) and [task](../experiments/p1-chat/tasks.sql) operations. The [worker bridge](../experiments/p1-chat/src/worker.rs) limits concurrently executing [scripted workers](../experiments/p1-chat/worker.ts) to two, strips the environment and bounds execution time. Verification compares persisted output to a fixed expectation. This does not establish live model accuracy or external verification.

One thread per Galaxy, local HTTP, synthetic grants and disposable data only. No real Bastion handoff, persistent installation, live budgets, ERP access, production recovery or device enrolment. A worker crash or access loss during dispatch can require separate reconciliation of reserved units. Treat missing outcomes as unknown. Never automatically retry a consequential effect. No product matrix clause was accepted from fixture results.
