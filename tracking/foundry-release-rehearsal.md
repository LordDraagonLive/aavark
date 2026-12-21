# Foundry release/rollback rehearsal package

**Status: prepared, not authorized, not run.** The disposable Rust/Svelte Foundry trial passed in both the working checkout and a fresh local checkout. This document is a proposal for a separately authorized rehearsal; it does not grant permission to execute any step.

## Purpose and boundary

Rehearse release and rollback controls for a synthetic candidate in a disposable local staging area. Do not use a production project, real account, live provider, credentials, installed AARVAK, or production-like data. Do not publish, push, merge, deploy, or modify a running installation. Keep the candidate, original, and scratch evidence within explicitly named temporary paths.

This package is not evidence that the interactive Foundry UI, database-backed task persistence, release mechanism, or rollback mechanism works. The current trial was terminal/agent-driven through the Foundry handler. A separate owner decision is required before any rehearsal is run.

## Entry conditions

Before starting, the owner must explicitly approve a new task with:

- The exact local checkout, base revision, candidate diff digest, and synthetic-only scope.
- The exact disposable staging paths and cleanup boundary.
- A one-time build/check grant distinct from any future promotion or rollback grant.
- Independent verification requirements, evidence retention, and an interruption contact/recovery decision.
- Explicit confirmation that no external provider, credentials, production system, installed application, or remote publication is in scope.

Stop if any path, revision, digest, permission, artifact, or task state changes after approval. Recompute and obtain fresh approval; do not infer consent from the passing fixture trial.

## Proposed rehearsal sequence

1. **Capture baseline:** record checkout and base revision, approved scope, candidate diff digest, toolchain pins, and exact staging paths. Verify all paths resolve within the disposable root.
2. **Build/check:** use the constrained, fixed-input verification paths; record complete exit status and output. A failed or skipped check blocks the rehearsal from advancing.
3. **Stage:** copy the verified synthetic candidate and a known-good synthetic original into separate staging slots. Record and compare their content digests. Do not replace any installed or shared artifact.
4. **Review:** present criteria, references, exact diff, verifier receipts, failures, skipped checks, and any manual, Copilot, or terminal interventions to the owner.
5. **Promotion rehearsal:** only after a separate one-time owner approval bound to the exact candidate, base, slot, and preconditions, exercise a local staging pointer/switch. Read it back and verify the selected digest. This is a simulation in disposable storage, not a deployment.
6. **Rollback rehearsal:** require a separate one-time approval bound to the original slot and current state. Switch only the disposable staging pointer back, read it back, and verify the original digest. If state is ambiguous, stop and preserve both staged copies and evidence for the owner.
7. **Recovery cases:** before any simulated switch, test restart, duplicate/replayed approval, candidate mutation, base movement, revocation of each required grant, and cancellation. Stale or revoked authority must deny the switch; edits and evidence remain available for bounded owner recovery.
8. **Close:** record results and unresolved gaps. Remove only the explicitly named rehearsal scratch root after confirming evidence retention requirements and the root's resolved path. Never remove the checkout, shared build cache, or any broader parent directory.

## Required evidence

Record the task identifier, base revision, reviewed diff digest, candidate and original digests, approval scopes and outcomes (without raw secrets), timestamps, independent Rust/Svelte verifier output, failures, skipped checks, recovery outcomes, cleanup paths/results, and any human/tool intervention. Distinguish simulated staging evidence from a real integration or release.

## Stop conditions and rollback

Stop without switching if approval is missing, stale, replayed, revoked, or broader than this package; if the base or candidate changes; if a check fails or is skipped; if staging escapes the approved root; or if the selected slot/digest cannot be verified.

For an interrupted or ambiguous rehearsal, do not guess which slot is active and do not clean up evidence. Keep both synthetic staged copies, deny further switching, and request owner review. Rollback may only restore the known-good synthetic staging pointer under the separate approval described above. No procedure here authorizes changing a live pointer, installed application, production service, remote branch, or release artifact.

## Known gaps and next decision

The current trial did not run the product UI, DB persistence, actual release/rollback controls, or an owner-operated approval flow. It did not establish resource quotas, hostile-code containment beyond the specific fixed-input verifier boundaries, or remote CI readiness. The matrix remains inconclusive for the broader R26-B clauses.

**Next:** owner reviews this package and either declines it or gives explicit, scoped approval for a new disposable rehearsal. Until then, all steps above remain unrun.
