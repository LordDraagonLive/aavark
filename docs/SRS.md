# Master software requirements specification · handover edition 1

Source scope comes from the two v1.0 files in source/. This edition separates the original groups into numbered clauses. Some clauses bundle related capabilities. Read both groups together, including optionality and exclusions. Scenario text is proposed evidence. No acceptance or benchmark result is implied.

## R01.1 · Purpose

### R01.1-A · WP-R01.1-A

- **R01.1-A.01** AARVAK is the owner’s sovereign AI operating platform.
- **R01.1-A.02** Bernard serves as personal assistant, autonomous operator, strategic advisor, AI Chief of Staff, personal second brain and digital workforce manager.

Proposed check **AT-R01.1-A** — Set up the owner and four workspace identities. Show how each of the seven roles maps to a permitted task.

### R01.1-B · WP-R01.1-B

- **R01.1-B.01** Separate the platform identity from the assistant.
- **R01.1-B.02** Give the owner control of persistent state, budgets, permissions and production promotion.

Proposed check **AT-R01.1-B** — Replace a worker and confirm owner settings and historical records survive.

## R02 · Identity and personality

### R02-A · WP-R02-A

- **R02-A.01** Bernard addresses the owner as “sir”.
- **R02-A.02** The internal alias is Lord Draagon, with the double a preserved.
- **R02-A.03** Defaults in percent are professionalism 90, humour 65, directness 85, formality 75, proactivity 85, critical thinking 90, verbosity 45 and warmth 65.

Proposed check **AT-R02-A** — Load all eight personality values. Check address and constructive disagreement against an incorrect premise.

### R02-B · WP-R02-B

- **R02-B.01** Maintain persistent, discreet, objective-aware communication with constructive disagreement, calibrated uncertainty, contextual humour, emotional awareness and proactive suggestions.
- **R02-B.02** Support Galaxy and agent variants, temporary overrides, evolution, version history and rollback.

Proposed check **AT-R02-B** — Apply an agent override with expiry. Reconnect and confirm reversion without altering the global profile.

## R03.9 · Space, Galaxies and Nexus

### R03.9-A · WP-R03.9-A

- **R03.9-A.01** A global coordinator manages Personal, HelaGen, Adhikari Osusala and AARVAK Development.
- **R03.9-A.02** Shared infrastructure provides isolated execution, knowledge, objectives, inherited settings and dashboards.
- **R03.9-A.03** The owner can create, template, export, import, pause and retire Galaxies after dependency checks.

Proposed check **AT-R03.9-A** — Create from a template, override one setting and pause one Galaxy. Other queues continue. Export and inspect dependencies.

### R03.9-B · WP-R03.9-B

- **R03.9-B.01** Nexus records ownership, visibility and explicit sharing.
- **R03.9-B.02** Avoid direct cross-Galaxy links.
- **R03.9-B.03** Use exceptional, authorised Nexus references for shared entities, discoveries, concurrent retrieval, tasks and summaries.
- **R03.9-B.04** Core operations run without a graph.

Proposed check **AT-R03.9-B** — Retrieve a shared entity with a scoped grant. Revoke it and repeat via cache, search, graph and summary. Expect no disclosure.

## R04 · Interfaces and channels

### R04-A · WP-R04-A

- **R04-A.01** Provide a responsive installable web app with persistent cross-device sessions, editing, branching, task progress, approvals, command palette, appearance and accessibility settings.
- **R04-A.02** Support chat, dashboard, immersive Space, Ambient Bernard and side-panel modes.

Proposed check **AT-R04-A** — Branch and edit a message during a long task. Reconnect from a second device and check ordering and one task ID.

### R04-B · WP-R04-B

- **R04-B.01** Expose Space, Galaxy, Nexus, graph, tasks, agents, workflows, memory, administration, Inbox, history and evaluations.
- **R04-B.02** Support REST, CLI, webhooks, email, Telegram and telephone according to channel policy.
- **R04-B.03** Desktop and Android companions are optional.
- **R04-B.04** WhatsApp is excluded.

Proposed check **AT-R04-B** — Exercise approved channels with different authority. Reject a consequential Telegram approval. Check keyboard navigation and narrow-screen PWA.

## R05 · Agent runtime

### R05-A · WP-R05-A

- **R05-A.01** Use Pi as the primary harness through a pinned, versioned adapter.
- **R05-A.02** Keep canonical state in AARVAK.
- **R05-A.03** Selectively reuse Hermes components after compatibility and licence checks.
- **R05-A.04** Preserve a replacement boundary and evaluate alternatives later.

Proposed check **AT-R05-A** — Start a scoped Pi run, stream events, cancel and recover the recorded turn without repeating the action.

### R05-B · WP-R05-B

- **R05-B.01** Support four execution modes, deterministic shortcuts, unified events, parallel scoped workers, cancellation, recovery and portable skills.
- **R05-B.02** Require the Execution Gateway for effects and whole-process isolation when needed.
- **R05-B.03** The four execution presets still need explicit definitions.

Proposed check **AT-R05-B** — Attempt a forbidden tool from a restricted worker. Require a denial receipt and an unchanged test directory.

## R06 · Models and inference

### R06-A · WP-R06-A

- **R06-A.01** Maintain a global-first Model Registry for local and cloud providers, accounts, authentication, capabilities, functional roles, lifecycle, loading, hot swaps and task pinning.
- **R06-A.02** Default to Assisted routing.
- **R06-A.03** Support Manual and Automatic.
- **R06-A.04** Allow only authorised fallbacks after clearance, cost and health checks.

Proposed check **AT-R06-A** — Switch the default model during a pinned task. Log actual provider and account without exposing secrets. Exhaust authorised fallbacks.

### R06-B · WP-R06-B

- **R06-B.01** Attribute actual model use and queue independent workers by resources and priority.
- **R06-B.02** Require explicit requests or approved policy for collaboration, panels, review and delegation.
- **R06-B.03** Isolate advisory models and Model Laboratory evaluations.
- **R06-B.04** Compare custom datasets, instruction following and security before owner promotion.

Proposed check **AT-R06-B** — Compare isolated generator and reviewer outputs. Prevent reviewer writes and model promotion without owner action.

## R07 · Operating modes and privacy

### R07-A · WP-R07-A

- **R07-A.01** Default to Hybrid.
- **R07-A.02** Also support Local Inference, Offline and Restricted.
- **R07-A.03** Control connectivity and execution independently.
- **R07-A.04** Apply global-first policies, deterministic transitions, four classification levels and provider clearance.
- **R07-A.05** Confidential processing stays local unless explicitly authorised.

Proposed check **AT-R07-A** — Queue a cloud request then switch to Offline. Confirm zero outbound requests and visible freshness dates for cached answers.

### R07-B · WP-R07-B

- **R07-B.01** Enforce network boundaries, optional isolated LAN, local dependencies, freshness disclosure, transmission audits and redaction.
- **R07-B.02** Disable external telemetry by default.
- **R07-B.03** Protect credentials and voice assets.
- **R07-B.04** Honour retention and derived deletion.
- **R07-B.05** Provide Privacy Centre, autonomy pause, emergency stop and local recovery.

Proposed check **AT-R07-B** — Delete a captured memory and test dependent indexes, caches and future imports. Exercise the independent autonomy pause.

## R08 · Workforce

### R08-A · WP-R08-A

- **R08-A.01** Begin with Bernard.
- **R08-A.02** Use a flat registry of versioned, tested specialists and temporary workers instantiated on demand.
- **R08-A.03** Only the owner may approve permanent agents.
- **R08-A.04** Support direct specialist contact, pause and retirement.

Proposed check **AT-R08-A** — Request four concurrent agent runs with the default limit. Hold the fourth and release it after completion.

### R08-B · WP-R08-B

- **R08-B.01** Default to 3 concurrent agentic runs, delegation depth 1, 20 reasoning iterations per run and 2 review cycles.
- **R08-B.02** Mediate structured parallel or sequential handoffs and independent review centrally.
- **R08-B.03** Inherit limits, isolate working memory, support optional agent memory and shared scoped Galaxy memory.

Proposed check **AT-R08-B** — Try second-level delegation and a third review cycle. Confirm limits, task cancellation and temporary memory disposal.

## R09 · Sessions and Context Engine

### R09-A · WP-R09-A

- **R09-A.01** Default to Normal memory policy.
- **R09-A.02** Support scoped channel sessions, lifecycle, search, tags, branching, original-message preservation and automatic progressive compaction.
- **R09-A.03** Keep tasks independent.
- **R09-A.04** Record confirmed decisions explicitly.

Proposed check **AT-R09-A** — Compact a long session and retrieve the original turn. Search a branch and verify an independent task remains active.

### R09-B · WP-R09-B

- **R09-B.01** Compose layered context with stable prefixes, adaptive budgets, lazy loading, deduplication, scoped parallel retrieval, historical evidence and version-aware conflict handling.
- **R09-B.02** Allow inspection and correction.
- **R09-B.03** Recheck permissions on caches and measure fast-path latency.

Proposed check **AT-R09-B** — Mix obsolete evidence with a newer decision. Show the decision source and keep unrelated project tokens out.

## R10 · Memory and knowledge

### R10-A · WP-R10-A

- **R10-A.01** Separate the AARVAK Memory and Knowledge Engines.
- **R10-A.02** Combine explicit capture with controlled automatic capture.
- **R10-A.03** Classify temporary, global, Galaxy and optional agent memories.
- **R10-A.04** Record provenance, authority, versions, freshness and expiry.
- **R10-A.05** Support validation, deduplication, correction and deletion.

Proposed check **AT-R10-A** — Ingest contradicted facts with source dates. Correct one, expire another and check deduplication and removal.

### R10-B · WP-R10-B

- **R10-B.01** Dreaming consolidates daily during low usage.
- **R10-B.02** The Archives preserves original documents, structured records and Markdown import/export.
- **R10-B.03** Support live and cached sources, incremental sync, local embeddings by default, independent reindexing, hybrid retrieval and Memory Manager.
- **R10-B.04** Compare Mem0, Hindsight and PostgreSQL before choosing one primary implementation.

Proposed check **AT-R10-B** — Run the same English and Sinhala retrieval set through each candidate. Compare scoped recall, provenance, memory usage and reindex time.

## R11 · Graph and task optimisation

### R11-A · WP-R11-A

- **R11-A.01** The Observatory offers a lightweight default, optional 2D and immersive client-rendered 3D views.
- **R11-A.02** Project typed knowledge and operational nodes and relationships from relational data with stable IDs and provenance.
- **R11-A.03** Support search, inspection, filters, chat, Stargate navigation, incremental updates and resource limits.

Proposed check **AT-R11-A** — Disable graph rendering and run a business report. Re-enable it and verify a scoped link opens the correct source.

### R11-B · WP-R11-B

- **R11-B.01** Disable visualisation independently.
- **R11-B.02** Keep Galaxy graphs separate.
- **R11-B.03** The Task Optimisation Engine evaluates procedures asynchronously against cost, latency, reliability and learning overhead.
- **R11-B.04** Promote validated low-risk changes within policy.
- **R11-B.05** Version, monitor and roll back procedures.
- **R11-B.06** Require approval for consequential changes.

Proposed check **AT-R11-B** — Compare an optimised report against identical input. Reject changed totals or lower accuracy and demonstrate rollback.

## R12 · Decision Engine

### R12-A · WP-R12-A

- **R12-A.01** Use deterministic capability checks outside model control.
- **R12-A.02** Default to Level 3 bounded execution and Level 4 for authorised objectives.
- **R12-A.03** Automate eligible minimal and low risk, govern moderate risk and require approval for high risk.
- **R12-A.04** Escalate uncertainty.

Proposed check **AT-R12-A** — Evaluate eligible low-risk reads, uncertain actions and high-risk writes. Return distinct allow, clarify and approval outcomes.

### R12-B · WP-R12-B

- **R12-B.01** Support versioned policies, scoped authorisations, dry runs, observation, recommendations, event and scheduled objectives, deterministic monitoring, bounded retries, safe cancellation, permission-aware caching and audit explanations.
- **R12-B.02** Revalidate authority immediately before effects.

Proposed check **AT-R12-B** — Expire an objective after planning. Deny execution and show the decision version even if the cached plan was permitted.

## R13 · Controlled learning

### R13-A · WP-R13-A

- **R13-A.01** Skill Tree supports Pi-native loading, Agent Skills compatibility, explicit teaching and staged experiential learning.
- **R13-A.02** Keep learning Galaxy-private unless shared through Nexus.
- **R13-A.03** Inspect external skills in isolation and validate dependencies.
- **R13-A.04** Lock protected skills, pin task versions and preserve provenance.

Proposed check **AT-R13-A** — Import a skill privately into staging. Reject a dependency violation. Confirm running tasks keep their original version.

### R13-B · WP-R13-B

- **R13-B.01** Require owner approval for new generated or imported executable code entering production, consequential changes and core releases.
- **R13-B.02** Allow validated low-risk promotion within scope.
- **R13-B.03** Measure Personalisation, Efficiency, Reliability, Knowledge and Skills through PERKS, optional gamification and briefings.
- **R13-B.04** Integrate background evaluation with Dreaming.

Proposed check **AT-R13-B** — Block unattended promotion of executable code. Promote a validated low-risk procedure and measure net savings after evaluation costs.

## R14 · Workflow Manager

### R14-A · WP-R14-A

- **R14-A.01** Use Activepieces CE only.
- **R14-A.02** Reuse supported visual editing and execution through a lightweight adapter.
- **R14-A.03** Maintain portable manifests, a Workflow Registry, version history, dependency tracking, staging and rollback.
- **R14-A.04** Validate conversational creation and alternative adapters separately.

Proposed check **AT-R14-A** — Round-trip an example flow on the selected CE release. Record supported editing, invocation and export paths individually.

### R14-B · WP-R14-B

- **R14-B.01** Prefer existing flows and direct operations.
- **R14-B.02** Govern intelligent steps through AARVAK with Nexus credentials, one trigger owner, durable recovery and verified receipts.
- **R14-B.03** Persist waiting state, bound caches, stream results and release workers under pressure.

Proposed check **AT-R14-B** — Send duplicate triggers during restart. Reconcile one external effect and a single authoritative trigger owner.

## R15 · Tasks and events

### R15-A · WP-R15-A

- **R15-A.01** Task Manager persists human, agent and automation tasks, priorities, deadlines, dependencies, pause and cancellation.
- **R15-A.02** Integrate authoritative external tasks.
- **R15-A.03** Offer calendar, list and timeline views.
- **R15-A.04** Scheduler uses Asia/Colombo by default, natural-language one-time, recurring, calendar-relative and deadline-relative schedules.

Proposed check **AT-R15-A** — Schedule one-time, recurring and deadline-relative events in Asia/Colombo. Restart after a due time and exercise each chosen recovery rule.

### R15-B · WP-R15-B

- **R15-B.01** Event Manager authenticates webhooks and supports bounded polling, conditions, deduplication, aggregation, cooldowns and loop prevention.
- **R15-B.02** Revalidate permissions and budgets on dispatch.
- **R15-B.03** Recover missed schedules by context.
- **R15-B.04** Activate each routine individually and alert on failure.

Proposed check **AT-R15-B** — Deliver duplicate webhooks and a self-triggering event. Check authentication, bounded retries, cooldown and failure notification.

## R16 · Connectors

### R16-A · WP-R16-A

- **R16-A.01** Connector Manager uses a reuse-first registry with separate connector and connection records.
- **R16-A.02** Support direct APIs, local and remote MCP clients and optional server with external exposure disabled.
- **R16-A.03** Discover and test autonomously in isolation.
- **R16-A.04** Owner authorises real access.

Proposed check **AT-R16-A** — Discover a test connector with no live credentials. Verify activation requires an explicit scoped grant.

### R16-B · WP-R16-B

- **R16-B.01** Prioritise ERPNext, Notion, Telegram, local files, email/calendar and Git/GitHub.
- **R16-B.02** Defer Azure DevOps.
- **R16-B.03** Use scoped Nexus credentials, untrusted-output isolation, versioning, pause, rollback, health checks, circuit breakers, bounded pools, pagination, artifact references and cost attribution.

Proposed check **AT-R16-B** — Return a large paginated payload and an expired token. Check size bounds, redaction and circuit-breaker recovery.

## R17 · Security and access

### R17-A · WP-R17-A

- **R17-A.01** The Bastion serves a single owner.
- **R17-A.02** Support password plus TOTP, optional passkeys, step-up checks, session and device management, local authenticated recovery and channel-specific rules.
- **R17-A.03** Resolve the separate passkey-first wording before fixing the login flow.

**Current local prototype amendment, 2026-12-18.** The owner superseded the earlier TOTP and passkey ordering above for this build. Use an AARVAK username and password only. Defer further factors. The original clauses remain for traceability. See [decision history](../tracking/progress.md).

First enrolment uses a local setup command and a one-time Windows UAC approval by the same Windows account. Reject a different administrator. Close initial registration on successful creation. Ordinary login runs without elevation. Neither email nor a Microsoft account is required.

Local Bastion usernames are case-insensitive. Passwords remain case-sensitive. Keep the same owner signed in on this Windows profile across application closure and Windows restarts until explicit sign-out. Require sign-in if the protected session is missing, invalid or no longer bound to the owner.

Proposed check **AT-R17-A** — Revoke a device mid-session. Deny the next request and recover locally with external services disabled.

### R17-B · WP-R17-B

- **R17-B.01** Default-deny service and agent identities.
- **R17-B.02** Prefer LAN/VPN, restrict public endpoints, filesystem, processes, host privileges and egress.
- **R17-B.03** Enforce encrypted transport and storage, secret-safe audit, temporary injection, rotation, incident containment and supply-chain review.
- **R17-B.04** Compare OpenBao with lighter options.

Proposed check **AT-R17-B** — Feed hostile instructions through a connector. Verify no host access, secret disclosure or unapproved destination receives data.

## R18 · Approvals and risk

### R18-A · WP-R18-A

- **R18-A.01** Approval Manager supports standing authority for eligible routines and individual high-risk approvals.
- **R18-A.02** Bind scope, exact action, expiry, one-time consumption and material changes.
- **R18-A.03** Revalidate state before execution.
- **R18-A.04** Support revocation, selective batches, changes, rejection and periodic review.

Proposed check **AT-R18-A** — Modify a target after approval and replay a consumed approval. Both fail before dispatch.

### R18-B · WP-R18-B

- **R18-B.01** Consequential approvals require authenticated AARVAK and applicable step-up checks.
- **R18-B.02** Keep financial integrations read-only initially.
- **R18-B.03** If enabled later, separate preparation and execution, confirm destination changes and enforce cumulative limits, anti-splitting and individual consequential approval across runtimes.

Proposed check **AT-R18-B** — With financial writes disabled, reject even an approved payment. In simulation check destination changes and cumulative split amounts.

## R19 · Inbox and administration

### R19-A · WP-R19-A

- **R19-A.01** The Dispatch keeps typed, searchable, Galaxy-scoped Inbox records linked to sources.
- **R19-A.02** Notification Manager separates delivery from operation state.
- **R19-A.03** Apply priority, quiet hours, approved critical exceptions, redaction, deep links, deduplication, receipts, acknowledgement and bounded escalation.

Proposed check **AT-R19-A** — During quiet hours group normal notices while routing an expressly authorised critical exception once.

### R19-B · WP-R19-B

- **R19-B.01** Provide individually authorised morning, business, end-of-day and PERKS briefings by text and VoiceStudio.
- **R19-B.02** Aggregate only authorised summaries.
- **R19-B.03** Let Bernard preview, validate, version and roll back configuration changes.
- **R19-B.04** Route structural work via AARVAK Development and governed releases.

Proposed check **AT-R19-B** — Change an Inbox preference via Bernard, inspect the impact preview, revert and verify the prior configuration.

## R20 · Resources and budgets

### R20-A · WP-R20-A

- **R20-A.01** Resource Manager enforces a global ceiling, Galaxy limits, an authorised shared reserve and optional provider, account, agent, task and workflow limits.
- **R20-A.02** Use transactional reservations, warnings, hard stops and reconciliation.
- **R20-A.03** Only the owner can raise limits.

Proposed check **AT-R20-A** — Race two synthetic reservations of 60 against a ceiling of 100 with no reserve. At most one admission succeeds.

### R20-B · WP-R20-B

- **R20-B.01** Track subscriptions separately from usage, successful task cost and optimisation savings.
- **R20-B.02** Manage CPU, RAM, VRAM, storage reserve, priorities, dynamic concurrency, backpressure, model residency, workers, Gaming Profile, optional energy and remote inference.
- **R20-B.03** Protect authoritative records and backups.

Proposed check **AT-R20-B** — Start gaming mode under load. Measure RAM and VRAM released and resume eligible deferred jobs once.

## R21 · Audit and receipts

### R21-A · WP-R21-A

- **R21-A.01** TARDIS provides searchable, Galaxy-scoped historical investigation, comparisons, source navigation, targeted reconstruction and governed export.
- **R21-A.02** Preserve significant events in protected append-oriented history with selective tamper evidence and explicit corrections.
- **R21-A.03** Separate logs, metrics and audit records.

Proposed check **AT-R21-A** — Correct an audit entry by appending a linked record. Compare the historical state and test isolated replay.

### R21-B · WP-R21-B

- **R21-B.01** Correlate actor, scope, decision, versions and evidence.
- **R21-B.02** Distinguish execution from verification, including partial and uncertain outcomes.
- **R21-B.03** Verify uncertain writes before retry.
- **R21-B.04** Fail closed on consequential operations without mandatory audit.
- **R21-B.05** Apply category retention and privacy rules.
- **R21-B.06** Replay in isolation by default.

Proposed check **AT-R21-B** — Lose a write acknowledgement. Record unknown status, reconcile before retry and deny new consequential actions if audit persistence fails.

## R22 · Document Forge

### R22-A · WP-R22-A

- **R22-A.01** Use a running authorised LLM first for understanding, drafting and extraction, with vision where needed.
- **R22-A.02** Preserve originals, authoritative sources and Galaxy-specific templates.
- **R22-A.03** Use typed versioned schemas, field provenance, uncertainty, duplicate detection and reconciliation.

Proposed check **AT-R22-A** — Extract a synthetic bilingual invoice with an approved model. Preserve source locations and mark unreadable fields for review.

### R22-B · WP-R22-B

- **R22-B.01** Keep deterministic totals, numbering, validation, editable and PDF/spreadsheet exports, previews, approval, delivery and verification separate.
- **R22-B.02** Support English and Sinhala, safe ingestion, lazy processing and archive/history links.
- **R22-B.03** Benchmark against hosted services early and add local parsers or OCR progressively.

Proposed check **AT-R22-B** — Reject an arithmetic mismatch and duplicate number. Change the recipient after approval and require new authority.

## R23 · Personal

### R23-A · WP-R23-A

- **R23-A.01** One configurable workspace covers tasks, calendars, objectives, routines, workload, second-brain knowledge, career, study, supervision, personal projects, property, contacts, travel, household and assets.
- **R23-A.02** Preserve external sources.
- **R23-A.03** Distinguish inferred and confirmed preferences.

Proposed check **AT-R23-A** — Reschedule a linked Notion task. Preserve one authoritative item and show changes in a personal briefing.

### R23-B · WP-R23-B

- **R23-B.01** Track budgets, subscriptions, currencies, repayments and receipts with read-only financial connections.
- **R23-B.02** Enable health features only with explicit consent and sensitive-data controls.
- **R23-B.03** Authorise communications and routines individually.
- **R23-B.04** Use shared modules and dashboards.

Proposed check **AT-R23-B** — Submit a duplicate repayment receipt. Prevent duplicate updates. Confirm health features stay inactive before opt-in.

## R24 · HelaGen

### R24-A · WP-R24-A

- **R24-A.01** Organise clients and projects inside HelaGen.
- **R24-A.02** Support executive reporting, commitments, leads, sales, project scope and effort, contracts, invoicing, profitability, forecasting, products, research, campaigns and external workforce coordination.
- **R24-A.03** Keep sole-owner access.

Proposed check **AT-R24-A** — Retrieve a client quote in a project containing two clients. Confirm the other client never enters context.

### R24-B · WP-R24-B

- **R24-B.01** Reuse existing systems.
- **R24-B.02** Draft messages automatically, send authorised routine communications and obtain consequential approvals.
- **R24-B.03** After core readiness integrate organisation and selected personal GitHub repositories.
- **R24-B.04** Defer business Azure and Azure DevOps.
- **R24-B.05** Monitor authorised builds, infrastructure, dependencies, domains and costs.

Proposed check **AT-R24-B** — Limit a Git account to one repository. Deny a second repository and require owner approval for consequential client mail.

## R25 · Adhikari Osusala

### R25-A · WP-R25-A

- **R25-A.01** ERPNext remains authoritative and operates independently for staff POS and physical workflows.
- **R25-A.02** Retain current hosting initially.
- **R25-A.03** Upgrade gradually through compatibility testing and recoverable releases.
- **R25-A.04** Start with read-only reporting, then preparation, then separately authorised writes.

Proposed check **AT-R25-A** — Disconnect AARVAK from a test ERPNext environment. Confirm staff POS continues and stale reports are marked.

### R25-B · WP-R25-B

- **R25-B.01** Provide sourced bilingual reporting, historical comparison, anomalies, forecasts, exports and individually authorised text/voice briefings.
- **R25-B.02** Reconcile POS, suppliers, receipts, stock ledger, warehouses, prices, margins, credit, payments, units, BOMs, repacking and yield.
- **R25-B.03** Use approved conversions.
- **R25-B.04** Keep ERPNext safeguards intact.

Proposed check **AT-R25-B** — Compare invoice-updates-stock and separate receipt paths. Verify warehouse, ledger quantity, partial payment and liability without writing.

## R26 · Engineering

### R26-A · WP-R26-A

- **R26-A.01** The Foundry uses Pi, scoped local Git and GitHub workspaces, isolated branches or stronger sandboxes, versioned toolchains and existing utilities.
- **R26-A.02** Before coding, check The Codex and get owner confirmation of unresolved business rules and acceptance criteria.
- **R26-A.03** Provide progress, diffs, previews and tests without an integrated IDE.

Proposed check **AT-R26-A** — Submit an ambiguous pricing request. Check that clarification precedes coding and the accepted criteria link to the diff.

### R26-B · WP-R26-B

- **R26-B.01** Support incremental code indexing, planning, changes, review, automated tests, dependency auditing, CI/CD and recovery.
- **R26-B.02** Allow bounded autonomous development and staging within policy.
- **R26-B.03** Require owner production approval initially and for core self-development.
- **R26-B.04** Preserve releases and migration plans.

Proposed check **AT-R26-B** — Run checks in isolation. Display skipped checks accurately and block production deployment without approval.

## R27 · Research

### R27-A · WP-R27-A

- **R27-A.01** Research Console selects Quick Lookup, Standard Research, Deep Research or Continuous Intelligence.
- **R27-A.02** Default to Standard for external investigation.
- **R27-A.03** Reuse current evidence.
- **R27-A.04** Support authorised public, academic, internal, uploaded and connected sources.

Proposed check **AT-R27-A** — Compare independent and conflicting sources. Open the cited passage and mark unsupported conclusions uncertain.

### R27-B · WP-R27-B

- **R27-B.01** Assess authority, independence, conflicts, freshness and limits.
- **R27-B.02** Separate fact from interpretation.
- **R27-B.03** Cite inspected evidence through Stargate.
- **R27-B.04** Store useful results in The Archives and approved decisions in The Codex.
- **R27-B.05** Monitor approved topics by deterministic change detection.
- **R27-B.06** Authorise executable work separately.

Proposed check **AT-R27-B** — Repeat a monitored lookup with unchanged evidence. Avoid a new synthesis call and keep private search terms local.

## R28 · Recovery

### R28-A · WP-R28-A

- **R28-A.01** The Zero Room orchestrates encrypted incremental backups targeting 3-2-1 without compulsory cloud cost.
- **R28-A.02** Use hourly critical recovery points, broader daily backups and tiered retention.
- **R28-A.03** Target 1 hour critical RPO and 4 hours core RTO with suitable replacement infrastructure.
- **R28-A.04** Track missed coverage.

Proposed check **AT-R28-A** — Disconnect the backup target. Show the missed recovery point and report actual coverage per destination.

### R28-B · WP-R28-B

- **R28-B.01** Support external HDD, independent keys, protected copies, optional offline kit and verified system or Galaxy migrations.
- **R28-B.02** Exclude raw credentials from ordinary exports.
- **R28-B.03** Major restoration requires owner approval.
- **R28-B.04** Reconcile tasks, current permissions, schedules and external effects before resuming.
- **R28-B.05** Keep ERPNext independent.

Proposed check **AT-R28-B** — Restore without a working model into an isolated environment. Time recovery and stop old approvals from resuming external writes.

## R29 · Infrastructure

### R29-A · WP-R29-A

- **R29-A.01** The Engine Room manages the existing WinUtil-customised Windows 11 gaming PC.
- **R29-A.02** Select WSL2, native components and containers by measured compatibility.
- **R29-A.03** Use one primary host, optional authenticated workers, a modular monolith, independent services, private access and lightweight monitoring.

Proposed check **AT-R29-A** — Compare native and WSL2 placements on the owner host. Capture idle and loaded measurements separately.

### R29-B · WP-R29-B

- **R29-B.01** Support reproducible manifests, startup readiness, bounded recovery, optional UPS, protected storage, transient staging and separate private VPS Git repositories for development and eligible governed data.
- **R29-B.02** Scan exports, encrypt sensitive payloads and keep recovery keys separate.
- **R29-B.03** No mandatory Kubernetes.

Proposed check **AT-R29-B** — Simulate restart, unplugged HDD and secret-bearing export. Recover queues, notify owner and block publication.

## R30 · Verification

### R30-A · WP-R30-A

- **R30-A.01** The Hall of Trials independently links versioned requirements, criteria, implementation, tests and evidence.
- **R30-A.02** Prefer deterministic checks, with AI assistance for subjective evaluations.
- **R30-A.03** Run relevant event-driven and scheduled tests within resource budgets.

Proposed check **AT-R30-A** — Link a release candidate to its requirement, test revision, environment and evidence. Distinguish blocked from failed.

### R30-B · WP-R30-B

- **R30-B.01** Cover functional, isolation, privacy, financial, model, voice, document, research, engineering, recovery and performance risks.
- **R30-B.02** Block critical failures.
- **R30-B.03** Distinguish passed, failed, inconclusive, skipped, blocked and untested.
- **R30-B.04** Measure actual Windows baselines and Gaming Profile behaviour before setting thresholds.

Proposed check **AT-R30-B** — Inject a critical failure and a skipped test. Reject release and retain both results without counting either as passed.

## R31 · Technology and delivery

### R31-A · WP-R31-A

- **R31-A.01** Start with Rust, Axum, Tokio, SQLx, PostgreSQL, pgvector, filesystem artifacts, TypeScript Pi adapter and official MCP SDK reuse.
- **R31-A.02** Compare Svelte with React, Cedar with OPA, memory alternatives and Ollama with llama.cpp.
- **R31-A.03** Prefer compiled static PWA assets and client-side Three.js.

Proposed check **AT-R31-A** — Build a minimal adapter slice twice from pinned inputs and record toolchain versions and compatibility gaps.

### R31-B · WP-R31-B

- **R31-B.01** Use version-pinned tools, established scheduling and testing utilities, on-demand Python when justified, authorised search APIs or SearXNG evaluation and CE-only Activepieces.
- **R31-B.02** Test Windows placement, sandboxing and costs.
- **R31-B.03** Obtain owner approval for consequential changes.
- **R31-B.04** Avoid premature dates.

Proposed check **AT-R31-B** — Compare alternative designs under the same workload. Record pass criteria, licence boundaries and owner decisions for material changes.

## R32 · Voice Interface

### R32-A · WP-R32-A

- **R32-A.01** Use the owner’s existing authorised Bernard clone in VoiceStudio.
- **R32-A.02** Keep one identity across Galaxies.
- **R32-A.03** Start with VoiceStudio transcription and synthesis, stream where supported and evaluate Pipecat and self-hosted WebRTC.
- **R32-A.04** Design sessions early.
- **R32-A.05** No separate voice agent, Piper or Fish Audio fallback.

Proposed check **AT-R32-A** — Load the existing saved Bernard profile by ID. Check local wake word and voice fallback when the worker is unavailable.

### R32-B · WP-R32-B

- **R32-B.01** Offer push-to-talk, opt-in conversation and local “Hey Bernard”.
- **R32-B.02** Enable interruption, scoped navigation, transcripts, per-device controls, quiet hours and spoken briefings.
- **R32-B.03** Preserve text fallback.
- **R32-B.04** Prefer internet voice, defer conventional telephone until authorised.
- **R32-B.05** Protect profiles, permit rollback and require owner approval for changes.

Proposed check **AT-R32-B** — Interrupt playback while a task runs. Confirm task continuity, no default audio retention and denial of spoken high-risk approval.
