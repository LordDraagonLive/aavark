# AARVAK interface design · Review 02

**Visual direction approved 2026-12-19** · [Open the interactive preview](index.html) in a browser from the local checkout. No server, account or install needed. All data is illustrative. Keyboard shortcut Ctrl+K opens view search. Escape closes a dialog. Reload clears the sample decisions.

## Confirmed direction

The Observatory opens after sign-in. Windows and the installable web app share navigation, adapting to the available width. The Observatory and individual Galaxy landing pages use cinematic planetary art. The same planet, blue-black atmosphere, soft light and glass panels continue through all work screens, dimmed behind text and decisions. The reference informs the atmosphere, typography and visual hierarchy. The planet and four Galaxy scenes were generated for this draft. The AARVAK mark and system symbols are drawn in SVG.

The restored planet and Review 02 visual design are approved. Sample workflows and business rules remain illustrative. [Project scope](../scope.md), [requirements](../SRS.md) and [owner amendments](../../tracking/questions.md) govern implementation. Screens do not confer permissions. See the desktop README for connected features.

### What to look for in review 02

The Observatory uses the original blue-green planet with sunlight cresting its upper-left edge and a small moon. Follow the three lights along the orbit. The glow slowly changes, and the star field drifts independently. Open a Galaxy to see its tile become the landscape. The same scene follows you into the scope selector and Bernard's conversation panel.

| Galaxy | Visual cue |
|---|---|
| Personal | A moon above a mountain valley |
| HelaGen | An exploration craft with illuminated engines |
| Adhikari Osusala | Dew on a fern |
| AARVAK Development | A ringed world with a cool silver edge |

**Pause motion** freezes the sky and orbit. **Hide artwork** removes the decorative layers. Both controls live below the content. The preview honours system reduced motion, suspends ambient animations in hidden tabs and keeps these choices in memory for this page only.

### Review in five minutes

1. Open the Observatory. Select **HelaGen** and read the next task. Open **Ask Bernard**, then **Memory Manager**. Check that you can always identify the current Galaxy.
2. Open **Inbox** and choose **Request changes** on the sample. Switch to **Personal** in the header. Check its Inbox, then return to HelaGen. No messages or commands leave this preview.
3. Open **Systems → The Foundry → Inspect checks**. Expand a result. Use Ctrl+K to find **TARDIS** and compare the two revisions.
4. Try a phone-width window. Use the lower navigation and toggle **Hide artwork** on the Observatory. Check long names, especially AARVAK Development.

The preview contains four Galaxy examples, a read-only conversation, tasks, memory history, simulated decisions and twelve system views. Foundry, TARDIS, Engine Room and Hall of Trials demonstrate dashboard patterns. Other system views are summary sketches. Auth, live chat, uploads, graph rendering, voice, worker control and cross-device persistence are design specifications only.

## Navigation and scope

| Destination | Primary question | First useful action |
|---|---|---|
| Observatory | Where should I work? | Enter an authorised Galaxy, resume Bernard in the shown scope or open the Inbox |
| Bernard | What were we working on? | Resume, start or branch a conversation, inspect sources and linked tasks |
| Inbox / The Dispatch | What needs my attention? | Read a scoped notice, review an exact request or follow a receipt |
| Systems | What is running and what is verified? | Find a tool by purpose, check its scope and inspect supporting evidence |

The brand returns to the Observatory. Keep the active Galaxy beside search in the header. Work pages repeat it in a breadcrumb. Host-wide controls must say **This device** or **Space** where the Galaxy breadcrumb would otherwise imply local effects. With no current grant show **Choose a Galaxy** and disable scoped actions. Never silently select the first visible business. The preview starts with a synthetic Personal selection.

- **Switching.** Stop showing the previous thread, search results, notifications and cached previews before loading the destination. Keep drafts keyed to their original scope. Recheck grants on history navigation, reconnect and deep links. Reject late updates for old scopes. Retain running tasks under their original identities.
- **Nexus.** A share review names the owner, source, destination, fields, duration and dependencies. Show a redacted preview and a revoke path. Revocation clears derived views. No direct links between Galaxy records.
- **Stargate.** A citation opens the precise permitted revision or section in an inspector. Preserve the return position. On denial, show “This source is unavailable” without leaking its title. On stale data, show observation time and refresh status.
- **Galaxy management.** Keep create, template, import and export under the switcher’s management view. Show inherited settings versus overrides. Preview dependencies and paused work before retirement. Retain independent dashboard layouts.

### Same product across devices

| Surface | Layout and boundaries |
|---|---|
| Windows Tauri 2 and wide browser | Shared Svelte shell. Centred top navigation, active scope at right, contextual list beside detail, optional source inspector. Native capabilities go through a desktop adapter. |
| Installable web app | Same routes and task IDs. Resume authenticated sessions after server checks. Show last sync, offline status and pending edits. No offline replay of approvals. Keep Windows-only enrolment and local paths out of the browser. |
| Tablet and narrow desktop | Collapse the inspector to a sheet. Use two Galaxy columns. Keep labels visible and respect zoom. |
| Phone and optional Android companion | Four labelled lower destinations above the safe area. Keep scope visible at the top. One detail per screen, back returns to the prior list position. Move the composer above the keyboard. Use OS permissions only for features explicitly enabled. |
| Bernard side panel | Current scope, concise answer, citation, expand and dismiss. Transfer a draft to full chat with its scope intact. Closing the panel leaves work running. |
| Ambient Bernard and voice | Compact status, microphone, playback stop, text fallback and full-view link. Indicate listening, thinking, speaking and muted in words. Opt-in wake and conversation per device. “Stop speaking” only stops playback. “Cancel that task” requires identifying the task and checking authority. |
| CLI, REST and webhooks | Use matching names, IDs and status vocabulary. Return structured errors and receipt references. No visual skin required. |
| Email, Telegram and eventual calls | Redacted notices and authenticated deep links where permitted. Keep consequential approvals inside AARVAK. Conventional calls deferred. WhatsApp excluded. |

## Visual system

The greeting and one useful next action share the opening view. Keep the illuminated limb away from text. Orbit lines are decoration. Use a local static image with a black gradient and optional artwork suppression. A disabled or failed image leaves all navigation usable. Use frosted glass navigation and panels. Use stronger dark fills under decisions, documents and tables. Keep ambient effects behind content.

| Role | Proposed value | Use |
|---|---|---|
| Space / workspace / panel | #000000 / #070A0D / #12181E | Landing canvas, daily work, reading surfaces |
| Main / supporting text | #F4F6F8 / #BAC3CC | Body, labels, secondary detail |
| Sage | #C6E8B6 | Active context, focus outline and active status |
| Ice / sand / iris | #B6D7F4 / #F4D7B6 / #CEBEFF | Optional secondary accents for illustrations |
| Caution / error | #FFD195 / #FFABA7 | Pair with icon, explicit status and corrective action |
| Controls | Near-white primary, slate secondary | Use a verb and object. Avoid a preselected approval or destructive choice. |

Use Segoe UI on Windows and system sans elsewhere. Provide Sinhala-capable fallback such as Nirmala UI. Headline 42–104 px at weight 300, page title 36–66, section title 24, body 16 with 1.55 line height, actions 14. Reserve spaced uppercase for short Latin metadata. Keep Sinhala in natural case and spacing. Use tabular numbers, explicit currency, units, sign, precision, period and time zone.

Base spacing 4 px. Panels use 16–24 px padding and 24 px corners. Controls use 16 px corners and at least 44 px high hit areas. Four landing cards above 1100 px, two below, one at 380 px and under. Lower navigation at 900 px and under. Prefer natural wrapping to clipped names. Reading measure around 52–70 characters.

### Accessibility and performance

- Support keyboard navigation, visible focus, modal focus return, labelled controls, logical headings, landmark navigation, zoom, forced colours and non-colour status markers. Announce complete meaningful stream changes without reading every token. Validate contrast, English and Sinhala text expansion and 200% zoom before shipping.
- Use subtle ambient motion where enabled. Provide static fallback and respect reduced motion. Check reduced transparency before shipping. Provide a lightweight list, searchable 2D map and optional client-rendered 3D Space. Preserve selection across views. Never require a graph for retrieval. Provide a text equivalent for every chart.
- Under Gaming Profile propose pausing decorative work and using the lightweight list. Show why workers are waiting. Keep chat, cancel, current state and recovery available. Measure on Windows before choosing resource thresholds.

## Screen and interaction catalogue

| Area | Design contract |
|---|---|
| Bastion · R17 | One-time Windows setup explains same-account UAC. Sign-in shows username and password, case-insensitive username, case-sensitive password, no email. Valid local sessions survive restart until sign-out. Clear credentials and sensitive views on sign-out. Provide authenticated recovery independent of Bernard. |
| Bernard · R02, R05–09, R32 | One identity in all Galaxies. Session list, branch/edit history, readable Markdown, source chips and a composer with Send and Stop. Show actual model, fallback and cost. Separate connectivity, execution, autonomy, routing and appearance. Keep undecided presets unset. On disconnect distinguish interrupted generation from continuing tasks. |
| Memory Manager, The Archives and The Codex · R09–10, R13 | Distinguish memories, original sources and approved decisions. Show provenance, freshness, version, authority and corrections. Preview a local ChatGPT archive, select conversations, confirm target Galaxy and count, then report imported, duplicate and failed items. Explicitly choose use in chat. Surface conflicts without overwriting an approved decision. |
| Tasks, calendar and workflows · R14–16 | List, calendar and timeline share task IDs. Show authoritative source, Asia/Colombo schedule, dependencies and trigger owner. Separate pause, cancel and notification dismissal. Expose CE version, staging, readback, rollback and connector health. Open authorised third-party editors in their own interface. |
| Inbox and Approval Manager · R18–19, R21 | Group by Galaxy and urgency. Show exact action, destination, scope, changed fields, cost, evidence and expiry. Offer Approve, Request changes and Reject. Revalidate each selected action. A changed or expired request requires fresh review. Show authorised, dispatched and verified separately. Investigate uncertain effects before retrying. |
| Workforce, Model Laboratory and Skill Tree · R06, R08, R11–13 | Display parent, worker, inherited access, remaining limits, version and cancellation. Compare quality, latency, cost and evaluation overhead. Show rollback and approval requirements. Keep prompts separate from protected controls. |
| Foundry · R26 | Present accepted outcome, isolated branch, diff, dependency review, preview and test evidence. Link release review to the Hall of Trials. Keep editing in external tools. |
| TARDIS · R21 | Search scoped events, compare revisions and follow receipt references through Stargate. Clearly label reconstruction, replay and export. |
| Engine Room · R20, R29 | Show device, Gaming Profile, CPU, RAM, VRAM, storage, queues and model residency. Separate reserved usage, actual cost, subscription and measured savings. Explain a hard stop and how to resolve it. |
| Hall of Trials · R30 | Requirement → criterion → build → check → evidence. Distinguish passed, failed, inconclusive, skipped, blocked and untested. Critical failures block release. |
| Zero Room · R28 | Show missed backup coverage, key availability, last verified independent restore and affected scope. Preview recovery target and reconciliation. Require approval for major restore. Leave pending effects paused. |
| Document Forge and Research Console · R22, R27 | Split source and draft. Mark extracted fields, revisions, deterministic totals and uncertainties. Separate draft, issue, export and delivery. Label research mode, conflicts, freshness, cited evidence and interpretation. |
| Administration · R03.9, R07, R16–20 | Separate device, Space and Galaxy settings. Show inherited values, edit preview, affected grants, validation, history and rollback. Include appearance, language, channel permissions, quiet hours, budgets, connector health and local sign-out. |

### Galaxy landing content

- **Personal** offers planning, documents, learning and personal budgets. Require explicit activation for sensitive tracking.
- **HelaGen** highlights commitments, delivery milestones, estimates and authoritative work links. Separate internal drafts from outbound communications.
- **Adhikari Osusala** shows disconnected status while ERPNext is deferred. When authorised, use read-only reconciliation views with metric definitions, units, period, last sync and exceptions. Never turn missing data into zero.
- **AARVAK Development** connects requirements, branches, release proposals and verification. Keep production approval separate.

## Review before implementation

Prototype the shared shell against disposable state, including a revoked deep link, stale approval, offline resume, empty Galaxy, conflicting memory, long bilingual text, disabled graph and keyboard-only flow. Verify host-level versus Galaxy-level labels, phone safe areas, screen-reader behaviour and Gaming Profile under load. The preview does not establish Phase 5 acceptance or production readiness.
