# First Phase 1 read fixture · 2026-12-18

Approved subset of the [draft contract](../contracts/phase-1.md). Windows Rust 1.100.1, SQLx 0.8.6 and Tokio 1.54.2 under [Cargo.lock](../experiments/p1-read/Cargo.lock). [Runner](../experiments/p1-read/run.py) starts a disposable P0-04 loopback cluster, creates a fresh limited login, runs [the Rust fixture](../experiments/p1-read/src/main.rs), revokes two synthetic sessions, restarts PostgreSQL and runs a second process. The [schema](../experiments/p1-read/schema.sql) seeds two independent synthetic tables for stock and verification.

Run `cargo build --locked --manifest-path experiments/p1-read/Cargo.toml` to populate the dependency cache then `python -B experiments/p1-read/run.py`. The runner rebuilds locked and offline. Only the harness sets up roles. The fixture gets a temporary client password and port, never a live session. All data is disposable.

| Check | Observed |
|---|---|
| Same item and retry key across two Galaxies | Verified 7 for shop and 91 for personal. Unknown session, foreign scope and unregistered action denied. |
| Concurrent submit and dispatch | Same task and receipt. Changed action, target and field conflicted under the original key. |
| Independent readback | Missing item, absent ledger row and contradictory ledger row all stayed unverified. |
| Cancellation | Cancellation before dispatch prevented the read. Late cancellation returned the terminal receipt. Concurrent cancellation won the original race. Dispatch won the 2026-12-18 chat regression run with verified quantity 7. Both callers agreed in both runs. |
| Restart | Existing receipt and ordered queued/verified history survived. Pending authorised work dispatched once. Revoked sessions could neither fetch past results nor dispatch pending work. Cross-session and cross-Galaxy replay failed. |
| Final counts | Shop s1 had 7 tasks and 14 events, shop s3 had 1 queued task and 1 event, personal s2 had 1 task and 2 events. Scratch data and listener removed. |

The retry namespace uses the synthetic session, Galaxy and retry key. This is not an accepted cross-device identity rule. The Rust gateway owns scoped queries. The fixture database role can read the synthetic tables directly and does not establish database row-level isolation. No HTTP server, authentication, real connector, external ledger, chat UI or Pi integration was tested. Session revocation was committed before restarted dispatch. A live remote race remains untested.
