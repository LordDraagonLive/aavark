# Architecture decision records

Each row records an owner direction, rationale and a condition for review. Approval to evaluate a candidate leaves the choice open.

| ID and scope | Decision | Rationale and follow-up |
|---|---|---|
| ADR-01 R03/R29 | Shared modular core and isolated Galaxies | Keep idle demand low. Split components when measured contention or trust boundaries require it. |
| ADR-02 R05/R26 | Pi primary with selective Hermes reuse | Preserve one execution path. Reject integrations with ungoverned tool access. |
| ADR-03 R10/R31 | PostgreSQL canonical state, pgvector and artifact files | Keep portability and ownership. Compare memory layers before adoption. |
| ADR-04 R12/R18 | Deterministic software authorises execution | Keep model output advisory. Compare Cedar with OPA using identical cases. |
| ADR-05 R14 | CE-only workflow automation | Verify management separately from invocation. Surface feature gaps to owner. |
| ADR-06 R22/R32 | LLM-first document understanding | Simplify startup. Benchmark specialist processing later. Preserve deterministic calculations. |
| ADR-07 R25 | ERPNext authoritative and initially read-only | Protect shop continuity. Upgrade progressively only after compatibility checks. |
| ADR-08 R28/R29 | Separate private Git repositories and encrypted backups | Version eligible exports while testing full restoration independently. |
| ADR-09 R31 | Rust first, TypeScript boundary, staged delivery | Evaluate implementation effort and performance before commitment. |
| ADR-10 R32 | VoiceStudio only with existing Bernard voice | Keep identity consistent. Benchmark engine, licence and local latency before activation. |

## Local Phase 1 prototype · 2026-12-18

Owner approved provisional refinements to ADR-01, ADR-05 and ADR-09 following the [Phase 0 review](../tracking/p0-10.md). Use native Windows Ollama on the tested machine, Svelte for the first UI and Docker in Debian WSL2 for isolated Activepieces CE evaluation. Review again with integrated performance, accessibility and supported management evidence. No selection of a policy engine or vault. No live workflow activation.
