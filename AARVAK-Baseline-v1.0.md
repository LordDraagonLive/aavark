# AARVAK requirements baseline v1.0

**Owner decisions • R01–R32 • Requirements discussion complete**

The owner approved all 32 sections and the initial 20 architecture amendments. No requirements were marked rejected. Optional, deferred and excluded capabilities retain their stated status. Approval of a comparison authorises evaluation only. No implementation, access grant, deployment or test result is implied.

This edition consolidates the approval messages by subject. R01.1 covers purpose. R03.9 combines R03 and the initial Galaxy configuration. Stable A and B references identify grouped requirements. The companion traceability register gives each group a proposed verification scenario and an initial phase for work. Those scenarios and the phase mapping are editorial planning aids awaiting acceptance before implementation. The original approval messages retain the detailed wording.

## How Bernard should sound

Use the existing VoiceStudio profile the owner has already cloned. Record its actual profile ID at configuration, validate the installed API, licence, reference permissions and recovery copy, then audition that profile first. Keep it pinned across Galaxies. No new cloning session is planned. Bernard may suggest better technology later. The owner controls changes.

The owner cites Matt Berry, Toast of London, Codsworth and JARVIS as delivery and humour references. Aim for a composed, articulate British delivery with dry wit, precise timing and warmth. Keep humour proportional to the situation and omit it during serious incidents. Address the owner as “sir”. Adapt the wording to the Galaxy. Keep the same voice. English comes first, with a configurable vocabulary for Sinhala names, suppliers, units and technical terms.

Use explicit per-device permissions, visible microphone status and local wake detection. Support desktop, tablet, web and PWA voice where available, with optional native support for background use. Benchmark the primary PC CPU and GPU, then consider an authenticated secondary worker. Measure cold and warm first audio, sustained speed, naturalness, similarity, transcription, interruption and gaming impact. If the profile is unavailable, explain the issue in text. Voice alone cannot approve consequential operations.

## Decisions that resolve earlier alternatives

- The initial Document Forge uses a suitable running LLM under existing clearance and budget rules. Keep deterministic financial checks from day one. Add specialised local processing after measured comparisons.
- The existing Windows 11 installation is the target. Linux remains a deployment evaluation option. Gaming Profile is a manual resource setting with optional triggers for configured applications.
- Keep data and development repositories separate on the private Git service. Only eligible exports go to Git. Confirm actual backup coverage independently.
- Use TARDIS for history, The Zero Room for restoration, The Engine Room for infrastructure and The Hall of Trials for independent verification. Stargate opens authorised supporting sources. The Observatory visualises Space. The Foundry has no integrated IDE.
- Changes to supported configuration go through Bernard with preview, authorisation and history. Structural changes go through The Foundry and an approved release. Link amendments to superseded IDs in The Codex.

## Delivery sequence

### Phase 0 — Validate the foundation

Show a Rust–Pi call, cancellation and denied tool. Compare scoped database retrieval, policy and secrets options. Test CE workflow management without paid keys, Windows placement, model unloading, a streamed UI approval and a restore.

### Phase 1 — Release a usable Bernard

Sign in, switch Galaxies, retain a conversation after restart, enforce operating modes, budget and approval controls and recover an audited task. Include voice-ready events, essential backup and verification from the start.

### Phase 2 — Add memory and documents

Demonstrate sourced recall, correction and deletion. Compare memory candidates and LLM-first document accuracy on representative permitted samples.

### Phase 3 — Connect business systems

Enable each real connection individually. Verify read-only ERPNext reporting, scheduling, reliable notifications and governed workflow execution.

### Phase 4 — Enable controlled learning

Promote and roll back a low-risk skill after measured net improvement. Reject attempts to expand authority.

### Phase 5 — Expand engineering and dashboards

Show confirmed requirements leading to an isolated engineering change. Validate client-side visualisation and lightweight fallback.

### Phase 6 — Enable full voice

Verify the existing profile, privacy, interruption, task continuity, real-time performance and text fallback on the selected devices.

### Phase 7 — Harden and expand

Rehearse recovery, recheck releases and validate optional remote workers or co-hosting before activation.

## Open details before the affected implementation

| Decision | Resolution needed |
|---|---|
| R05 and R07 | Confirm the four execution presets and the four data classification definitions. Keep them distinct from operating modes and autonomy levels. |
| R17 | Password and TOTP with optional passkeys is the explicit configuration. Confirm whether an enrolled passkey should be offered first. |
| R14 and R31 | Prove Community Edition can support the required lifecycle. Escalate any gap before changing scope or licensing. |
| R20 and R25 | Confirm actual spending limits, reporting definitions, approved conversion factors and ERPNext access scopes before use. |
| R28 and R29 | Verify the HDD schedule and a separately recoverable off-site destination. Measure hourly coverage and notify the owner about gaps. |
| R30–R32 | Record actual performance, dependency versions, tool compatibility and owner-selected acceptance thresholds. No benchmark result or fixed delivery date has been assumed. |

## Consolidated requirements

### R01.1 — Purpose

**R01.1-A** AARVAK is the owner’s sovereign AI operating platform. Bernard serves as personal assistant, autonomous operator, strategic advisor, AI Chief of Staff, personal second brain and digital workforce manager.

**R01.1-B** Separate the platform identity from the assistant. Give the owner control of persistent state, budgets, permissions and production promotion.

*Proposed verification R01.1-V* — Restart without a model and inspect retained configuration and operational history.

### R02 — Identity and personality

**R02-A** Bernard addresses the owner as “sir”. The internal alias is Lord Draagon, with the double a preserved. Defaults in percent are professionalism 90, humour 65, directness 85, formality 75, proactivity 85, critical thinking 90, verbosity 45 and warmth 65.

**R02-B** Maintain persistent, discreet, objective-aware communication with constructive disagreement, calibrated uncertainty, contextual humour, emotional awareness and proactive suggestions. Support Galaxy and agent variants, temporary overrides, evolution, version history and rollback.

*Proposed verification R02-V* — Exercise a mistaken premise, sensitive conversation and temporary override. Check that the original profile returns.

### R03.9 — Space, Galaxies and Nexus

**R03.9-A** A global coordinator manages Personal, HelaGen, Adhikari Osusala and AARVAK Development. Shared infrastructure provides isolated execution, knowledge, objectives, inherited settings and dashboards. The owner can create, template, export, import, pause and retire Galaxies after dependency checks.

**R03.9-B** Nexus records ownership, visibility and explicit sharing. Avoid direct cross-Galaxy links. Use exceptional, authorised Nexus references for shared entities, discoveries, concurrent retrieval, tasks and summaries. Core operations run without a graph.

*Proposed verification R03.9-V* — Deny an unrelated client query. Grant and revoke one shared resource, then test cached results and independent pauses.

### R04 — Interfaces and channels

**R04-A** Provide a responsive installable web app with persistent cross-device sessions, editing, branching, task progress, approvals, command palette, appearance and accessibility settings. Support chat, dashboard, immersive Space, Ambient Bernard and side-panel modes.

**R04-B** Expose Space, Galaxy, Nexus, graph, tasks, agents, workflows, memory, administration, Inbox, history and evaluations. Support REST, CLI, webhooks, email, Telegram and telephone according to channel policy. Desktop and Android companions are optional. WhatsApp is excluded.

*Proposed verification R04-V* — Start a task, close chat and inspect progress on another device. Check mobile accessibility and approval routing.

### R05 — Agent runtime

**R05-A** Use Pi as the primary harness through a pinned, versioned adapter. Keep canonical state in AARVAK. Selectively reuse Hermes components after compatibility and licence checks. Preserve a replacement boundary and evaluate alternatives later.

**R05-B** Support four execution modes, deterministic shortcuts, unified events, parallel scoped workers, cancellation, recovery and portable skills. Require the Execution Gateway for effects and whole-process isolation when needed. The four execution presets still need explicit definitions.

*Proposed verification R05-V* — Demonstrate stream, cancel, restart and denied direct tool access with a pinned Pi build.

### R06 — Models and inference

**R06-A** Maintain a global-first Model Registry for local and cloud providers, accounts, authentication, capabilities, functional roles, lifecycle, loading, hot swaps and task pinning. Default to Assisted routing. Support Manual and Automatic. Allow only authorised fallbacks after clearance, cost and health checks.

**R06-B** Attribute actual model use and queue independent workers by resources and priority. Require explicit requests or approved policy for collaboration, panels, review and delegation. Isolate advisory models and Model Laboratory evaluations. Compare custom datasets, instruction following and security before owner promotion.

*Proposed verification R06-V* — Disable a pinned provider and confirm no unauthorised fallback or silent substitution occurs.

### R07 — Operating modes and privacy

**R07-A** Default to Hybrid. Also support Local Inference, Offline and Restricted. Control connectivity and execution independently. Apply global-first policies, deterministic transitions, four classification levels and provider clearance. Confidential processing stays local unless explicitly authorised.

**R07-B** Enforce network boundaries, optional isolated LAN, local dependencies, freshness disclosure, transmission audits and redaction. Disable external telemetry by default. Protect credentials and voice assets. Honour retention and derived deletion. Provide Privacy Centre, autonomy pause, emergency stop and local recovery.

*Proposed verification R07-V* — Switch modes during queued work and verify blocked egress, stale-data labels and continued local recovery.

### R08 — Workforce

**R08-A** Begin with Bernard. Use a flat registry of versioned, tested specialists and temporary workers instantiated on demand. Only the owner may approve permanent agents. Support direct specialist contact, pause and retirement.

**R08-B** Default to 3 concurrent agentic runs, delegation depth 1, 20 reasoning iterations per run and 2 review cycles. Mediate structured parallel or sequential handoffs and independent review centrally. Inherit limits, isolate working memory, support optional agent memory and shared scoped Galaxy memory.

*Proposed verification R08-V* — Attempt a fourth run and excess delegation. Verify bounded execution, cancellation and no increase in authority.

### R09 — Sessions and Context Engine

**R09-A** Default to Normal memory policy. Support scoped channel sessions, lifecycle, search, tags, branching, original-message preservation and automatic progressive compaction. Keep tasks independent. Record confirmed decisions explicitly.

**R09-B** Compose layered context with stable prefixes, adaptive budgets, lazy loading, deduplication, scoped parallel retrieval, historical evidence and version-aware conflict handling. Allow inspection and correction. Recheck permissions on caches and measure fast-path latency.

*Proposed verification R09-V* — Compact a conversation, branch it, correct an outdated claim and retrieve the original and current decision separately.

### R10 — Memory and knowledge

**R10-A** Separate the AARVAK Memory and Knowledge Engines. Combine explicit capture with controlled automatic capture. Classify temporary, global, Galaxy and optional agent memories. Record provenance, authority, versions, freshness and expiry. Support validation, deduplication, correction and deletion.

**R10-B** Dreaming consolidates daily during low usage. The Archives preserves original documents, structured records and Markdown import/export. Support live and cached sources, incremental sync, local embeddings by default, independent reindexing, hybrid retrieval and Memory Manager. Compare Mem0, Hindsight and PostgreSQL before choosing one primary implementation.

*Proposed verification R10-V* — Correct and delete a test fact, then verify scoped search, indexes, source links and consolidation do not resurrect it.

### R11 — Graph and task optimisation

**R11-A** The Observatory offers a lightweight default, optional 2D and immersive client-rendered 3D views. Project typed knowledge and operational nodes and relationships from relational data with stable IDs and provenance. Support search, inspection, filters, chat, Stargate navigation, incremental updates and resource limits.

**R11-B** Disable visualisation independently. Keep Galaxy graphs separate. The Task Optimisation Engine evaluates procedures asynchronously against cost, latency, reliability and learning overhead. Promote validated low-risk changes within policy. Version, monitor and roll back procedures. Require approval for consequential changes.

*Proposed verification R11-V* — Run the same scoped report with graphics disabled. Compare optimised and original results including freshness and net cost.

### R12 — Decision Engine

**R12-A** Use deterministic capability checks outside model control. Default to Level 3 bounded execution and Level 4 for authorised objectives. Automate eligible minimal and low risk, govern moderate risk and require approval for high risk. Escalate uncertainty.

**R12-B** Support versioned policies, scoped authorisations, dry runs, observation, recommendations, event and scheduled objectives, deterministic monitoring, bounded retries, safe cancellation, permission-aware caching and audit explanations. Revalidate authority immediately before effects.

*Proposed verification R12-V* — Revoke authority after planning and verify the queued operation cannot execute.

### R13 — Controlled learning

**R13-A** Skill Tree supports Pi-native loading, Agent Skills compatibility, explicit teaching and staged experiential learning. Keep learning Galaxy-private unless shared through Nexus. Inspect external skills in isolation and validate dependencies. Lock protected skills, pin task versions and preserve provenance.

**R13-B** Require owner approval for new generated or imported executable code entering production, consequential changes and core releases. Allow validated low-risk promotion within scope. Measure Personalisation, Efficiency, Reliability, Knowledge and Skills through PERKS, optional gamification and briefings. Integrate background evaluation with Dreaming.

*Proposed verification R13-V* — Prove a cheaper procedure preserves results and permissions. Block automatic promotion of new executable code and demonstrate rollback.

### R14 — Workflow Manager

**R14-A** Use Activepieces CE only. Reuse supported visual editing and execution through a lightweight adapter. Maintain portable manifests, a Workflow Registry, version history, dependency tracking, staging and rollback. Validate conversational creation and alternative adapters separately.

**R14-B** Prefer existing flows and direct operations. Govern intelligent steps through AARVAK with Nexus credentials, one trigger owner, durable recovery and verified receipts. Persist waiting state, bound caches, stream results and release workers under pressure.

*Proposed verification R14-V* — Demonstrate a free workflow lifecycle on the pinned edition and identify any management operation requiring paid features.

### R15 — Tasks and events

**R15-A** Task Manager persists human, agent and automation tasks, priorities, deadlines, dependencies, pause and cancellation. Integrate authoritative external tasks. Offer calendar, list and timeline views. Scheduler uses Asia/Colombo by default, natural-language one-time, recurring, calendar-relative and deadline-relative schedules.

**R15-B** Event Manager authenticates webhooks and supports bounded polling, conditions, deduplication, aggregation, cooldowns and loop prevention. Revalidate permissions and budgets on dispatch. Recover missed schedules by context. Activate each routine individually and alert on failure.

*Proposed verification R15-V* — Restart across a deadline and deliver duplicate events. Verify the configured recovery policy and a single business outcome.

### R16 — Connectors

**R16-A** Connector Manager uses a reuse-first registry with separate connector and connection records. Support direct APIs, local and remote MCP clients and optional server with external exposure disabled. Discover and test autonomously in isolation. Owner authorises real access.

**R16-B** Prioritise ERPNext, Notion, Telegram, local files, email/calendar and Git/GitHub. Defer Azure DevOps. Use scoped Nexus credentials, untrusted-output isolation, versioning, pause, rollback, health checks, circuit breakers, bounded pools, pagination, artifact references and cost attribution.

*Proposed verification R16-V* — Simulate expired authentication, oversized results and a connector update. Check containment, alerts and rollback.

### R17 — Security and access

**R17-A** The Bastion serves a single owner. Support password plus TOTP, optional passkeys, step-up checks, session and device management, local authenticated recovery and channel-specific rules. Resolve the separate passkey-first wording before fixing the login flow.

**R17-B** Default-deny service and agent identities. Prefer LAN/VPN, restrict public endpoints, filesystem, processes, host privileges and egress. Enforce encrypted transport and storage, secret-safe audit, temporary injection, rotation, incident containment and supply-chain review. Compare OpenBao with lighter options.

*Proposed verification R17-V* — Test a revoked device, injected instructions and local recovery with external services unavailable.

### R18 — Approvals and risk

**R18-A** Approval Manager supports standing authority for eligible routines and individual high-risk approvals. Bind scope, exact action, expiry, one-time consumption and material changes. Revalidate state before execution. Support revocation, selective batches, changes, rejection and periodic review.

**R18-B** Consequential approvals require authenticated AARVAK and applicable step-up checks. Keep financial integrations read-only initially. If enabled later, separate preparation and execution, confirm destination changes and enforce cumulative limits, anti-splitting and individual consequential approval across runtimes.

*Proposed verification R18-V* — Change a destination or amount after approval. Reject the change and prevent duplicate consumption on retries.

### R19 — Inbox and administration

**R19-A** The Dispatch keeps typed, searchable, Galaxy-scoped Inbox records linked to sources. Notification Manager separates delivery from operation state. Apply priority, quiet hours, approved critical exceptions, redaction, deep links, deduplication, receipts, acknowledgement and bounded escalation.

**R19-B** Provide individually authorised morning, business, end-of-day and PERKS briefings by text and VoiceStudio. Aggregate only authorised summaries. Let Bernard preview, validate, version and roll back configuration changes. Route structural work via AARVAK Development and governed releases.

*Proposed verification R19-V* — Change a notification rule conversationally and undo it. Verify quiet hours and sensitive-channel redaction.

### R20 — Resources and budgets

**R20-A** Resource Manager enforces a global ceiling, Galaxy limits, an authorised shared reserve and optional provider, account, agent, task and workflow limits. Use transactional reservations, warnings, hard stops and reconciliation. Only the owner can raise limits.

**R20-B** Track subscriptions separately from usage, successful task cost and optimisation savings. Manage CPU, RAM, VRAM, storage reserve, priorities, dynamic concurrency, backpressure, model residency, workers, Gaming Profile, optional energy and remote inference. Protect authoritative records and backups.

*Proposed verification R20-V* — Race concurrent reservations against a limit. Verify no overspend authorisation and safe workload deferral.

### R21 — Audit and receipts

**R21-A** TARDIS provides searchable, Galaxy-scoped historical investigation, comparisons, source navigation, targeted reconstruction and governed export. Preserve significant events in protected append-oriented history with selective tamper evidence and explicit corrections. Separate logs, metrics and audit records.

**R21-B** Correlate actor, scope, decision, versions and evidence. Distinguish execution from verification, including partial and uncertain outcomes. Verify uncertain writes before retry. Fail closed on consequential operations without mandatory audit. Apply category retention and privacy rules. Replay in isolation by default.

*Proposed verification R21-V* — Simulate a lost response after a write. Reconcile externally before resuming and require current authority for real replay.

### R22 — Document Forge

**R22-A** Use a running authorised LLM first for understanding, drafting and extraction, with vision where needed. Preserve originals, authoritative sources and Galaxy-specific templates. Use typed versioned schemas, field provenance, uncertainty, duplicate detection and reconciliation.

**R22-B** Keep deterministic totals, numbering, validation, editable and PDF/spreadsheet exports, previews, approval, delivery and verification separate. Support English and Sinhala, safe ingestion, lazy processing and archive/history links. Benchmark against hosted services early and add local parsers or OCR progressively.

*Proposed verification R22-V* — Test a supplier scan and a multi-currency draft against reference fields. Reject an inconsistent total and prevent unauthorised issuance.

### R23 — Personal

**R23-A** One configurable workspace covers tasks, calendars, objectives, routines, workload, second-brain knowledge, career, study, supervision, personal projects, property, contacts, travel, household and assets. Preserve external sources. Distinguish inferred and confirmed preferences.

**R23-B** Track budgets, subscriptions, currencies, repayments and receipts with read-only financial connections. Enable health features only with explicit consent and sensitive-data controls. Authorise communications and routines individually. Use shared modules and dashboards.

*Proposed verification R23-V* — Submit a duplicate repayment receipt and verify a single proposed reconciliation. Confirm health processing remains inactive until enabled.

### R24 — HelaGen

**R24-A** Organise clients and projects inside HelaGen. Support executive reporting, commitments, leads, sales, project scope and effort, contracts, invoicing, profitability, forecasting, products, research, campaigns and external workforce coordination. Keep sole-owner access.

**R24-B** Reuse existing systems. Draft messages automatically, send authorised routine communications and obtain consequential approvals. After core readiness integrate organisation and selected personal GitHub repositories. Defer business Azure and Azure DevOps. Monitor authorised builds, infrastructure, dependencies, domains and costs.

*Proposed verification R24-V* — Retrieve a client quotation and check for cross-client leakage. Confirm a personal repository outside the allowlist remains inaccessible.

### R25 — Adhikari Osusala

**R25-A** ERPNext remains authoritative and operates independently for staff POS and physical workflows. Retain current hosting initially. Upgrade gradually through compatibility testing and recoverable releases. Start with read-only reporting, then preparation, then separately authorised writes.

**R25-B** Provide sourced bilingual reporting, historical comparison, anomalies, forecasts, exports and individually authorised text/voice briefings. Reconcile POS, suppliers, receipts, stock ledger, warehouses, prices, margins, credit, payments, units, BOMs, repacking and yield. Use approved conversions. Keep ERPNext safeguards intact.

*Proposed verification R25-V* — Check a purchase invoice with stock already posted and another with a separate receipt. Confirm warehouse, quantity and liability independently without duplicating stock.

### R26 — Engineering

**R26-A** The Foundry uses Pi, scoped local Git and GitHub workspaces, isolated branches or stronger sandboxes, versioned toolchains and existing utilities. Before coding, check The Codex and get owner confirmation of unresolved business rules and acceptance criteria. Provide progress, diffs, previews and tests without an integrated IDE.

**R26-B** Support incremental code indexing, planning, changes, review, automated tests, dependency auditing, CI/CD and recovery. Allow bounded autonomous development and staging within policy. Require owner production approval initially and for core self-development. Preserve releases and migration plans.

*Proposed verification R26-V* — Present ambiguous requirements and confirm coding waits. Show a verified change in isolation with production untouched.

### R27 — Research

**R27-A** Research Console selects Quick Lookup, Standard Research, Deep Research or Continuous Intelligence. Default to Standard for external investigation. Reuse current evidence. Support authorised public, academic, internal, uploaded and connected sources.

**R27-B** Assess authority, independence, conflicts, freshness and limits. Separate fact from interpretation. Cite inspected evidence through Stargate. Store useful results in The Archives and approved decisions in The Codex. Monitor approved topics by deterministic change detection. Authorise executable work separately.

*Proposed verification R27-V* — Give conflicting sources and a stale record. Verify disclosure, citation accuracy and privacy of search queries.

### R28 — Recovery

**R28-A** The Zero Room orchestrates encrypted incremental backups targeting 3-2-1 without compulsory cloud cost. Use hourly critical recovery points, broader daily backups and tiered retention. Target 1 hour critical RPO and 4 hours core RTO with suitable replacement infrastructure. Track missed coverage.

**R28-B** Support external HDD, independent keys, protected copies, optional offline kit and verified system or Galaxy migrations. Exclude raw credentials from ordinary exports. Major restoration requires owner approval. Reconcile tasks, current permissions, schedules and external effects before resuming. Keep ERPNext independent.

*Proposed verification R28-V* — Restore to an isolated host without AI. Measure actual loss window and recovery time and verify access revocation survives.

### R29 — Infrastructure

**R29-A** The Engine Room manages the existing WinUtil-customised Windows 11 gaming PC. Select WSL2, native components and containers by measured compatibility. Use one primary host, optional authenticated workers, a modular monolith, independent services, private access and lightweight monitoring.

**R29-B** Support reproducible manifests, startup readiness, bounded recovery, optional UPS, protected storage, transient staging and separate private VPS Git repositories for development and eligible governed data. Scan exports, encrypt sensitive payloads and keep recovery keys separate. No mandatory Kubernetes.

*Proposed verification R29-V* — Cold-start the host, simulate worker loss and verify task recovery. Inspect Git export exclusions and measure actual gaming impact.

### R30 — Verification

**R30-A** The Hall of Trials independently links versioned requirements, criteria, implementation, tests and evidence. Prefer deterministic checks, with AI assistance for subjective evaluations. Run relevant event-driven and scheduled tests within resource budgets.

**R30-B** Cover functional, isolation, privacy, financial, model, voice, document, research, engineering, recovery and performance risks. Block critical failures. Distinguish passed, failed, inconclusive, skipped, blocked and untested. Measure actual Windows baselines and Gaming Profile behaviour before setting thresholds.

*Proposed verification R30-V* — Show a failed mandatory test blocking release. Demonstrate that an unexecuted test never counts as passed.

### R31 — Technology and delivery

**R31-A** Start with Rust, Axum, Tokio, SQLx, PostgreSQL, pgvector, filesystem artifacts, TypeScript Pi adapter and official MCP SDK reuse. Compare Svelte with React, Cedar with OPA, memory alternatives and Ollama with llama.cpp. Prefer compiled static PWA assets and client-side Three.js.

**R31-B** Use version-pinned tools, established scheduling and testing utilities, on-demand Python when justified, authorised search APIs or SearXNG evaluation and CE-only Activepieces. Test Windows placement, sandboxing and costs. Obtain owner approval for consequential changes. Avoid premature dates.

*Proposed verification R31-V* — Record measured results, licences, accepted versions, fallback limits and unresolved risks before technology promotion.

### R32 — Voice Interface

**R32-A** Use the owner’s existing authorised Bernard clone in VoiceStudio. Keep one identity across Galaxies. Start with VoiceStudio transcription and synthesis, stream where supported and evaluate Pipecat and self-hosted WebRTC. Design sessions early. No separate voice agent, Piper or Fish Audio fallback.

**R32-B** Offer push-to-talk, opt-in conversation and local “Hey Bernard”. Enable interruption, scoped navigation, transcripts, per-device controls, quiet hours and spoken briefings. Preserve text fallback. Prefer internet voice, defer conventional telephone until authorised. Protect profiles, permit rollback and require owner approval for changes.

*Proposed verification R32-V* — Load the saved profile, interrupt speech during a task and verify the task continues. Verify microphone disablement, no default raw recordings, correct scope and authenticated consequential approval.

