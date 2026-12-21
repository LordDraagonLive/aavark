# Session handoff

## 2026-12-21 | Local Qwen4 Ollama model registered

Imported and smoke-tested the downloaded 35B IQ2_XS Qwen4 GGUF as `aarvak-qwen4:35b-iq2xs`. The two source shards were merged with llama.cpp `llama-gguf-split --merge` into `C:\Projects\Models\Qwen4-35B-A3B-UD-GGUF-UD-IQ2_XS\Qwen4-35B-A3B-abliterated-UD-IQ2_XS.gguf`, and Ollama reported 24 GB, IQ2_XS, tools, thinking and completion capabilities. A live `ollama run` prompt returned `Qwen4 IQ2_XS ready`.

Updated `desktop/src/main.rs` and `desktop/src/models.rs` to pin the local desktop chat to this model and digest. Verification: `ollama list`, `ollama show aarvak-qwen4:35b-iq2xs`, `/api/tags`, and `ollama run aarvak-qwen4:35b-iq2xs` passed. The 56.4B model metadata and 32K context setting are Ollama/GGUF metadata results; no production or live-account access was used. Rollback restores the previous `huihui_ai/qwen3.5-abliterated:9b` name and `92a443...` digest.

## 2026-12-21 | Recovery and trial verification closeout

On the single active branch `work/milestone-6.1-recovery`, reran the database-backed recovery test with `python -B desktop/handover.py --recovery`: the synthetic restart, replay/revocation, cross-project denial, divergence and cancelled-worktree checks passed. Reran `foundry_trial_recovery_and_receipts` with the declared `AARVAK_DESKTOP` and `AARVAK_NODE` environment: Rust 3-test and Svelte 1-component verifiers passed, with baseline failures and skipped dependency-audit/remote-CI/release checks recorded. Reran the full Rust suite with Windows `TEMP`/`TMP` pointed at `%LOCALAPPDATA%\\Temp`: 22 passed, 0 failed, 11 ignored. The earlier MSVC linker 1181 failure was reproduced only under the Agent Host sandbox temp path and did not recur under the intended Windows temp path. `python -B tools/check.py` and `git diff --check` passed.

Fresh-checkout evidence: a managed disposable worktree at the pushed revision reproduced `foundry_trial_recovery_and_receipts` and `node build.mjs --ui-only`, then was removed. The Windows workflow exists at `.github/workflows/windows-master.yml`, but it triggers only on pushes to `master`; no PR check result exists for this draft. `cargo-audit` is not installed, so dependency vulnerability auditing remains unavailable; the locked offline Cargo tree is only an inventory, not an audit.

Limits remain: no manual Foundry UI walkthrough, no live provider or credentials, no production project or installed AARVAK, no dependency audit, remote CI/CD result, publish, merge, deployment or release/rollback rehearsal. The automatic task runner is still a follow-up implementation: current code persists tasks and requires explicit Foundry actions but does not autonomously schedule and advance Bernard tasks. Next safe step is an owner-visible Foundry UI walkthrough and decision whether to implement that runner in a follow-up PR.

## 2026-12-21 | Rust-and-Svelte Development trial authorized

Massa authorized the next disposable Bernard Development trial. Scope is one representative Rust and Svelte change in an isolated checkout: start from a failing check, propose a bounded repair, require separate edit/check approvals, run verification outside Bernard's control, and retain failure, repair, cancellation and cleanup evidence. This authorization does not grant production access, live provider calls, credentials, publishing, merge, deployment or authority to modify the running installation. The recovery slice remains uncommitted pending review; this trial must use a fresh isolated worktree or disposable fixture derived from the reviewed revision.

Acceptance gate: Bernard must show the failing check, exact proposed diff, approval state, independent verifier receipt, resulting pass/fail state, cancellation behavior and preserved worktree. Any manual or Copilot intervention is recorded as a remaining gap. Next safe step: prepare the disposable Rust/Svelte fixture and verifier, then stop for review before any broader autonomy or release work.

## 2026-12-21 | Rust-and-Svelte disposable fixture prepared

Added `desktop/trial-fixture/` with a synthetic Rust helper, Svelte preview and independent `run.py` verifier. The verifier reproduced the failing baseline Rust assertion, applied the reviewed trim change to both files, passed the Rust test, compiled Svelte with the existing local compiler, and removed its temporary checkout. `python -B desktop/trial-fixture/run.py`, `python -B tools/check.py` and `git diff --check` passed. This proves the disposable verifier path only; Bernard's full Foundry approval/recovery flow, a real AARVAK feature, release authority and live integrations remain unproven.

## 2026-12-20 | R26 first-assignment acceptance

Massa approved the first Development handoff assignment and its disposable acceptance tests before implementation. Scope is limited to one recoverable change (R26-A.01–02, R26-B.01–02): persist a scoped run bound to accepted criteria, sources, project/task, base revision and reviewed diff; show actual worktree divergence after restart without executing. Production use, real model calls, credentials, publishing, merge and deployment are excluded. Work is isolated in `work/milestone-6.1-recovery` at accepted release `675ff30646c56e9ae33de1182f274184121397970859a62787e92cddc5a0b420`; the pre-existing master worktree and managed installation remain untouched.

## 2026-12-20 | R26 first-assignment implementation complete

Implemented the accepted one-change recovery slice on the isolated branch. Persisted the Development Galaxy task run encrypted and scoped to owner/project/task; bound its criteria, source references, base revision and reviewed diff; added read-only worktree recovery inspection after restart; surfaced pending step, actual diff and divergence in Foundry. Revoked grants and changed worktrees require fresh review; edit/check/checkpoint approvals remain separate. Task deletion removes its run record without deleting the worktree. Updated the Foundry README and disposable recovery runner.

Changed `desktop/src/foundry.rs`, `desktop/src/storage.rs`, `desktop/src/schema.sql`, `desktop/src/tasks.rs`, `desktop/src/main.rs`, `desktop/Foundry.svelte`, `desktop/README.md`, `desktop/handover.py` and this log. Ran `cargo fmt --manifest-path desktop/Cargo.toml`; `cargo test --offline --locked --manifest-path desktop/Cargo.toml --bin aarvak-chat` passed (20 passed, 10 ignored); `python -B desktop/handover.py --recovery` passed, reproducing the baseline regression failure before validating restart, replay/revocation/cross-project denial, divergence, cancellation, worktree preservation and cleanup; `python -B tools/check.py` and `git diff --check` passed. Foundry Svelte compiled with zero warnings using the already-installed Svelte 5.61.1 compiler and the isolated source; no dependencies were installed. The original worktree's pre-existing changes remain untouched.

No whole R26 matrix clause is established by this narrow assignment, so matrix statuses remain unchanged. Live model/provider access, real project data, general Rust verification capability, dependency audit, CI/release/deployment and production recovery were not tested. Rollback: stop using this branch and retain the original master installation; no change was applied to that installation. Preserve this isolated worktree for review rather than deleting it. Next safe step: Massa reviews the branch and evidence; stop before engineering-independence item 2.

## Foundry Rust-Svelte approval trial

**Date:** 2026-12-21.

**Scope:** R26-B.01 and R26-B.02 evidence only. Both rows remain **Inconclusive** in [matrix.json](./matrix.json); this fixture trial is not product acceptance or release authority. Trial criteria and permitted edits are in [desktop/trial-fixture/README.md](../desktop/trial-fixture/README.md).

**Reviewed input, captured before edit approval:** fresh-checkout base `204367a89c7f4cede657fa7f38461b852fdf186c`; diff digest `cced4e0782c5863493f68172e023702dfec8b1faf289fc131805651db24df188`; source reference `desktop/trial-fixture/README.md:7` (TRIAL-01).

```diff
--- a/desktop/trial-fixture/crate/src/lib.rs
+++ b/desktop/trial-fixture/crate/src/lib.rs
@@ -4,1 +4,1 @@
-    input.len() < LIMIT
+    input.len() <= LIMIT
--- a/desktop/trial-fixture/src/App.svelte
+++ b/desktop/trial-fixture/src/App.svelte
@@ -5,1 +5,1 @@
-  <strong>{message}</stron>
+  <strong>{message}</strong>
```

**Baseline:** the Rust fixture test for the inclusive 64-byte limit failed as intended (`cargo test --manifest-path desktop/trial-fixture/Cargo.toml --offline --locked --tests`, exit 101). The Svelte baseline compiler rejected the misspelled closing tag. Both failures were reproduced in the fresh local checkout.

**Verification:** fresh checkout's default Rust suite: 21 passed, 10 ignored; Foundry recovery/receipt integration test: 1 passed. The fixed-input AppContainer runner's Rust suite passed (3 tests); the Node permission-mode Svelte compiler passed (0 warnings). `node desktop/build.mjs --ui-only`, targeted `rustfmt --check` on changed Rust modules, and `git diff --check` passed. The same Foundry trial passed in the working checkout. Fresh receipt binds the base revision and exact reviewed diff digest above. After this entry and the rehearsal package were written, `python -B tools/check.py` passed (32 sections, 64 groups, 236 clauses, 64 draft checks, 10 Phase 0 tasks; no live tests); final `git diff --check` passed.

The test exercises the Foundry Rust handler and records the reviewed diff before edit approval; it is not a Bernard-in-product walkthrough. Restart/replay, worktree mutation, base movement, each permission revocation, cancellation state, retained edits, and exact-root cleanup were exercised by the trial test. Cleanup removes only the per-test temporary root. Fresh seed/clone directories and the exact `desktop/trial-fixture/target` and `desktop/target/trial-fixture-baseline` outputs were removed and checked absent. The pre-existing shared `desktop/target` was preserved.

**Evidence limits and gaps:** no running Foundry UI or database-backed task persistence, real interactive owner approval, live provider, credentials, production project, installed AARVAK, dependency audit, remote CI/CD, release slot, publish, merge, or deployment was used. Terminal/agent-driven API and CLI tests are not equivalent to a manual or Copilot-operated product flow. Permission revocation and cancellation were validated at the handler/state-transition level, not through persisted running-app state. Full `cargo fmt --check` reports a formatting discrepancy in unchanged `desktop/src/main.rs`; changed Rust modules pass targeted formatting. Broader R26-B clauses remain unproven; no fixture result is evidence of production isolation.

**Files:** [Foundry.svelte](../desktop/Foundry.svelte), [foundry.rs](../desktop/src/foundry.rs), [trial_fixture.rs](../desktop/src/trial_fixture.rs), [crate_check.rs](../desktop/src/crate_check.rs), [crate_runner.py](../desktop/crate_runner.py), [verify-candidate.mjs](../desktop/verify-candidate.mjs), [main.rs](../desktop/src/main.rs), [tasks.rs](../desktop/src/tasks.rs), [desktop/trial-fixture/](../desktop/trial-fixture/), [desktop README](../desktop/README.md), [matrix.json](./matrix.json), and this record.

**Rollback:** revert only this trial's reviewed changes in the listed files; remove only the fixture-specific scratch directories named above if they reappear. Preserve the existing shared `desktop/target` and unrelated work. No running installation was modified.

**Next safe step:** Massa reviews the [separate release/rollback rehearsal package](./foundry-release-rehearsal.md) and decides whether to authorize a new, isolated rehearsal. That package authorizes nothing and must not be used to publish, merge, deploy, or modify an installed system.
## R11 R26 | Agent-first Development design review

Updated tracking/questions.md and docs/interface/workspace-review.html for the evidence-to-decision workflow. Review the central task thread and optional evidence pane before assigning implementation. Run python -B tools/check.py and git diff --check. To roll back, restore the preceding D2 mockup and remove the refinement entries.

## R11 R26 | D2 layout confirmed

Recorded D2 in tracking/questions.md. docs/interface/workspace-review.html is a standalone design review with synthetic Personal and Development views. No runtime integration or authority changes. Validate with tools/check.py and git diff --check. Remove the review file and these D2 entries to roll back. Next review the layouts before D3.

## R11 R26 | Unified Workspace scope

Recorded D1 in tracking/questions.md. Design only. Keep the Observatory entry point. Next confirm D2 navigation. Verify with python -B tools/check.py and git diff --check. Roll back by removing these two D1 entries.

## 2026-12-19 | Phase 5 demonstration closed

R03.9, R04, R11-A, R20-B, R21-A/B, R26-A, R29-A, R30-A/B. [Evidence, measurements, limits and rollback](p5.md). Updated desktop/Chat.svelte, Observatory.svelte, Sky.svelte, Dashboards.svelte, trial.mjs, chat.css, build.mjs, tests and desktop README. Approved visual design at 46581e8. node desktop/build.mjs --test passed twice. The installed shell hash matched the compiled executable. Browser dashboard checks passed at three sizes. cargo fmt --check --manifest-path desktop/shell/Cargo.toml, python tools/check.py and git diff --check passed. Legacy external compatibility skipped. All dashboard data synthetic, Inbox disconnected, no native Gaming Profile enforcement or matrix changes. Next owner walkthrough and R32 voice readiness review.

## 2026-12-19 | Phase 5 demonstration authorised

Owner approved disposable checks of the four dashboards, scoped graph and list fallback, access denial and local rendering under simulated Gaming Profile. R11-A, R20-B, R21-A/B, R26-A, R29-A, R30-A/B. Use isolated synthetic examples, no live connections, system settings or new performance thresholds.

## 2026-12-19 | R03.9, R04 and R11-A design approved

Massa confirmed Review 02 with the original blue-green planet restored. Adopt the shared navigation, Observatory after sign-in, Galaxy artwork and reduced-motion options for the local prototype. This supersedes draft status of the visual design. Simulated data and controls in docs/interface are examples only. No new grants or changes to login policy. Preview walkthrough, checks and rollback recorded below. Next integrate with the local desktop.

## 2026-12-19 | R03.9 and R04 planet restored

Restored docs/interface/planet.png (Get-FileHash matched the supplied original and local V1), adjusted its 3:2 framing in atmosphere.css and updated the interface README. node target/restored.cjs passed 19 routes at five widths, orbit, pause and reduced motion. Inspected 1440 and 390 px previews. python tools/check.py and git diff --check passed. Local preview only. To reverse, use target/review02-planet.png and restore desktop width min(90%,clamp(1080px,132vh,1630px)), ratio 2 and phone position 74%. Await visual review.

## 2026-12-19 | R03.9 and R04 artwork preference

Owner selected the original planet for the second design preview. This replaces the Review 02 planet only. Retain its motion, glass styling and individual Galaxy scenes. Other design work deferred.

## 2026-12-18 | R03.9 and R04 design review 02

[Local draft](../docs/interface/README.md) updates index.html, preview.js, theme.css and planet.png, adding atmosphere.css and galaxies.png. All routes share lighting, a star field and glass surfaces. Galaxy art carries into chat. Motion is optional. No app, backend or matrix changes. Owner review pending.

Ran node --check docs/interface/preview.js and node target/review2.cjs in a disposable Edge profile. All 19 routes had content and no horizontal page overflow at widths 320, 390, 768, 1024 and 1440. Verified orbit movement, pause, emulated reduced motion, scope switching and separate simulated decisions. Visually inspected desktop, tablet and phone layouts. python tools/check.py and git diff --check passed. GPU load, physical phones and production accessibility remain unverified. Restore the five prior files from ignored target/interface-v1 and omit atmosphere.css and galaxies.png to return to review 01 while that local copy exists. Next collect visual feedback before implementation.

## 2026-12-18 | R03.9 and R04 visual amendment

Owner requested a second design exploration extending the reference's colours, lighting and sense of motion throughout the system. This supersedes limiting planetary styling to landing views. Maintain legible work surfaces and shared responsive navigation. Preview only, pending owner review.

## 2026-12-18 | Cross-client design review 01

R03.9, R04, R08–11, R17–22, R26, R28–30 and R32. [Design and walkthrough](../docs/interface/README.md) and local docs/interface/index.html, theme.css, preview.js and generated planet.png. Owner choices recorded below. No runtime dependencies or changes to installed apps. Draft awaiting review, separate from the pushed Phase 4 commit.

Ran node --check docs/interface/preview.js and a local disposable Edge harness (node target/ui-review.cjs, ignored). All 19 routes rendered with content and without horizontal page overflow at 320, 390, 768, 1024 and 1440 CSS pixels. Switched Galaxy by card and dialog, exercised artwork toggle and verified one simulated decision remained scoped in UI state. Reviewed wide and narrow Observatory and wide chat screenshots. python tools/check.py and git diff --check passed. No live auth, provider, PWA installation, physical phone, screen reader or production isolation test. No Phase 5 acceptance or matrix changes. Roll back by removing the draft docs/interface files and related design entries. Next review the sample journeys before implementing the shared shell.

## 2026-12-18 | R04-A navigation decision

Owner chose The Observatory after sign-in and shared navigation adapted to screen size across desktop and installable web. Applies to the proposed design. The installed desktop still opens chat.

## 2026-12-18 | R03.9 and R04 design direction

Owner requested a shared UI/UX proposal across apps and web apps, with cinematic planetary imagery on the home and Galaxy views and quieter work screens. Draft for review only. No approval of production controls or changes to installed clients.

## 2026-12-18 | Phase 4 experimental closeout

R08-A/B, R11-B, R12-B, R13-A/B, R20-B. [Evidence, commands, limits and rollback](p4.md) for experiments/p4-probe and contracts/phase-4.md. All four approved disposable checks passed, including two Windows release runs. Clippy unavailable. No production changes or matrix promotions. Next prepare the R03.9/R04 and Phase 5 design review.

## 2026-12-18 | Phase 4 approval

Owner approved P4-01 through P4-04 in contracts/phase-4.md and closure of the experimental phase on success. Synthetic data only, no production thresholds or live changes. R08, R11–13 and R20.

## 2026-12-18 | Checkpoint audit

R14-B, R21-B, R08-B and desktop Phases 1-2. Local HEAD and git ls-remote origin refs/heads/master matched at 786ea74. Shell launch copy matched the debug build by hash. Windows ACL metadata showed no unexpected allow principals on Chat, the profile and its database directory. Permissions backup present. No live database contents inspected. Debian Docker showed no labelled Phase 3 containers and no local CE lease remained. CE flow itself was not rerun.

Passed python -B desktop/test.py, python -B desktop/phase2.py, node desktop/archive.test.mjs and cargo test --locked --offline --manifest-path experiments/p3-connectors/Cargo.toml (12). Desktop isolation, encrypted history, selective import, cancellation, restart and local inference used synthetic data. cargo test --offline --locked --manifest-path desktop/shell/Cargo.toml -- --include-ignored --test-threads=1 returned nonzero. Identity, credentials/recovery and connected WebView passed. Legacy compatibility stopped at missing external fixture environment (NotPresent), inconclusive on this run. Phase 4 cargo run --release --locked --offline --manifest-path experiments/p4-probe/Cargo.toml exercised generation only.

Staged local Pi configuration fails strict JSON parsing at line 15. Keep outside public commits. No matrix changes. Rollback removes this entry only. Next review Phase 4 proposal. Live ERPNext remains deferred.

## 2026-12-18 | Phase 4 preparation

R08-B, R11-B, R13-B, R20-B. Prepared [isolated check proposal](../contracts/phase-4.md) and experiments/p4-probe with standard-library Rust fixture data, timing and a Windows measurement script. cargo build --release --locked --offline and powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File ./measure.ps1 confirmed 200000 generated rows with paired local IDs and distinct quantities across two Galaxies. Five generation samples on the second run had median 1277100 ns and p95 1342200 ns. The process finished before working set sampling. No performance claim for a procedure. No live app changes. Rollback removes the isolated harness and proposal. Proposed checks require confirmation before implementing affected behavior.


## 2026-12-18 | Phase 3 disposable CE checkpoint

R14-A.01 to 03, R14-B.02, R15-B.01 to 02 and R21-B. Added experiments/p3-ce, the ce_gate binary and Workflow scope to experiments/p3-connectors, and locked SHA-256 dependencies. [Commands, test design and cleanup](p3-ce.md). Ran cargo build --locked --offline --manifest-path experiments/p3-connectors/Cargo.toml --bin ce_gate and python -B experiments/p3-ce/run.py. The initial interactive run passed. A fresh instance answered readiness before draft registration succeeded. It returned 404 and was removed. Repeated with bounded draft-only retries and the complete scripted run passed.

Concurrent requests for one synthetic occurrence produced one CE run and one verified local receipt across a CE restart. Separate Rust processes denied competing owner, wrong scope, revocation, altered payload, mismatched output and version. An unsubmitted intent remained unresolved. The final flow was disabled. Verified zero labelled containers and no lease. The 12 offline connector regression tests, formatting, python tools/check.py and git diff --check passed.

No live integrations or product acceptance. Phase 3 simulation coverage now includes all five roadmap areas. Live ERPNext remains deferred. Remaining work includes durable production grants, active workflow recovery, destination verification and supported integration paths. Rollback removes the test harness and reverts the probe changes. Next safe step is owner review of a reversible low-risk Phase 4 optimisation and bounded delegation experiment.


## 2026-12-18 | Phase 3 CE preparation

R14-A and R14-B. Owner requested continuation. Confirmed Docker 29.10.2 and the P0-06 image digest for Activepieces CE 0.95.0 in Debian. The unprivileged WSL account still lacks Docker socket access. No permission changes. No authorization for external connections or real workflows.

Owner approved a disposable Debian Docker CE test with generated credentials and cleanup. AARVAK owns a synthetic trigger. Check duplicate suppression across restart, independent receipt verification and revoked request denial. This does not establish production retry policy.


## 2026-12-18 | Phase 3 offline source and Inbox checkpoint

R12-B.02, R15-A.02, R16-A.01, R16-B.03, R19-A.01 to 03, R23-A.02 and R24-B.03. Added [offline contract](../contracts/phase-3.md), [source grants](../experiments/p3-connectors/src/source.rs) and [Dispatch fixture](../experiments/p3-connectors/src/dispatch.rs) to the Rust probe. Split the deferred ERPNext question from GitHub connector authorization in questions.md.

Ran cargo test --locked --offline --manifest-path experiments/p3-connectors/Cargo.toml. All 12 tests passed including five new tests. Replaced grants blocked old reads. A reschedule produced one current source-linked item despite replay. Conflicting revisions were rejected. Only one approved repository reached the synthetic reader. Revocation blocked cached reads and notice collection. A simulated quiet period held two ordinary notices for one later batch. The exact approved exception was recorded once despite replay. No delivery was sent. cargo fmt --check, python tools/check.py and git diff --check passed.

The fixture trusts host-provided grant and exception decisions. State and deduplication are in memory only. No live services, credentials, schedules, UI changes, external task writes or product matrix promotion. Rollback reverts this checkpoint's probe modules and contract while retaining the ERPNext deferral. Next safe step is an isolated Activepieces CE duplicate-trigger and restart rehearsal after agreement on the check. Live ERPNext remains deferred.


## 2026-12-18 | Phase 3 sequencing amendment

Massa deferred ERPNext environment setup. This supersedes the previous next step for R25. Keep the synthetic stock probe as evidence. Resume hosting, version and scope questions only when ERPNext is reopened. Continue independent Phase 3 connector work. No live access authorized.

Owner approved all three [offline checks](../contracts/phase-3.md) for synthetic Notion task updates, exact Git repository scope and deduplicated Dispatch notices during simulated quiet hours. No real schedules, accounts or messages.


## 2026-12-18 | Phase 3 first connector checkpoint

R12-B.02, R16-A.01 and .04, R16-B.01 and .03, R25-A.04, R25-B.02 to .04. Added [read-only Rust probe](../experiments/p3-connectors/src/lib.rs), [synthetic checks](../experiments/p3-connectors/src/tests.rs), Cargo.toml and Cargo.lock. Run cargo test --locked --offline --manifest-path experiments/p3-connectors/Cargo.toml with dependencies cached. Seven tests passed. cargo fmt --check, python tools/check.py and git diff --check passed.

The in-memory document and ledger feeds had one match, one quantity difference, one document-only line, one ledger-only line and one exact duplicate. Different units and warehouses stayed separate. A disconnect retained only the last complete snapshot marked stale. Recovery refreshed it. Conflicting duplicates, missing cursor, cursor loop, mixed snapshot, oversized payload and malformed identifier were denied. Foreign scopes were denied before dispatch. Revocation at each fetch denied publication and cache reads. A new grant generation did not inherit the cache.

This is an offline simulation. The fixture assumes a stable snapshot, explicit terminal cursor and a single quantity per document line, item, warehouse and unit. Limits of 32 pages per feed, 128 rows and 64 KiB per page are fixture bounds. No live API, external account, real schema validation, POS continuity test, payment calculations or unit conversion. No installed app change or matrix promotion. Rollback removes experiments/p3-connectors and this checkpoint. Next confirm the ERPNext version, non-production target and permitted read scope before any real ERPNext work. Other Phase 3 connectors remain outstanding.


## 2026-12-18 | Phase 3 entry review

Owner requested continuing after the Phase 2 demonstration. python -B desktop/phase2.py passed on the latest tree in 15.92 seconds with native Pi inference, synthetic PostgreSQL and cleanup. node desktop/archive.test.mjs and python tools/check.py passed. Roadmap demonstrations covered. Manual memory use, deletion policy, engine comparison and independent recovery remain open. Start isolated R16 connector registration and permission boundaries using the previously approved synthetic read scope only. No real access.

Owner subsequently approved the disposable read-only ERPNext simulation for matches, mismatches, duplicate pages, stale data after disconnect, wrong Galaxy and revocation checks. No actual ERP account, reporting rules or write access.


## 2026-12-18 | Galaxy Memory Manager and selective ChatGPT import

R04-B.01, R09-B.02, R10-A.02 to 05, R10-B.02, R17-B.01 to 03. Added desktop/Library.svelte, Import.svelte, archive.mjs, src/library.rs, encrypted PostgreSQL revisions and scoped Tauri commands. Updated desktop builds, locks, chat guidance, tests and [usage and rollback notes](../desktop/README.md). The desktop stores manually saved notes and imported messages separately. Use in chat fills a draft. Automatic model retrieval and deletion semantics await owner direction. No primary engine selection or matrix promotion.

- python -B desktop/test.py passed on disposable Windows PostgreSQL after removing an unnecessary update lock. Checked stale edits, versions, search, encrypted storage marker, invalid batch rollback, duplicates, foreign scope and source denial, promotion, revocation of stale views and restart.
- node desktop/archive.test.mjs checked synthetic JSON, compressed split-name ZIP, alternate branch exclusion, hidden and tool filtering, cycles and invalid inputs. node desktop/build.mjs --test passed the connected desktop checks with generated credentials, JSON and ZIP, unchecked defaults, one-of-two selection, inert markup, duplicate skip, source opening, Galaxy switching and sign-out. Final hidden flow took 23.38 seconds. No actual archive, enrolled account or real conversations used.
- Limitations include manual recall, append-only history, exact substring search and bounded text-only previews. No guarantee for other export formats. The schema installs on next sign-in. Roll back by rebuilding e9c7af3 without deleting the library table. Next confirm retrieval and deletion behavior before adding either.


## 2026-12-18 | Desktop memory and selective import authorization

Owner requested implementation of Galaxy-specific Memory Manager followed by selective ChatGPT archive import. This supersedes the previous fixture-only boundary for those desktop features. No automatic processing of an actual archive or use of real conversations during testing.


## 2026-12-18 | Phase 2 disposable demonstration

R09-B.01 to 02, R10-A.04 to 05, R10-B.02 to 04 and R22-B.01 to 02. Added desktop/phase2.py and test-only desktop/src/phase2.rs via desktop/src/main.rs. Run python -B desktop/phase2.py after the desktop build. The native Windows check passed with temporary PostgreSQL and the pinned local Pi adapter. Two runs took 14.65 and 15.28 seconds inside the test runner. Temporary cluster cleanup passed.

Correcting a Monday fixture to Friday removed Monday from current Personal results while retaining the original version and a separate Development entry. English and Sinhala literal searches returned revision 2. Its citation opened. Foreign owner, foreign Galaxy, missing version and stale edit checks passed. A separate document revision preserved the original text. The local model extracted rows A and C. Rust independently verified membership, excluded the void row and computed 3 x 1200 + 2 x 350 = 4300 in fixture units. Incorrect selections, duplicate rows, model-supplied totals and overflow were rejected.

Limited to a synthetic fixed document format, connection-local test data and programmatic citations. No real archive, live memory writes, semantic search, product UI, cross-restart persistence or candidate benchmark. No selection of a primary memory engine or matrix changes. Rollback removes the two test files and test-only module declaration. Next choose the first memory workflow before using real data.


## 2026-12-18 | Storage and chat hardening

R17-B.01 to 03, R09-A.02 and R04-A.01. Tested desktop/storage-access.ps1 using Windows PowerShell 5.1 with process-only RemoteSigned. Disposable inheritance and rollback passed. Applied -Apply with AARVAK closed, backed up the root DACL and verified 1737 entries. Retained WebView app-container grants. No live chat read or live database connection. [Rollback and limitations](../desktop/README.md).

Added transaction scope and PostgreSQL row policies to desktop/src plus direct role checks in desktop/test.py. python -B desktop/test.py passed scoped and unscoped reads, foreign owner and Galaxy denial, transaction reset, rejected cross-scope insertion, Pi and restart checks. Policy installation on the real cluster occurs on next launch. Updated the model instruction and Chat.svelte to clarify local limitations and show inline emphasis and code as escaped text. node desktop/build.mjs --test passed including the hidden desktop check in 14.11 seconds. No guarantee of model compliance or live recovery. No matrix promotion. Continue the approved disposable Phase 2 demonstration.

## 2026-12-18 | Owner approval for storage hardening and Phase 2 tests

Restrict local chat storage to the current Windows account, SYSTEM and administrators after a disposable check, permissions backup and shutdown. Approved synthetic Phase 2 checks for memory correction, English and Sinhala retrieval, citations, versions and deterministic totals. No real archive ingestion or permanent memory policy.


## 2026-12-18 | Native Tauri desktop checkpoint

R04-A.01, R05-A.01, R09-A.02, R17-A.01 to 03 and R17-B.03. Replaced windows/bastion with desktop/shell, desktop/App.svelte and the Tauri channel in desktop/Chat.svelte. Updated build.mjs, chat.css, .gitignore, launch notes and links. Removed the WinForms application, runtime assemblies and old build tooling. The standalone historical Windows token experiment is outside the desktop build. Keep target/bastion/Aarvak.exe as the launch path. [Build, boundaries and recovery notes](../desktop/README.md).

- Ran cargo test compatibility -- --ignored twice using external, temporary version 1 and version 2 owner fixtures generated before retiring the prior executable. Both resumed the saved session, matched the protected key handoff digest and signed back in with different username case. Used synthetic records only. The migration needs no database rewrite.
- Ran node desktop/build.mjs --test. Rust tests rejected a simulated foreign SID, damaged owner, bad password, wrong username, revoked token, and missing or invalid chat keys over existing storage. The hidden Tauri test signed in with a temporary account, received a local Pi reply, switched to an empty Galaxy and signed out. Early harness exit was inconclusive. Changed event loop shutdown and removed the two leftover fixture directories and registry keys. The normal suite excludes the external compatibility fixture. Repeated after removing the managed libraries. The hidden test took 13.57 seconds end to end. The installed executable hash matched the Rust output. cargo fmt --check for the shell, python tools/check.py and git diff --cached --check passed.
- Compared owner registry ACL flags only. No real credential, session, conversation or database reads for this migration. Did not invoke real UAC setup, enrol another owner, benchmark against the old build or test production recovery. Existing storage ACL and shared-role findings remain open. No matrix promotion. Rollback by rebuilding f1ed378 separately with the app closed and preserving all data. Next verify ordinary launch from the original Windows account before further hardening.


## 2026-12-18 | Desktop supersession

Owner requested a fresh Rust and Tauri 2 desktop implementation with Svelte and removal of WinForms. This supersedes the C# UI and host choice. Preserve the single-owner Windows registration, account and chat key formats, sign-in preferences and scoped histories. Use synthetic tests only.


## 2026-12-18 | Read-only desktop access review

R17-A.01?02 and R09-A.02. Reviewed windows/bastion, desktop/src and live setup metadata with Get-Acl, Get-NetTCPConnection and host authentication method checks. Cluster initialized, loopback IPv4 only, SCRAM host entries, no pending directory or bootstrap file. An inherited development sandbox read grant extends to PostgreSQL files. No conversation, key or verifier inspection. Ran build.compile_app(test=True) in a temporary folder and all 38 standalone Windows checks passed. No live login, logout, restart or changes to ACLs. The app enforces Galaxy scope above a shared database role. Missing protected keys can currently trigger fresh key generation despite an existing cluster. Prioritize restricted storage permissions and a tested missing-key recovery path before sensitive use. No runtime rollback or matrix changes. Remove this note to revert documentation.


## 2026-12-18 | Phase 1 Windows initdb startup correction

R09-A.02, R17-A.02. The reported initdb popup likely came from the earlier stripped-environment probe. No normal chat directory or matching event timestamp was available to establish its origin. Disposable initdb runs reproduced 0xc0000005 without PATH and COMSPEC. Adding either alone succeeded. APPDATA or USERPROFILE alone did not help. desktop/src/storage.rs now supplies System32 and its cmd.exe for PostgreSQL child processes. desktop/test.py deliberately omits both inherited settings.

cargo build --offline --locked, desktop/test.py via Python runpy with Windows error dialogs disabled, and python -B windows/bastion/build.py --connected passed including restart, Pi streaming, hidden desktop send and logout. No real account or database changes. Roll back the two source edits and rebuild to return to the previous desktop environment handling. Next check is ordinary owner launch. No product matrix change.


## 2026-12-18 | Phase 1 local prototype checkpoint

R03.9-A.01?02, R04-A.01?02, R05-A.01?02, R09-A.02, R17-A.01?03. Connected windows/bastion to desktop/ Rust, SQLx, Svelte and restricted Pi. See [launch and storage notes](../desktop/README.md). Updated README and ignored build outputs. Real local text inference only. The [separate synthetic harness](p1-chat.md) demonstrates task budgets, approvals, receipts, verification and recovery. These controls are not connected to live actions. No matrix promotion or production acceptance.

- Ran cargo build --locked --offline in desktop and node build.mjs. python -B desktop/test.py passed native Windows Ollama streaming, duplicate suppression, three other empty scopes, stale refusal, cancellation, restart and interruption. A synthetic marker was absent from database files after shutdown and decrypted on restart. This is a spot check, not an encryption audit.
- python -B windows/bastion/build.py --connected passed the Bastion suite, protected key reuse, hidden Svelte keyboard send and local reply, logout, denied key access and cleanup. Used generated records only. No real owner login, WSL inference, external provider or model download. Early failures involved initdb input, stripped process settings, sandbox DPAPI and initial WebView navigation. Corrected and reran under Windows. Failed diagnostic attempts may leave temporary synthetic folders. Clippy unavailable in the installed toolchain.
- python tools/check.py, cargo fmt --check and git diff --check passed. Rollback to login only by closing the app, omitting the optional chat root argument in Window.Main and rebuilding. Preserve enrolled records, protected keys and local database. Next safe work is Phase 2 acceptance review for correction, bilingual retrieval, deterministic totals, citations and version history.


## 2026-12-18 — Local storage and test decision

Owner approved on-demand PostgreSQL under the Windows profile, Windows account protection for encrypted message text and separate histories for the four R03.9-A.01 Galaxies. Approved disposable checks cover restart, isolation, logout, cancellation and inference with the local model. Use the connected path for local text only. No ERP, external actions or live financial workflows.

## 2026-12-18 — Connected Phase 1 scope

Owner approved connecting the existing Bastion login to persistent local chat and the installed native Ollama model before declaring the phase complete. This supersedes the earlier synthetic-only boundary for that integration. Tests still use disposable identities and generated messages. No external providers, remote actions, user chat inspection or changes to the registered owner.

## 2026-12-18 — Phase 1 read regression

R12-B.02 and R21-B.01. Repeated python -B experiments/p1-read/run.py. Passed both phases and cleanup. This time dispatch won the concurrent cancellation race. The [read report](p1-read.md) records both observed outcomes. No behavioural change. Rollback removes this entry and the report clarification only.

## 2026-12-18 — Phase 1 synthetic demonstration

[Scope, evidence and reproduction](p1-chat.md) cover R03.9-A/B, R04-A, R05-A/B, R06-A, R09-A, R12-B, R15-A, R17-A, R18-A, R20-A, R21-B, R28-B and R32-A.04. Added experiments/p1-chat, tracking/p1-chat.md and protocol notes in contracts/phase-1.md. Updated README.md. Rechecked the 38 standalone Windows Bastion probes with a temporary test binary. No real owner state was used.

Ran npm.cmd ci --ignore-scripts --no-audit --no-fund --offline in the new experiment, cargo build --locked --offline, cargo fmt --check and repeated python -B experiments/p1-chat/run.py. Final integrated run passed the scripted Pi and browser checks, restored to a fresh cluster, confirmed worker exit and closed test listeners. No production grants, model downloads, voice activation or charges. python tools/check.py and git diff --check passed with Git line-ending warnings. No product matrix promotion. Sign-in remains separate from the synthetic chat grant. Rollback removes the new chat harness, report and matching documentation changes. Preserve the Bastion owner, previous fixtures and unrelated staged provider configuration. Review phase completion against backlog/roadmap.md before promotion.

## 2026-12-18 — Phase 1 remaining synthetic checks approved

Owner approved disposable checks for pinned scripted Pi streaming, reconnect, cancellation, racing synthetic reservations, stale approvals, receipts and isolated recovery. R05-A/B, R06-A, R12-B, R15-A, R18-A, R20-A, R21-B, R28-B and R32-A. No live accounts, inference spend, paid access or permanent business rules.

## 2026-12-18 — Phase 1 chat test authority

Owner approved the disposable local chat prototype and contract checks for two synthetic Galaxies, scoped switches, persistence and reconnect after restart, stale requests, foreign access and revocation. R03.9-A/B, R04-A, R09-A and R17-A. Real login and conversations remain separate.

## 2026-12-18 — Phase delivery and Bastion follow-up

The owner confirmed case-insensitive login works. R17-A.02 still needs a real Windows restart observation. The owner now requests a reviewed commit and push at the end of each completed phase. This supersedes the prior one-batch limit for completed phases. Check the remote and outgoing history, exclude private data, local provider configuration and unrelated changes, then verify the remote branch. A successful component test alone does not finish a phase.

## 2026-12-18 — Local Bastion session update

R17-A.02 and R17-B.03. Updated windows/bastion/{Owner,Session,Window,Tests}.cs, build.py and README.md, docs/SRS.md and tracking/questions.md. Version 2 uses an invariant uppercase username digest. Version 1 requires one exact-case login to cache protected spelling. Both check the existing password without case conversion. The encrypted local UI session is scoped to the Windows profile and owner record. Sign-out deletes it. No core or Galaxy authority, remote revocation or rollback protection against a restored user profile. [Launch and storage notes](../desktop/README.md).

python -B windows/bastion/build.py --test passed with synthetic accounts in isolated HKCU keys, including process relaunch, sign-out across windows, both username formats, wrong password case, tampering and owner replacement. Output target/bastion/Aarvak.exe SHA-256 1707C502F2A5DA1054668FDC894E59E0FD62DF135F0C5F6D2DE4D927B068B28A. No real login, owner modification, UAC or OS restart performed. python tools/check.py and git diff --check passed with line-ending warnings. No matrix promotion or publication. Next verify the owner's original-case login once and resume after a normal Windows restart. Rollback for an existing v1 owner requires signing out first, then restoring the preceding build. Do not downgrade a v2 owner to the v1 reader or delete the protected owner.

## 2026-12-18 — R17-A.02 owner amendment

Owner confirmed case-insensitive usernames and persistent local sign-in across app closure and Windows restart until explicit sign-out. This supersedes case-sensitive username matching and in-memory-only sign-in for Bastion. Passwords remain case-sensitive. The owner reported successful initial sign-in and reopening to the sign-in page on the previous build. No further sign-in or sensitive-action policies were approved.

## 2026-12-18 — Local Bastion username and password prototype

R17-A.01–03 and R17-B.01–03. Updated docs/SRS.md, tracking/questions.md and contracts/phase-1.md for the latest owner amendment. Added [Windows launch and rollback context](../desktop/README.md), Window.cs, Owner.cs, Store.cs, Tests.cs, app.manifest and build.py. Used the installed .NET Framework compiler 14.8.10001.0 and WinForms for this Windows-only UI and UAC helper to reuse the token experiment. No new runtime dependencies. The QR and OTP packages evaluated before the amendment were removed from the build cache. The Rust core is unchanged.

Ran python -B windows/bastion/build.py --test. After correcting compiler argument ordering and a WinForms name collision, the final run passed 24 checks including synthetic credentials, SID mismatch, damaged records, ACL inspection, interrupted publication, a competing write, replacement denial, cleanup, simulated UAC cancellation and form sign-in and sign-out. The host token reported limited split elevation. Machine owner key absent at preflight. No actual UAC, machine write, alternate Windows login or owner registration was performed. The disposable registry tests used HKCU. Real elevated ACL installation, recovery, throttling and core sessions remain unverified. No matrix change.

Output target/bastion/Aarvak.exe SHA-256 4DC6E0D96C98B40179499C054CC785D0CD03FB5126D27BF3362D98873BE4E4C7. python tools/check.py and git diff --check passed with line ending warnings. Before registration, rollback removes the wizard source and its ignored build output and reverts these implementation notes while preserving owner decisions and earlier identity work. Removing the executable after registration does not undo the owner record. No reset is authorised. Next owner-operated check is first setup followed by ordinary relaunch. No push for this batch.

## 2026-12-18 — Owner amendment to R17-A.01–03

The owner now requires simple AARVAK username and password sign-in. This supersedes the earlier password plus TOTP first requirement and the requirement to confirm TOTP during registration for the current local prototype. Defer TOTP and passkeys. No proposed 15–128 character or five-attempt delay rule was adopted. Retain one-time UAC authorisation. Require the same Windows account for the elevated step and stop on mismatch. Historical fixtures remain evidence only. No automatic migration of existing accounts.

## 2026-12-18 — R17-A.01–03 one-time setup approval

The owner approved one-time administrator authorisation through Windows UAC for initial AARVAK setup. This resolves the preceding designation decision. Keep everyday login unelevated. The Windows password and PIN stay with Windows. No authority to collect them, enrol the owner on their behalf, publish this work or change machine settings during testing.

## 2026-12-18 — Windows token comparison verified

R17-A.01, R17-B.01–03. Added experiments/p1-enrol/IdentityProbe.cs and identity.py. [Evidence and limitations](p1-enrol.md) include the two successful python -B experiments/p1-enrol/identity.py runs and successful python -B experiments/p1-enrol/run.py regression. The current user can issue a matching replacement record. Independent designation authority remains unresolved. No owner registered, no Windows settings changed, no product matrix update. Next agree on how to provision the protected designation. Rollback removes only the two new probe files and corresponding tracking additions. Preserved staged Pi configuration. python tools/check.py and git diff --check passed.

## 2026-12-18 — Temporary Windows identity check authorised

For R17-A.01 and R17-B.03 the owner authorised a current local Windows account token comparison against a temporary protected record, mismatch and tamper rejection, and cleanup. Never print or commit account names or SIDs. This does not authorise real owner enrolment.

## 2026-12-18 — Isolated owner enrolment

[R17-A.01–03 and R17-B.03 evidence](p1-enrol.md) covers experiments/p1-enrol and its Cargo.lock. Fixed an initial composite foreign key error in the disposable schema. Two final python -B experiments/p1-enrol/run.py runs passed with independent generated inputs, including forced process exit, database restart and simultaneous setup. cargo fmt --manifest-path experiments/p1-enrol/Cargo.toml --check passed. No real Windows identity or credentials used. No product matrix change. Next verify local Windows token binding and protected designation independently before considering real setup. Rollback by reverting the enrolment commit, preserving decision history and the shared Cargo cache. Publication scope is the reviewed master commits only. Exclude local provider files.

## 2026-12-18 — Owner approval for isolated enrolment and this push

R17-A.01–03 and R31-B.03. Owner approved synthetic Windows identities, generated credentials, wrong identity and TOTP cases, interrupted setup, restart and competing enrolments. No real enrolment. Owner explicitly authorised pushing the reviewed changes to the current public origin, superseding the preceding publication hold for this batch only. Exclude the staged Pi provider configuration. No change to future private deployment requirements.

## 2026-12-18 — Reviewed local checkpoints

R17-A.01–03 and R31-B.02–03. Owner reports Windows password and PIN configured. No credential inspection or real enrolment. On master, commits a50f7c8 and 48f25c1 checkpoint the Phase 0 evidence and Phase 1 scoped read. Excluded the pre-staged experiments/p0-02/pi/models.json from both commits. It failed strict JSON parsing and contains provider configuration. Preserve it locally. GitHub metadata reported public visibility for origin. Hold publication pending clarification of the private-repository requirement.

Repeated npm.cmd test --prefix experiments/p0-08 and python -B on experiments/p1-read/run.py and experiments/p0-05/{run,age_probe,bao_probe}.py. All passed. python tools/check.py, git diff --check origin/master..HEAD and the provider path history check passed. No live grants exercised. Rollback by reverting the checkpoint commits newest first in a clean worktree after preserving unrelated staging. Next verify the synthetic enrolment boundary.

## 2026-12-18 — R17-A.01–03 first enrolment decision

Owner chose Option A, superseding the initial enrolment hold. Use a local setup command under the designated local Windows account. Create the AARVAK password, confirm TOTP and close first registration. No Microsoft account or email required. Updated tracking/questions.md and docs/SRS.md. No identity data collected, setup implemented or account enrolled. Next test the designated account boundary, interrupted enrolment and duplicate setup in isolation. Rollback removes only this documentation change if superseded. Checks: python tools/check.py and git diff --check.

## 2026-12-18 — Phase 1 disposable scoped read passed

R03.9-A/B, R09-A.02, R12-B.02, R17-A.01–03 and R21-B.01 exploration. [Fixture and results](p1-read.md) cover experiments/p1-read, contracts/phase-1.md and the owner's approved local subset. Updated docs/SRS.md and tracking/questions.md for the R17 preference, retaining the original clause for traceability. The owner's preferred login method is resolved. Initial enrolment authority is still open. No matrix promotion.

Generated Cargo.lock and built with cargo build --locked. The first harness run failed on a numeric Windows environment value. Converted the ephemeral port to a string. Two subsequent python -B experiments/p1-read/run.py runs passed, including the final added restart denials. Installed missing rustfmt 1.11.0-stable via rustup component add rustfmt. cargo fmt --manifest-path experiments/p1-read/Cargo.toml --check, python tools/check.py and git diff --check passed. No live credentials or ERP. Rollback removes only the new p1-read experiment, report and matching implementation notes. Keep shared Cargo cache, existing staged files and owner decision history. rustup component remove rustfmt is optional if no longer used. Next resolve first owner enrolment authority before implementing authentication.

## 2026-12-18 — First Phase 1 fixture authority

Owner approved the disposable scoped read implementation and tests under contracts/phase-1.md using only synthetic sessions and two Galaxies. Cover retry conflicts, cancellation, revocation, restart and independent readback. No real authentication or ERP access.

## 2026-12-18 — R17-A.03 supersession

The owner chose password plus TOTP first even after passkey enrolment, with the enrolled passkey offered as an alternative. This supersedes any passkey-first wording and resolves the login preference hold. No change to step-up or recovery requirements. This decision does not establish working authentication.

Current state — Phase 0 local review complete. [P0-10](p0-10.md) records provisional choices. GPU release was unmeasured. External CE management support is unresolved. The [product subscription catalog](pi-subscriptions.md) remains inactive. No production capability is enabled.

## 2026-12-18 — Phase 1 prototype choices

Drafted [phase-1.md](../contracts/phase-1.md) for R03.9-A/B, R04-A.01, R09-A.02–03, R12-B.02, R17-A and R18-A.02–03. Next resolve R17-A.03 and confirm acceptance for the first integration slice. No sign-in or production work implemented. python tools/check.py and git diff --check passed. Rollback removes only the proposal and corresponding progress text. Keep owner decisions as history.

Owner approved native Windows Ollama, Svelte for the first UI and Debian Docker for isolated CE testing provisionally for a local Phase 1 prototype. This supersedes the P0-10 decision hold for these three choices only. R29-A.02, R31-A.02 and R14-A.01. Policy engine, vault and live automation remain open. Recorded in docs/decisions.md and tracking/p0-10.md. Revisit these choices with integrated evidence before release.

## 2026-12-18 — P0-07 placement and P0-10 review

R20-B.02, R29-A.02, R30-B.04 and R31-B.02–04. Ran python experiments/p0-07/bench.py windows and wsl separately. Both passed CPU inference, simulated unload and resume with the approved read-only model. [Measurement report](p0-07.md) records commands, limits, cleanup and rollback. Windows resume 4.625 s and WSL2 Docker resume 39.188 s. No running fixture or volume remains. Docker cache retained. P0-10 collects ADR proposals, unresolved evidence and release impact. Next confirm provisional choices before promotion. Rollback removes only these reports, associated experimental files and progress edits, preserving pre-existing work. python tools/check.py and both working and cached git diff --check passed with line-ending warnings.

## 2026-12-18 — Phase 0 independent checks

R04-A.01, R18-A.02–03, R31-A.02 and R28-B.04, R29-B.01. [P0-08](p0-08.md) and [P0-09](p0-09.md) passed their approved synthetic checks. See reports for files, pins, limits, commands and rollback. Rechecked npm.cmd test --prefix experiments/p0-08, python -B experiments/p0-09/restore.py, python -B experiments/p0-04/run.py, python tools/check.py and git diff --check. All passed with Git line-ending warnings. Git staging changed independently during testing. Preserve the current index. No product matrix updates.

## 2026-12-18 — P0-08 and P0-09 authorisation

Owner approved both disposable backlog experiments as written. No framework decision, recovery threshold or production policy.

## 2026-12-18 — P0-06 results and P0-07 authorisation

[P0-06](p0-06.md) passed the local checklist. R14-A.01–02 and R31-B.01–02 evidence, commands, limits and rollback are in that report. For R20-B.02, R29-A.02 and R30-B.04 the owner approved both Windows and disposable WSL2 Ollama benchmarks now using only the existing 9B model read-only, one short synthetic prompt, unload and resume. No new model downloads.

## 2026-12-18 — P0-06 owner confirmation

R14-A.01–02 and R31-B.01–02. Owner approved the backlog P0-06 checklist. Send the same synthetic occurrence twice and record observed behaviour without defining a duplicate suppression rule.

## 2026-12-18 — P0-06 PowerShell access check

R29-A.02, R31-B.02. Get-Command docker found no Windows command. From PowerShell, wsl.exe -d Debian --exec docker --version returned 29.10.2. Ordinary docker ps was denied at the socket and sudo -n required a password. As Debian root, docker run --pull never --rm --network none hello-world passed and docker ps showed no running containers. Verified temporary function resolution only, skipped interactive password entry. No profile or permission changes. R14-A.01 remains pending. Next run the pinned disposable Activepieces CE flow checks before advancing to P0-07. Rollback removes this entry only.

## 2026-12-18 — P0-06 Docker installation

R29-A.02 and R31-B.01–02. Supersedes the missing guest and engine findings. Owner installed Debian and authorised Docker. wsl -l -v and /etc/os-release confirmed Debian 13.5 running on WSL2 with systemd. Added curl, CA prerequisites and signed Docker trixie stable apt source. apt-get install --no-remove --no-install-recommends and dpkg-query -W verified docker-ce and docker-ce-cli 5:29.10.2, containerd.io 2.4.3, docker-buildx-plugin 0.39.1 and docker-compose-plugin 5.8.1 (all suffix -1~debian.13~trixie). Docker service and socket enabled in Debian. docker compose version passed. docker run --rm --network none hello-world exited zero, image digest sha256:8c1bdbe92e92a6c632bd8ece95b3547a40c7607df1e44fd91f649a030a4abdd1 cached. No group grant. No matrix change. Next test pinned disposable CE. P0-07 timings and restart untested.

Rollback if unused after checking dependencies and data. Remove the cached test image, stop docker.socket and docker.service, apt remove the five listed packages, remove /etc/apt/sources.list.d/docker.list and /etc/apt/keyrings/docker.asc and refresh apt. Preserve Debian, shared dependencies and data.

## 2026-12-18 — P0-04 through P0-07 installation audit

Windows fixture recheck (R31-A.01–02, R12-B.02, R17-B.03). Python ran experiments/p0-04/run.py and experiments/p0-05/{run,age_probe,bao_probe}.py. All four exited zero, including disposable database restart and cleanup, revocation at dispatch and isolated recovery.

R29-A.02 and R31-B.01–02. Owner delegated runtime selection. Choose Docker Engine with Compose inside Debian WSL2 for the local trial, following the [Activepieces Docker route](https://www.activepieces.com/docs/install/options/docker) and [Debian packages](https://docs.docker.com/engine/install/debian/). No second engine or Desktop needed. This resolves the previous open runtime choice only.

Host profile checks with wsl --version, --status and -l -v found WSL 3.0.5.0, default 2 and zero distributions. Get-AppxPackage, registry, PATH and standard storage checks found no Debian package or guest disk in those locations. Docker absent from checked paths and app entries. Staged Podman 6.2.1 machine list empty. Loopback Ollama /api/version and /api/tags reported 0.40.23 and one model. P0-06 and guest comparison blocked. Native timing skipped. No inference, CE run, matrix change or installation. Next confirm fresh Debian setup or recover a known prior disk, verify guest boot, then pin and smoke-test Docker before CE. Roll back by removing only this progress entry.

Earlier checkpoint — P0-01 through P0-06 and P0-08 through P0-09 had local evidence. The WSL2 comparison was still pending then.

Append a dated entry with task and clause IDs, owner-confirmed criteria, branch or revision, work performed, commands, observed outcomes, evidence locations, skipped checks, risks, cleanup or rollback, open questions and next independent step.

## 2026-12-17 - Local Git object-format conversion

Scope: N/A; source-control compatibility only. No AARVAK product scope or matrix clause changed.

The source repository at `C:\Projects\Aarvak` remains on SHA-1 at `master` (`3415299`). Its GitHub remote advertises SHA-256 and has no refs. After owner approval, cloned the empty remote into `C:\Projects\Aarvak-sha256` and transferred the two local commits with `git fast-export --all | git fast-import`.

Verification: destination reports SHA-256 and contains two commits. Tracked paths, committed blob contents, authorship, timestamps and messages match the source; commit IDs were rewritten. The source remains unchanged. `py -3 tools/check.py` passed (32 sections, 64 groups, 236 clauses, 64 draft checks and 10 Phase 0 tasks; no live tests).

Limit: no push was performed; `origin/master` is still absent. The converted clone's upstream will become valid after a successful push.

Rollback: retain the original SHA-1 repository. If the converted copy is not wanted, remove only `C:\Projects\Aarvak-sha256`; no remote changes have been made.

Next safe step: owner reviews the converted clone and explicitly authorizes any push.

## 2026-12-17 — P0-01 and Phase 1 readiness

Reviewed on `master` at `1adbe45`. Scope includes R05-A/B, R29-A.01–02, R30-A.01 and R31-A.01–02. See [readiness review](phase-1-readiness.md) for the proposed Phase 1 walkthrough, open decisions and synthetic request-to-receipt trace. Local host observations are in ignored `tracking/environment.local.md`. No new acceptance criteria or product decisions were approved. No matrix status changed.

Read the baseline, SRS, scope, decisions, proposed architecture, contracts, backlog and tracking files. PowerShell `ConvertFrom-Json` and `Group-Object` checks found matching phase and package references across 64 groups, 28 packages starting in Phase 1, 64 proposed scenarios and 236 untested clauses. `py -3 tools/check.py` passed on the host and `python tools/check.py` passed in the workspace. These check documentation and synthetic examples only.

`Get-Command`, `Get-CimInstance` and version queries recorded the host inventory. Rust and Node were unavailable on PATH. WSL reported it was not installed. Native build readiness is unconfirmed and WSL2 comparison is blocked. P0-02 through P0-10 remain unexecuted. No installs, live integrations, model calls, performance tests or restores were attempted.

`git rev-parse --show-object-format` and `git branch -vv` show this checkout uses SHA-256 and has a local tracking ref for `origin/master` at the same commit. The conversion entry above is historical. No remote query or push was performed.

Rollback by removing this entry, restoring the prior status line and removing only the two new review files. Preserve the earlier conversion entry. Next confirm the proposed P0-02 mock check and resolve toolchain availability before building. Review evidence and material gaps in P0-10 before Phase 1.

## 2026-12-17 — P0-01 recheck and P0-02 prerequisite hold

On `master` at `1adbe45`, rechecked P0-01 against `START.md` and `backlog/phase-0.md` for R29-A.01–02, R31-A.01, R05-A.01 and R21-B.02. Owner requested a pause before any download. No acceptance or scope change.

`python tools/check.py` passed. Additional in-memory Python assertions matched the request fields, action, SKU, event envelope, task ID, receipt fields and four synthetic decisions in `contracts/examples.json` to the [paper trace](phase-1-readiness.md#p0-01-paper-trace). The fixture supplies no ledger data for independent verification. No product test or matrix change.

Host `Get-CimInstance` confirmed the previous inventory. `Get-Command` and `Test-Path` found no usable Rust or Node toolchain or native Windows build prerequisites in the locations checked. Details in ignored `tracking/environment.local.md`. P0-02 mock blocked before build. Real Pi and later experiments untested. No downloads, installs or settings changes.

Resume when the owner specifies how to supply the tools. Verify availability and confirm the [proposed mock criteria](phase-1-readiness.md#next-decision) before implementation. Rollback only this entry, the status line change and the local inventory recheck section.

## 2026-12-17 — P0-02 Windows development tools

On `master` at `1adbe45`, the owner lifted the download hold for Rust, Cargo, Node.js, npm and TypeScript and requested discovery only for MSVC and the SDK. R29-A.02, R31-A.01 and R31-B.01 preparation only. No matrix changes or mock acceptance decisions.

Verified installer and archive SHA-256 values with `Get-FileHash`. Used `rustup-init -y --profile minimal --default-host x86_64-pc-windows-msvc --default-toolchain stable`, the official Node LTS ZIP and `npm install --save-exact --package-lock-only typescript@7.0.2` followed by `npm ci` with scripts disabled. Retried rustup with its required filename prefix and used Node to validate npm's lockfile after PowerShell rejected the empty root key. See [versions](versions.tsv) and ignored `tracking/environment.local.md` for pins, paths and outstanding advisory reviews. These are local development tools. No application dependencies were added.

A fresh PowerShell process with the persisted PATH resolved all five version commands under unchanged Restricted policy. On host and sandbox, `tsc --strict --target es2022` and Node ran a disposable sample, and `tsc --strict --noEmit` rejected a string assigned to a number (TS2322). `cargo check --offline` passed. `cargo build --offline --locked` failed with exit 101, linker link.exe missing. Registry and local filename searches could not establish a usable SDK or MSVC installation. Inaccessible paths remain inconclusive. P0-02 mock and real Pi untested.

Scratch projects and temporary downloads removed. To roll back, first check for subsequent use, then uninstall this new rustup installation with `rustup self uninstall`, remove just the two new Node and TypeScript version directories and their user PATH entries, and revert this task's tracking edits. Next verify the owner's MSVC and SDK findings by repeating the offline build before the proposed mock.

## 2026-12-17 — P0-02 portable toolchain in progress

R29-A.02 and R31-A.01/B.01, master at `1adbe45`. WinGet verified and installed `JonathanMarler.msvcup` version `2026_11_19` for this user. Started `msvcup install <kit> autoenv msvc-14.44.17.14 sdk-10.0.26100.18 --channel vs17-release --manifest-update-off` under local Programs in Aarvak-MSVC. All 95 URLs and hashes in the adjacent lockfile matched Microsoft's manifest. A separate prefetch was stopped after file sizes differed from the manifest. The sample SHA-256 matched. Removed the four partial prefetch files.

At 19:14 local time `Get-Process msvcup` still showed the installer running. The SDK, compiler and Rust link are unverified. `winget show` identified Microsoft.VisualStudio.BuildTools 18.13.2 as a separate bootstrapper using Visual Studio Installer. Reviewed the command only. No second install or matrix change. Check the portable process and verify a native build before proceeding. Rollback after the process exits by removing only this new kit and lockfile and using `winget uninstall --id JonathanMarler.msvcup -e` if no longer needed.

## 2026-12-17 — P0-02 portable download stopped

R29-A.02 and R31-A.01, master at `1adbe45`. Matched the AARVAK install command and start time before `Stop-Process`. Confirmed exit with `WaitForExit` and zero remaining `msvcup` processes with `Get-Process`. Retained the partial kit, lockfile, cache and manager for a possible retry. No Microsoft bootstrapper was launched. Only this log changed in the repository. Native builds remain blocked. Confirm the installation route before retrying the recorded command or switching installers, then verify linking.

## 2026-12-17 — P0-02 owner decision and native verification

On `master` at `1adbe45`, the owner selected "Approve the offline P0-02 mock test" for R05-A.01–02, R05-B.01–02 and R31-A.01. Stream one Rust to TypeScript mock turn with one synthetic `stock.read` result, cancel a second in-flight turn, and fail on a surviving worker or a proposal after cancellation acknowledgement. Record ordered redacted events, timing and exit status. No downloads, live services, product policy or real Pi run authorised by this decision.

The owner's Microsoft installation supersedes the stopped portable setup for testing. `vswhere` found both requested components, a complete Build Tools 2026 installation and no reboot requirement. Temporary x64 probes passed `cl /std:c++17 /W4 /WX`, `link` against kernel32, Win32 execution and `rc`. `cargo check --offline` and locked offline debug and release builds automatically found the linker. Both executables ran Node on strict TypeScript output. A deliberate type error produced TS2322. Corrected an initial relative executable path in the probe and removed disposable builds. No machine settings changed.

## 2026-12-17 — P0-02 offline evidence

Same revision and scope as above, plus R31-B.01. Added the isolated Rust crate, Cargo.lock, worker.ts and run.py in `experiments/p0-02`. Updated `tracking/versions.tsv` and local inventory. Fixed an initial runner syntax error and reproduced Node exit 134 with an empty environment. Passing SystemRoot alone resolved Windows crypto startup.

Ran `python experiments/p0-02/run.py` twice from fresh temporary builds after the final edits. Both passed the approved baseline and five deliberate failure checks with all direct worker exits observed. See [ordered events, timings and limits](p0-02-mock.md). `python tools/check.py` passed. No downloads, model calls, charges or live data. No whole SRS clause verified, so the product matrix remains unchanged.

The real Pi run is blocked pending a pinned package and permitted model. Pi was absent on the checked PATH. P0-03 and later experiments were not run. Next confirm the Pi source, permitted model and download authority for the same synthetic test. Roll back by removing only the new experiment and evidence and reverting this task's tracking edits. Leave the owner's toolchain and unrelated work intact.

## 2026-12-17 — P0-02 Pi experiment approval

The owner approved the pinned Pi download and local test for R05-A.01–02, R05-B.01–02 and R31-A.01. Use Pi Agent Core and Pi AI 1.10.0 with their dependencies in an isolated experiment and the existing local Ollama 9B model only. Repeat the synthetic scoped read and cancellation checks. This supersedes the download hold for these packages only. No other models, real data, cloud accounts, commits or pushes are authorised by this decision.

## 2026-12-17 — P0-02 Pi evidence and Git review

On `master` at `1adbe45`, same scope plus R31-B.01. Added `experiments/p0-02/pi/`, its npm lockfile and [Pi evidence](p0-02-pi.md). Updated the version register, readiness note, ignored inventory and experimental build exclusions. The initial local Pi test succeeded. Added explicit worker permission checks, transcript limits and a pinned package check, then repeated twice including a clean offline install. Both final runs returned one fixture result, acknowledged cancellation and left no direct child or loaded model. The model tag and digest are recorded locally.

Checks included `npm ci --ignore-scripts`, `npm audit --package-lock-only`, `python experiments/p0-02/run.py`, `python experiments/p0-02/pi/test_gate.py -v`, the digest-selected Pi runner, `git diff --check` and `python tools/check.py`. The mock and seven offline gate cases passed. The advisory check reported zero known vulnerabilities and npm reported one deprecated transitive dependency. Reviewed tracked edits and untracked files including lockfile integrity, sensitive strings and exclusions. No staging, commit or push. No entire product clause was demonstrated. Matrix unchanged.

Rollback by removing only the isolated Pi directory including its local dependencies, Pi evidence and corresponding tracking and ignore edits. Leave the existing Ollama installation and model intact. P0-03 remains untested. Proposed next test on a disposable scoped fixture — allow one permitted read, then deny a foreign scope, a grant revoked before dispatch, an unregistered tool and a forbidden worker write. Require persistent denial records and byte-identical protected files. Obtain owner confirmation before implementing.

## 2026-12-17 — Provider choices and P0-03 approval

On `master` at `033edd7`, the owner identified ChatGPT Plus for architecture, complex engineering and debugging, GitHub Copilot for implementation, refactoring and alternative models, and the Codex application for use with Pi. Under R06-A.01, R06-A.04, R07-A.04 and R20-B.01 the owner approved registration and offline tests only. These preferences grant no routing, authentication, external data access, overage or account use. The previous local Ollama test remains local.

Under R05-B.02, R12-B.02, R17-B.01–02 and R21-B.01 the owner approved the offline P0-03 test. Allow one scoped synthetic read. Deny a foreign scope, a grant revoked before dispatch, an unregistered tool and a direct worker file write. Verify persistent records and unchanged protected files. No download or cloud account is required.

## 2026-12-17 — Offline subscription registration and P0-03 results

Same revision and scope as the preceding decision. Added `subscriptions.ts` and `check-subscriptions.ts` under `experiments/p0-02/pi/`, the Rust gateway, scripted TypeScript worker and Python runner under `experiments/p0-03/`, and the evidence linked above. Updated `tracking/phase-1-readiness.md`. Reused Pi 1.10.0 without changing the lockfile. No accounts, tokens, model calls or new installs were used.

Strict TypeScript checks and the permission-restricted Node catalog check passed. A network-enabled configuration was rejected. Two fresh runs of `python experiments/p0-03/run.py` each produced one scoped result and four denials with intact protected files. Duplicate, cancellation and unavailable storage checks passed. Reran `python experiments/p0-02/pi/test_gate.py -v` and `python experiments/p0-02/run.py` successfully. `python tools/check.py` and `git diff --check` passed. No full product clause was established. Matrix unchanged.

Disposable builds were removed. Rollback by removing only this task's new experiment files and evidence and reverting its tracking edits. P0-04 was not run. `Get-Command` found no PostgreSQL, Docker or Podman tools on the checked PATH. Standard Program Files paths lacked postgres.exe and vector.control. Confirm a disposable environment and acceptance checks for two scoped Galaxies, filtered vector retrieval, restart, duplicate delivery and clean reseeding before proceeding. No download authorised.

## 2026-12-17 — Tool versions and Pi development handoff

On `master` at `033edd7`, reviewed R05-A.01–02, R26-A.01–03 and R31-B.01 preparation. Added [pi-handoff.md](pi-handoff.md) and updated this log. Used version commands, `Get-Command`, `vswhere`, installed package and catalog metadata, and public release and registry queries. Python, npm and rustup have newer stable releases. The active SDK matches the newest 26100 tools. The unused msvcup registration matches WinGet. A follow-up upstream label check was blocked by automatic review quota.

The Pi SDKs are current. The separate CLI was not found. No software changed, no model or login was used, and the proposed CLI setup and P0-04 remain untested. No matrix change. `python tools/check.py`, `git diff --check`, local link checks, sample JSON parsing and PowerShell syntax checks passed. Next review the pending local checkpoint and seek permission before downloading the CLI or using a model for project review. Roll back only this entry, its status link and the new handoff file.

## 2026-12-17 - Stable tool versions and Pi CLI transition review

Scope: R05-A.01-02, R31-A.01 and R31-B.01; tool readiness only. Reviewed on `master` at `033edd7`, including the current P0-02/P0-03 evidence and recorded provider decision. No product decision, install, sign-in, model call, source-code change or matrix update.

Observed the recorded project tools at Rustup 1.29.3, Rust/Cargo 1.100.1, Visual Studio Build Tools 18.13.2, Windows SDK 10.0.26100.0, Node 26.15.0/npm 11.21.3, TypeScript 7.0.2, Pi Agent Core/Pi AI 1.10.0, Python 3.12.3, Git 2.56.1.windows.2 and Ollama 0.40.23. Compared against the official [Rust stable manifest](https://static.rust-lang.org/rustup/release-stable.toml), [Node release index](https://nodejs.org/dist/index.json), [npm registry](https://registry.npmjs.org/npm/latest), [TypeScript registry](https://registry.npmjs.org/typescript/latest), [Pi package registry](https://registry.npmjs.org/%40earendil-works%2Fpi-agent-core/latest), [Python downloads](https://www.python.org/downloads/), [Git for Windows releases](https://github.com/git-for-windows/git/releases/latest), [Visual Studio release notes](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-notes), [Windows SDK downloads](https://learn.microsoft.com/en-us/windows/apps/windows-sdk/downloads) and [Ollama releases](https://github.com/ollama/ollama/releases/latest).

Updates are available for Rustup (1.29.4), Node LTS (26.15.1), npm (12.2.3), Python (3.15.3; 3.12 maintenance branch 3.12.16) and Windows SDK (10.0.28000.3231). Installed Rust/Cargo 1.100.1, TypeScript 7.0.2, Pi libraries 1.10.0, Git 2.56.1.windows.2, Ollama 0.40.23 and Build Tools 18.13.2 match the latest stable versions checked. The exact MSVC toolset servicing level was not independently compared. No updates were applied. These version checks do not replace dependency-security or compatibility reviews.

The project has Pi Agent Core and Pi AI libraries, not the Pi coding CLI. The official `@earendil-works/pi-coding-agent` 1.10.0 package is available and its Node requirement is met, so a separate CLI pilot is technically possible. The current PowerShell process does not resolve Node, npm, TypeScript or Rust from `PATH`; absolute-path checks succeeded, and Node/npm/TypeScript commands succeeded when Node was added to the process-only `PATH`. The persisted user `PATH` contains the Node and Cargo locations, so restart VS Code/terminals and recheck command resolution before relying on them.

The existing Pi subscription catalog is offline metadata only. Earlier approval covered registration and offline checks, not installing the coding CLI, account sign-in, cloud model calls or routing repository data to a provider. The Pi CLI has file and shell tools, so an authorised pilot should use a separate worktree and synthetic task, review its diff, and keep extensions/MCP/provider routing off unless specifically granted. The next recorded product step is still to resolve a disposable PostgreSQL/pgvector environment and P0-04 criteria; changing the coding assistant does not clear that prerequisite.

No P0 test was rerun for this advisory review. After this documentation update, run `python tools/check.py` and `git diff --check`. Rollback is removal of this entry only. Next safe step: owner confirms whether to install the pinned Pi coding CLI, and separately names the permitted provider/model and data scope for a pilot. Keep the existing P0-04 environment question open.

## 2026-12-17 — Pi CLI and local Ollama profile

On `master` at `033edd7`, the owner reported installing the CLI and requested verification and local Ollama configuration. R05-A.01, R26-A.01 and R31-B.01 preparation only. This supersedes the earlier missing CLI status. No cloud sign-in, external routing or product changes authorised.

`npm.cmd prefix -g`, package metadata and `pi.cmd --version` confirmed the global MIT-licensed CLI 1.10.0. The installed dist/bundle/cli.js SHA-256 was `e79626f2dd6f94aa45d30f3fa63cd84319a6eefcd150b353cfaf274366926774`. This is a local observation without a project lockfile or independent integrity review. Ollama's loopback /api/tags digest matched the private inventory and /v1/models listed the same tag. A default-profile help probe hit a sandbox lock error. Created fresh models.json and settings.json under %LOCALAPPDATA%\Aarvak-Pi\agent and updated the [launch guide](pi-handoff.md). Offline `--list-models ollama` and RPC `get_state` confirmed default selection at 127.0.0.1:11434/v1 with 32768 configured context tokens. Read tool only by default. No inference or project prompt tested. `ollama ps` showed no loaded models. No matrix change.

Rollback by omitting the agent directory flag and retaining the original profile. Remove the new profile only after checking for subsequent data. Next try a synthetic chat before granting repository review. P0-04 remains pending.

## 2026-12-18 — Developer profile check

On `master` at `033edd7` for R06-A.01 and R26-A.01, the owner confirmed local chat works and reported adding three subscription routes. With `PI_OFFLINE=1`, `pi.cmd --agent-dir <profile> auth check --provider <id> --no-refresh` returned ready for openai, openai-codex and github-copilot in the standard Pi profile, and not_ready for all three in the dedicated AARVAK profile. The latter defaults to Ollama and the read tool. This describes local CLI status only. The product catalog remains inactive. No live provider requests, permission changes or matrix updates.

Only this log changed for this check. Remove this entry to roll back. Keep profiles separate pending a routing decision. Next review the pending Git changes, preserve them in a local checkpoint and use the local Pi handoff to propose P0-04. Downloads and cloud use remain on hold.

## 2026-12-18 — Local model in the default Pi picker

R06-A.01 and R26-A.01, master at `033edd7`. The owner reported Ollama missing from the default picker. Confirmed the default profile lacked models.json and the local /v1/models endpoint listed the configured model. Copied only the verified Ollama models.json into the default Pi agent directory with overwrite disabled. The dedicated profile remains separate. Offline `pi.cmd --list-models` returned 62 entries including one Ollama model and all three subscription providers. The OpenAI startup default was unchanged. No inference, account changes or matrix updates. Next reopen /model and search for ollama before sending local prompts. To roll back, remove only the new Ollama entry from the default profile and this log entry. Preserve subsequent edits.

## 2026-12-18 — Switch to Pi for P0-04 planning

R05-A.01, R05-B.02 and R26-A.01–03 preparation on master at `033edd7`. Owner confirmed picker refresh. Updated this log and pi-handoff.md. Passed `python experiments/p0-02/run.py`, `python experiments/p0-02/pi/test_gate.py -v`, `python experiments/p0-03/run.py`, the restricted Node check-subscriptions.ts command, `python tools/check.py` and `git diff --check`. No live test or matrix change. Pending work includes untracked code and evidence. Review and checkpoint before branching. Confirm the P0-04 plan and download authority before implementation. Roll back only this entry, the summary change and the resume section.

## 2026-12-18 — P0-04 native Windows setup

On `master` at `ceb8529`, owner approved the proposed native Windows route and authorised download and setup. Scope preparation: R03.9-A.02, R03.9-B.02, R09-B.01, R10-B.03 and R31-A.01. Proposed fixture checks remain: two Galaxies with identical labels, exact scoped queries returning zero foreign IDs, composite FK rejection, durable replay and clean reseed. No product policy or matrix change.

Staged EDB PostgreSQL 18.7-4 Windows x64 ZIP in `%LOCALAPPDATA%\Aarvak-P0-04`; `sha256sum -c` matched the EDB sidecar (`c9bf7cec5fc3943bd89a3212db22d23394b1b14fa021432395bd1cbd05e77347`). Downloaded upstream pgvector v0.8.7 at immutable commit `f37c13f68b57d2c3472b2214fbcff699d6d34876` (archive SHA-256 `83d673c3b287cddbf3879f86215f043f2c2b56c69d37b2a77504910db1ed6e56`, locally recorded, not an independently published checksum). Reviewed the upstream Windows build instructions and primary PostgreSQL and pgvector licence notices. Used `vswhere`, the existing x64 `vcvars64.bat`, `nmake /F Makefile.win` and `nmake /F Makefile.win install`, targeting only the extracted `pgsql` directory. No elevation, service, PATH change or account use. A first command hit shell quoting; a local batch wrapper succeeded.

Smoke check: `initdb` (SCRAM), `pg_ctl` on loopback, and `psql` with `CREATE EXTENSION vector` returned `18.7|0.8.7|1` for versions and a known distance. The first smoke driver timed out with a live test postmaster; explicitly stopped it and removed its exact scratch directory. Retried without captured server-control output, passed, stopped the cluster, removed scratch data and confirmed the test port no longer accepted connections. Full scoped joins, plans, concurrent replay, restart/reseed and SQLx checks were not run. The pre-existing untracked Pi `models.json` was left untouched.

Rollback: with no test process running, remove only `%LOCALAPPDATA%\Aarvak-P0-04` and this tracking entry/status update. Next safe step: implement and run the isolated SQL/psql fixture, using file logging or non-pipe output for PostgreSQL server control.

## 2026-12-18 — P0-04 fixture validation

On `master` at `ceb8529`, validated the owner-approved synthetic criteria for R03.9-A.02, R03.9-B.02, R09-B.01, R10-B.03 and R31-A.01. Added `experiments/p0-04/fixture.sql`, `experiments/p0-04/run.py` and [P0-04 evidence](p0-04.md). Two final runs of `python experiments/p0-04/run.py` passed with matching seed digest, correct scoped counts and vector order, zero foreign IDs, FK and replay conflict rejection, one effect per scoped key, restart and clean reseed. Logged query plans using `EXPLAIN (ANALYZE, BUFFERS)`. Both temporary clusters stopped, ports closed and data removed on each run. No new downloads, host settings, accounts or commits. No full product clause proven; matrix unchanged. SQLx, ANN, arbitrary SQL isolation, crash recovery and P0-09 restore were not tested. Rollback by removing only the new experiment and evidence and reverting this entry/status update; leave staged tools intact if still in use. Next safe step: propose P0-05 policy and vault fixtures before installing dependencies or activating anything.

## P0-05 — Prerequisite review

On `master` at `ceb8529`, reviewed ADR-04, the governance and technology notes, and SRS R12-B.02, R17-B.03, R18-A.04 and R31-A.02. `where.exe opa cedar age` did not resolve those tools on PATH; custom installs were not checked. Proposed comparing Cedar and OPA on the same scoped grant/expiry/revocation fixture, and OpenBao with an age-encrypted file as an offline recovery baseline, not as a substitute for a runtime vault. Criteria and downloads pending owner confirmation. No fixture run, network access, dependency install or matrix change. Preserve the pending P0-04 changes and unrelated Pi configuration. Rollback: remove this entry only. Next safe step: confirm proposed fixture criteria and permission to stage pinned dependencies before testing.

On the owner's instruction to keep building, prepared `experiments/p0-05/cases.json` as test data for the existing scoped denial and fresh-grant rules (R12-B.02, R18-A.04, R31-A.02), without introducing product policy. A Python JSON and outcome-count check verified seven unique cases (one allow, five deny, one blocked); `python tools/check.py` and `git diff --check` passed. No engine, gateway integration or vault scenario ran, and no matrix clause changed. Rollback: remove the fixture and this paragraph. Next: stage pinned Cedar, OPA, OpenBao and age once download authority is clear, then run parity and recovery checks.

## P0-05 — Tools staged, policy parity and offline recovery

Owner explicitly authorised downloading necessary tools. On `master` at `ceb8529`, staged native Windows tools in `%LOCALAPPDATA%\Aarvak-P0-05`. Verified GitHub release SHA-256 digests for OPA 1.23.3 (`1e437b6baad831479e3a87a269095cfd2886c1e0c2fe50b017137e25beee650e`), OpenBao 2.7.3 (`969e4872b21eeee7c9b4cd312e77027e624528ca7bc9dc2361311b97e34e6e90`) and age 1.4.0 (`127128b0b996b289f83515cf623665c720260cbfbb3546fbf5954e5f50b7b45f`). A timed-out partial Bao archive failed digest comparison, was not executed and was replaced with a verified copy. Extracted Cedar v4.16.0 at commit `0fec026978317f36d5f996bbfac0cc80defe5f0b` (locally measured archive SHA-256 `01d52b5a81e754083c23461f9bb150ad78669fcb88f3c7c8cca32eec9c6eb82e`); Windows tar could not create a root licence symlink but the actual target and lockfile extracted. `cargo build --locked -p cedar-policy-cli --bin cedar` passed. No service, PATH change, external account or real data.

R12-B.02, R17-B.03, R18-A.04, R31-A.02 preparation. Added the synthetic Cedar/Rego policies and `run.py`. Corrected the Cedar request serialization and decision casing after initial failed probes. Two runs of `python experiments/p0-05/run.py` matched both engines against all expectations, including allow at planning followed by denial at dispatch after revocation, and a simulated missing executable. Observed CLI times roughly Cedar 12–16 ms, OPA 22–29 ms, including process startup; debug Cedar and release OPA are not comparable benchmarks. No gateway integration or memory measurement yet. `python experiments/p0-05/age_probe.py` passed offline rotation and isolated recovery, rejecting old and missing keys without plaintext on failure or in diagnostic output. Temporary key/data directories removed. Bao version verified only; persistent vault rotation, recovery, and footprint pending. No adoption or matrix change.

Rollback: remove only the P0-05 additions and staged tool directory if unused; Cargo's ordinary download cache is shared, so don't delete it wholesale. Next safe step: exercise OpenBao in a disposable loopback instance, then compare the evidence without treating the age baseline as a runtime vault.

## P0-05 — OpenBao recovery and next prerequisite

On `master` at `ceb8529`, added `experiments/p0-05/bao_probe.py` and [P0-05 evidence](p0-05.md), covering synthetic behavior under R17-B.03 alongside the prior policy cases. The file storage backend was unavailable in the staged binary; switched to single-node Raft. Matched API error status for the wrong key and waited for leadership after unseal. Two final `python experiments/p0-05/bao_probe.py` runs passed: rotation, sealed copy recovery, wrong/missing authority denial, no fixture secret in logs, and cleanup. Reran `age_probe.py` and `run.py`; both passed. `tasklist.exe` showed no remaining Bao process. Memory footprint, production controls and runtime token rotation not tested; no matrix update. Rollback: remove this probe, evidence and corresponding tracking update. Reuse the staged tools only for authorised disposable tests.

P0-06/P0-07 discovery: `where.exe docker podman wsl` found only the WSL launcher; `wsl.exe --status` reports WSL is not installed. No installation attempted and no features changed. For P0-06, confirm a disposable Linux runtime route (WSL2/container runtime or an owner-provided isolated Linux host); download authority alone does not cover changing Windows features or enabling virtualization. Independent native experiments remain possible.

## P0-06 — Windows runtime tools staged; elevation required

On `master` at `ceb8529`, owner requested download and setup of missing tools. Staged Microsoft WSL 3.0.5 x64 MSI in `%LOCALAPPDATA%\Aarvak-P0-06` and Podman 6.2.1 Windows x64 remote client in its `podman` subdirectory. GitHub release SHA-256 checks passed (WSL `2313efc5873e3f8552f42e77f950fabd913c0289078fa89d2100f3421a525eaa`; Podman `a42468966997bade4e161b8a5aac96f757f4f88e5d5aa8a4ccaa4e3c089bd55d`). `Get-AuthenticodeSignature` reported a valid Microsoft signature on the WSL MSI. The extracted `podman.exe --version` returned 6.2.1; this does not prove a working container engine.

Current process is not elevated, and `wsl.exe --status` still reports not installed. Host reports Windows 11 Pro build 26300 and `HypervisorPresent=True`; firmware/SLAT fields read false, so WSL2 guest start remains unverified and no BIOS conclusion follows. No installer was executed, Windows features changed, containers or distributions started, or account used. P0-06 Activepieces CE capability and P0-07 WSL2 measurement remain blocked pending a working Linux runtime. Next: owner runs the WSL install in elevated PowerShell and handles any restart, then verify a WSL2 guest before staging the scoped CE test. Rollback here: remove only the staged P0-06 directory and this entry; no host feature rollback needed for these staging actions.

## 2026-12-18 — P0-01 through P0-05 checkpoint review

On `master` at `ceb8529`, reviewed the Phase 0 exit conditions, SRS and recorded evidence for P0-01–05 (R03.9-A.02/B.02, R05-A/B, R09-B.01, R10-B.03, R12-B.02, R17-B.01–03, R18-A.04, R21-B.01 and R29/R31 preparation). Reran `python tools/check.py`, `git diff --check`, the P0-02 mock and `pi/test_gate.py -v`, and `python experiments/p0-03/run.py`, `python experiments/p0-04/run.py`, `python experiments/p0-05/run.py`, `python experiments/p0-05/age_probe.py` and `python experiments/p0-05/bao_probe.py`. All passed. P0-04 reproduced the seed digest and closed both cluster ports; OpenBao closed both listeners. P0-05 had slower first CLI calls on this recheck (Cedar 695 ms, OPA 194 ms); CLI startup timings do not support a runtime performance choice.

P0-01 host inventory and the P0-02 Pi/Ollama inference run were reviewed from existing evidence, not repeated. No integrated security, production-readiness or product matrix claim. No tools installed or files staged. Next: review and checkpoint the untracked P0-04/P0-05 work separately from the pre-existing `experiments/p0-02/pi/models.json` provider config; P0-06 still needs an approved, working isolated Linux runtime. Rollback: remove only this review entry.

## 2026-12-18 — P0-06 runtime status recheck

On `master` at `ceb8529`, read-only host check for R29-A.02 and R31-B.01–02. `wsl.exe --version` now reports WSL 3.0.5.0 and kernel 6.18.58.1-1; `wsl.exe --status` reports default version 2, but `wsl.exe --list --verbose` reports no installed distributions. This supersedes the earlier WSL-not-installed observation, not the runtime blocker. `where.exe docker podman` found neither client on PATH; the staged Podman executable returned 6.2.1 and `machine list` returned no entries. No guest, container or Activepieces flow was run; no matrix or host changes. Next: confirm the disposable Linux route, then boot a WSL2 guest and smoke-test the container engine. Rollback: remove this entry and revert its summary change.

## 2026-12-18 — P0-06/P0-07 WSL and container runtime verification

On `master` at `ceb8529`, checked R29-A.02 and R31-B.01–02 prerequisites on Windows. `wsl.exe --version`, `--status` and `--list --verbose` confirmed WSL 3.0.5.0, kernel 6.18.58.1-1, default version 2 and no registered distributions. The WSL1 warning does not establish a WSL2 failure; guest boot was not tested. PowerShell `Get-Command`, standard install path searches, uninstall registry queries, and Docker Desktop service/process checks found no Docker client or Desktop installation in the locations checked. The staged Podman 6.2.1 client under `%LOCALAPPDATA%\Aarvak-P0-06\podman` responded to `--version`; `machine list` was empty. No engine, container, or Activepieces flow was run. P0-06 and the WSL2 portion of P0-07 remain blocked; no matrix change.

Podman is an alternative, not a requirement if Docker and Compose suffice for the disposable Activepieces CE test. No runtime choice was made and no host changes were made. Next safe step: confirm one runtime route, verify Linux guest boot and a container smoke test, then test Activepieces CE separately. Rollback: remove only this entry and revert its summary edit.

## R26 development prototype

## 2026-12-21 — Explicit Bernard start gate

On `work/milestone-6.1-recovery`, new development tasks now persist with `status: idle`; creation and resume do not start Bernard. The Foundry UI exposes `Start Bernard` only for idle tasks, and the desktop route records a persisted `started` event before changing the task to `active`. Existing preview gating therefore remains blocked until the owner starts the task explicitly. Verified with `cargo test --manifest-path desktop/Cargo.toml tasks::tests::task_status_transitions_are_bounded --locked` (passed) and `git diff --check`. Automatic task start remains intentionally deferred to a separately approved follow-up. Rollback: revert this entry and the task/UI changes. Next safe step: run the actual Foundry UI flow, then review and merge PR #5 only after owner approval.

Follow-up verification updated the Foundry persistence scenario to assert the new lifecycle: creation remains idle, one explicit `tasks::start` changes it to active, and a second start is rejected. The full locked Rust suite passed (22 passed, 11 intentionally ignored), `python tools/check.py` passed, and `git diff --check` passed. No UI walkthrough or automatic runner was claimed.

The accepted Bernard development-task contract is recorded in [bernard-development-task-contract.md](bernard-development-task-contract.md). It defines the current explicit-start boundary and the separate gates required before any automatic runner can be enabled. This is a decision and acceptance plan, not a claim of autonomous development readiness.

The disposable recovery handover was rerun after the lifecycle change. Its first run exposed an outdated fixture assumption (`task is not active`); the fixture now explicitly starts Bernard before creating an active recoverable run. The corrected `python -B desktop/handover.py --recovery` passed, including restart persistence, denied replay/revocation/cross-project access, divergence reporting and cancelled-worktree preservation.

The complete disposable `python -B desktop/handover.py` initially exposed the same stale default-project assumption after project scoping was enforced. The handover fixture now registers and grants its synthetic project and reads its encrypted notes through that project scope. The rerun passed failed-assertion denial, replay denial, encrypted checkpoint reopen, baseline restore and isolated cleanup.

The Rust/Svelte trial was rerun on the current branch with `AARVAK_DESKTOP` and `AARVAK_NODE` set. It passed with a fresh receipt (`rust=Passed(3)`, `svelte=Passed(1)`). The receipt still records `dependency-audit`, `remote-ci` and `release` as skipped. `cargo-audit` is not installed. The Windows workflow currently triggers only on pushes to `master`, so no PR evidence exists. No manual UI walkthrough or release/rollback rehearsal is claimed from this terminal run.

Installed `cargo-audit` v0.23.0 locally and ran `cargo audit --file desktop/Cargo.lock`; the scan covered 181 locked dependencies and reported no vulnerabilities. Updated the Windows workflow to run on pull requests, use a PR checkout path, and execute the same locked dependency audit. A GitHub-hosted PR result is still pending until the workflow runs remotely.

Post-CI changes, the full locked Rust suite passed again (22 passed, 11 intentionally ignored), the database-backed recovery handover passed, and the Rust/Svelte trial passed with a new receipt (`rust=Passed(3)`, `svelte=Passed(1)`). The working branch remains clean and synchronized.

Phase-close assumptions are recorded in [bernard-development-task-contract.md](bernard-development-task-contract.md): local/fresh-checkout evidence substitutes for the unavailable interactive walkthrough during engineering preparation; local audit and workflow definition substitute for pending remote CI; no release/rollback rehearsal is claimed; and automatic execution remains disabled. These assumptions require Massa's review before any release decision.

Voice readiness preparation is recorded in [voice-readiness.md](voice-readiness.md). The contract closes the documentation and measurement plan for R32 while keeping VoiceStudio disabled: no profile ID, rights grant, microphone, voice sample, wake word or external voice call was available or used. Activation remains a separate owner-approved phase.

The installed VoiceStudio package was discovered at `C:\Program Files\VoiceStudio` with backend port 3900. The new read-only `python -B desktop/voice_probe.py` confirmed installation and intentionally did not access profiles or audio; `--health` correctly reported the backend unavailable because VoiceStudio was not running at probe time. No process was started and no voice data was read.

Added `desktop/src/voice.rs` and an opt-in startup hook. When `AARVAK_AUTOSTART_VOICESTUDIO=1`, AARVAK launches only the installed `C:\Program Files\VoiceStudio\VoiceStudio.exe`, waits for loopback port 3900, and fails cleanly if startup does not become healthy. The default remains disabled; no profile, microphone or audio is accessed. `cargo check --manifest-path desktop/Cargo.toml --locked`, `python tools/check.py` and `git diff --check` passed.

Desktop changes cover per-Galaxy model selection, scoped Foundry reviews, project registration, task history, cloud routing and a Windows release channel. See [development handover](../docs/development-handover.md). Synthetic checks do not establish independent debugging or production readiness.

R06-A.01 / R07-A.04: add FreeLLMAPI as an optional loopback connector for Public chat. Only the current message and fixed instruction are sent. Existing configuration and provider keys remain outside the release. Verified the desktop build, synthetic successful reply and rate-limit handling, and live Google and Groq responses. Cold start from a stopped router on the owner PC remains unverified. No production readiness or matrix claim. Next: verify cold selection after update. Rollback: select the prior model or use the Windows recovery launcher; retain router state.
