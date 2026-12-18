# AARVAK · local Codex handover 1.0

Start here on the owner’s Windows 11 gaming PC. The repository contains the original planning documents, [Phase 0 evidence](tracking/p0-10.md), the [Rust and Tauri desktop with Bastion and local Bernard chat](desktop/README.md) and a separate [Phase 1 synthetic chat demonstration](tracking/p1-chat.md). These experiments do not enable production access.

1. Extract the ZIP into a new directory. Open the folder containing this file and AGENTS.md as the workspace. For an existing repository, inspect conflicts before copying anything.
2. Read AGENTS.md and START.md. Paste the prompt from START.md into local Codex.
3. If Python 3 is available, run `py -3 tools/check.py` from this directory in PowerShell or `python3 tools/check.py` on Linux. The check uses only the standard library. It checks documentation links and sample decisions, never a live AARVAK installation.
4. Begin with P0-01 in backlog/phase-0.md. Capture the local environment before installing dependencies. Use tracking/progress.md for the next session.

## Reading order

- source/AARVAK-Baseline-v1.0.md and source/AARVAK-Traceability-v1.0.json preserve the original approved summary and register.
- docs/SRS.md, docs/scope.md and tracking/matrix.json identify implementation scope. Scope supplements restore details from the owner’s approvals. Keep them beside the source.
- docs/architecture.md, docs/data.md and docs/governance.md define the proposed implementation boundaries. contracts/ contains executable examples of the interface shapes.
- docs/decisions.md and docs/technology.md distinguish existing decisions from comparisons. tracking/questions.md records decisions that require the owner or measurements.
- backlog/phase-0.md, backlog/roadmap.md and backlog/work.json organise delivery. docs/acceptance.md and docs/scenarios.json describe proposed verification. Use tracking/decision-template.md to record changes.

Scope approval does not grant access to real services. No credentials, private voice samples, commercial models, ERP data or agent binaries are bundled. The local session has everything needed for the planning and synthetic first task without prior chat history.
