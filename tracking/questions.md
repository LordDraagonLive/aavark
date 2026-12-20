# Open decisions

No question below prevents P0-01.

| When | Who resolves it | Required outcome |
|---|---|---|
| Before execution presets | Owner | Define the four R05 execution modes separately from R07 connectivity modes and R12 autonomy. |
| Before external routing | Owner | Name and define all four classification levels and provider clearance. Until then use synthetic examples. |
| Before paid or live use | Owner | Set actual global and Galaxy budgets, approval thresholds, accounts and standing grants. |
| Before automated workflow activation | Engineer then owner if gaps | Prove free CE capabilities. Return unsupported requirements for decision. |
| Deferred until owner resumes ERPNext | Owner and engineer | Confirm version, reporting definitions, units, payment workflows and read scopes. |
| Before GitHub connector access | Owner | Verify repository allowlist and granted operations. |
| Before recovery claims | Engineer | Verify target availability, independent key recovery and measured off-site coverage. |
| Before voice activation | Engineer and owner | Confirm saved profile ID, rights and installed VoiceStudio capabilities without copying voice data into Git. |

Amended 2026-12-18 · R17-A.01–03. Use username and password only for the current local prototype. Defer TOTP and passkeys. Require one-time UAC approval by the same Windows account.

Resolved 2026-12-18 · R17-A.02. Ignore username capitalization, preserve password case and retain the local login across restarts until explicit sign-out.

Resolved 2026-12-18 · R17-A.01–03. First enrolment uses the designated local Windows account and a local setup command. No email or Microsoft account required.

## R26 and R29-B public source scope

Only reviewed, sanitised changes may be published with explicit owner approval. Keep provider configuration and private records local. Foundry edits, checks and checkpoints require separate approvals. The owner merges the pull request. Verified master updates install automatically after checks. Additional projects require explicit registration and project-specific grants. Local debugging uses observed failures and selected context. Metered Pi cloud chat is limited to new Public messages. Never purchase credits automatically. Verified master updates require backup, health and data checks.

FreeLLMAPI: selecting the connector delegates model choice and automatic provider fallback to the active router chain. This supersedes manual switching within that chain, not Public-only dispatch or the no-purchase rule. No named profile is required.
