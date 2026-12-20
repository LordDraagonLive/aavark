# Bernard development-task contract

**Status:** accepted prototype boundary; automatic execution is not enabled.

## Current contract

1. A Development task is created with a title, plan and committed base revision.
2. Its initial state is `idle`. An idle task may be planned, inspected and have progress/checkpoints saved, but it must not provide an active Bernard execution context.
3. The owner explicitly clicks **Start Bernard**. AARVAK persists a `started` activity event and changes the task to `active` only after that request succeeds.
4. Foundry proposals, isolated edits, checks and checkpoints retain their separate approvals. Starting a task does not grant source access, edit, check, merge, publication or release authority.
5. Resume is recovery of an already-started task; it does not start an idle task. A changed base revision, revoked permission or unfinished run requires fresh review.
6. Cancellation, completion and removal remain owner actions. Removing a task record never deletes retained worktrees or checkpoints.

## Future automatic runner boundary

Automatic progression is a separate, owner-approved change. It may schedule only an explicitly enabled task, must re-check project/task grants before every dispatch, and must leave consequential actions pending owner approval. It must persist a bounded state machine, duplicate-delivery key, cancellation state, restart/recovery receipt and an unknown-outcome state. It must never infer consent from task creation, resume, a previous approval or a passing fixture.

## Completion gates for the future runner

- [ ] Owner chooses the enablement control and whether it is per-task or per-project.
- [ ] Engineer implements durable queue/lease/idempotency and restart recovery.
- [ ] Engineer proves duplicate delivery, cancellation-before-dispatch, crash/restart and revoked-grant cases with disposable fixtures.
- [ ] Engineer proves each consequential Foundry action still pauses for its own approval.
- [ ] Owner runs the real Foundry UI flow from a fresh checkout and reviews the evidence.
- [ ] Dependency-audit and remote-CI evidence are recorded where available.
- [ ] Release/rollback rehearsal is separately authorized and remains outside this contract.

This contract does not claim that Bernard currently develops autonomously. The current implementation is the safe supervised foundation for that future work.

## Phase-close assumptions for owner review

To close this prototype phase without waiting on external infrastructure, the following assumptions are recorded:

- The passing disposable handover and fresh-checkout build are accepted as the local substitute for an interactive UI walkthrough. The owner must still click through the real UI before release.
- The local `cargo-audit` result and the committed PR workflow definition are accepted as dependency/CI preparation evidence. A GitHub-hosted run remains the release gate.
- No release or rollback rehearsal is considered executed. The rehearsal package remains documentation-only and requires a separate owner authorization.
- Automatic execution is not silently enabled. The explicit Start Bernard control is the accepted current behavior; autonomous scheduling remains a follow-up phase and cannot be inferred from these tests.

These assumptions close the engineering preparation phase, not the release gate.
