# Pi subscription options · 2026-12-17

The owner requested these options for AARVAK Development. The [offline catalog](../experiments/p0-02/pi/subscriptions.ts) registers three Pi 1.10.0 OAuth providers against two reported subscriptions. It returns metadata only. No account is signed in through this experiment, and the existing Ollama adapter has no cloud fallback.

| Option | Pi provider | Owner's intended use | Offline check |
|---|---|---|---|
| ChatGPT Plus | `openai` | Architecture, complex engineering and debugging | OAuth present, inactive |
| GitHub Copilot | `github-copilot` | Implementation, refactoring and alternative models | OAuth present, inactive |
| Codex through ChatGPT Plus | `openai-codex` | Available for later selection. No separate task assignment specified. | OAuth present, inactive |

[Pi's subscription guide](https://github.com/earendil-works/pi/blob/v1.10.0/packages/coding-agent/docs/subscriptions.md) describes the two ChatGPT routes and Copilot sign-in. The Codex route uses the plan's Codex allowance. It does not give Pi control over the desktop app, access to open sessions or another budget. [Codex App Server](https://developers.openai.com/codex/app-server) would be a separate integration and has not been enabled. Neither route imports credentials from the installed application.

Account eligibility, model lists and quotas are unverified. [OpenAI's sign-in guide](https://developers.openai.com/siwc/quickstart) distinguishes identity from consent for plan usage. Before any live test, verify that the client and account qualify, confirm the permitted data and cost limits, and obtain a scoped owner grant. Keep external routing disabled until those checks pass. Keep real tokens out of the worker and Git.

## Reproduce offline

With the P0-02 locked dependencies installed, run in `experiments/p0-02/pi` using the [recorded versions](versions.tsv).

```powershell
tsc.cmd subscriptions.ts check-subscriptions.ts --strict --noEmit --allowImportingTsExtensions --target es2022 --module nodenext --types node --skipLibCheck
node --permission --allow-fs-read=./subscriptions.ts --allow-fs-read=./node_modules --allow-fs-read=./package.json check-subscriptions.ts
```

Strict type checking passed. The [check](../experiments/p0-02/pi/check-subscriptions.ts) verified three provider IDs, two plan labels and inactive routing. The Pi registry used fresh in-memory storage with no ambient credential lookup. Each provider had an OAuth login function, no resolved authentication and no authenticated models. A negative test with network permission granted stopped before registration. No sign-in, model call or external data transfer occurred during the checks.
