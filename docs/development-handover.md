# AARVAK Development handover

Status on 2026-12-19 is supervised development only. The label trial demonstrates a local model proposal, isolated edits, a failing assertion, a passing check, encrypted checkpoint recovery and a separate desktop candidate. Treat actual file and test results as evidence. Never claim an action based on a suggestion.

## Start a task

1. Read AGENTS.md, the latest committed progress and owner decisions, and the relevant SRS and scope sections. Check whether newer decisions are missing from this snapshot. Identify the outcome, applicable Galaxy and acceptance checks. Ask the owner about unresolved business rules.
2. In The Foundry, search for the relevant requirement and select references. Provide only reviewed internal excerpts to the local model. The input is bounded. Split large work by independently reviewable concerns.
3. Stage at most one unique replacement per file across eight files. Compare every deletion and addition. Obtain separate approvals for the isolated worktree, candidate checks and checkpoint. Any new approval must use the current revision.
4. Report what ran, failed or was skipped. Compiling Svelte and checking for text is not a functional test. Include a negative check and test a clean restart before claiming readiness. Record the checkpoint and worktree location. Do not reuse old approval tokens.
5. A reviewer can reconstruct the original or reviewed files from a checkpoint while its base remains current. Keep both worktrees during review. The owner controls merge, publication, release and production recovery independently.

## Boundaries

The existing desktop is a Rust and Tauri 2 shell with Svelte, a separate Rust chat worker, PostgreSQL, Pi and native Ollama. No general shell, credentials or arbitrary code execution are granted to Bernard. Foundry suggestions stay local. Metered cloud chat only receives the current Public message and a fixed system instruction. See [release controls](windows-updates.md). Never place credentials, raw chats or voice data in Git.

The Foundry keeps repair-attempt evidence separately from approved checkpoints. It stores the complete local model input/output, source excerpts, diagnostic and check history encrypted and Development-scoped, retaining the newest 24 attempts and automatically deleting older attempts. Incomplete attempts from an interrupted session are marked abandoned when history is reopened. This does not relax edit, check or checkpoint approvals or authorise external publication.

The offline Windows acceptance builder is external to Bernard. It trusts the reviewed repository and installed dependencies. It supports the label fixture, a committed native repair rehearsal, the isolated Phase 4 Cargo experiment and one pinned Phase 3 dependency-bearing crate. The Phase 3 worker accepts an edit only to `experiments/p3-connectors/src/lib.rs`; its manifest, lockfile, tests and other modules are fixed. It validates local locked source checksums, vendors dependencies without downloads and runs build scripts in the same disposable Windows AppContainer with read-only inputs. The separate `candidate.py --dependency` flow builds the reviewed desktop commit and exercises this repair through the hidden WebView without replacing the installed application. These checks cover one crate only, not arbitrary manifests or dependencies. The worker and Foundry are not generic application sandboxes. Before independent control, verify isolated native builds of broader changes, diagnostic-driven repairs, dependency auditing, migration checks, durable release authorisation, deployment and rollback against a disposable installation. Do not promote the live build as part of this trial.

Phase 6 voice work remains open. ERPNext environment setup remains deferred. Verify the most recent owner direction before resuming either.
