# Session handoff

Current state — P0-01 complete. P0-02 and [P0-03](p0-03.md) passed their approved synthetic checks. Resume in [Pi](pi-handoff.md) for P0-04 planning. The developer CLI lists all four providers. The [product subscription catalog](pi-subscriptions.md) remains inactive. No production capability is enabled.

Append a dated entry with task and clause IDs, owner-confirmed criteria, branch or revision, work performed, commands, observed outcomes, evidence locations, skipped checks, risks, cleanup or rollback, open questions and next independent step.

## 2026-12-17 - Local Git object-format conversion

Scope: N/A; source-control compatibility only. No AARVAK product scope or matrix clause changed.

The source repository at `C:\Projects\Aarvak` remains on SHA-1 at `master` (`3415299`). Its GitHub remote advertises SHA-256 and has no refs. After owner approval, cloned the empty remote into `C:\Projects\Aarvak-sha256` and transferred the two local commits with `git fast-export --all | git fast-import`.

Verification: destination reports SHA-256 and contains two commits. Tracked paths, committed blob contents, authorship, timestamps and messages match the source; commit IDs were rewritten. The source remains unchanged. `py -3 tools/check.py` passed (32 sections, 64 groups, 236 clauses, 64 draft checks and 10 Phase 0 tasks; no live tests).

Limit: no push was performed; `origin/master` is still absent. The converted clone's upstream will become valid after a successful push.

Rollback: retain the original SHA-1 repository. If the converted copy is not wanted, remove only `C:\Projects\Aarvak-sha256`; no remote changes have been made.

Next safe step: owner reviews the converted clone and explicitly authorizes any push.

## 2026-12-17 — P0-01 and Phase 1 readiness

Reviewed on `master` at `1adbe45`. Scope includes R05-A/B, R29-A.01–02, R30-A.01 and R31-A.01–02. See [readiness review](phase-1-readiness.md) for the proposed Phase 1 walkthrough, open decisions and synthetic request-to-receipt trace. Local host observations are in ignored `tracking/environment.local.md`. No new acceptance criteria or product decisions were approved. No matrix status changed.

Read the baseline, SRS, scope, decisions, proposed architecture, contracts, backlog and tracking files. PowerShell `ConvertFrom-Json` and `Group-Object` checks found matching phase and package references across 64 groups, 28 packages starting in Phase 1, 64 proposed scenarios and 236 untested clauses. `py -3 tools/check.py` passed on the host and `python tools/check.py` passed in the workspace. These check documentation and synthetic examples only.

`Get-Command`, `Get-CimInstance` and version queries recorded the host inventory. Rust and Node were unavailable on PATH. WSL reported it was not installed. Native build readiness is unconfirmed and WSL2 comparison is blocked. P0-02 through P0-10 remain unexecuted. No installs, live integrations, model calls, performance tests or restores were attempted.

`git rev-parse --show-object-format` and `git branch -vv` show this checkout uses SHA-256 and has a local tracking ref for `origin/master` at the same commit. The conversion entry above is historical. No remote query or push was performed.

Rollback by removing this entry, restoring the prior status line and removing only the two new review files. Preserve the earlier conversion entry. Next confirm the proposed P0-02 mock check and resolve toolchain availability before building. Review evidence and material gaps in P0-10 before Phase 1.

## 2026-12-17 — P0-01 recheck and P0-02 prerequisite hold

On `master` at `1adbe45`, rechecked P0-01 against `START.md` and `backlog/phase-0.md` for R29-A.01–02, R31-A.01, R05-A.01 and R21-B.02. Owner requested a pause before any download. No acceptance or scope change.

`python tools/check.py` passed. Additional in-memory Python assertions matched the request fields, action, SKU, event envelope, task ID, receipt fields and four synthetic decisions in `contracts/examples.json` to the [paper trace](phase-1-readiness.md#p0-01-paper-trace). The fixture supplies no ledger data for independent verification. No product test or matrix change.

Host `Get-CimInstance` confirmed the previous inventory. `Get-Command` and `Test-Path` found no usable Rust or Node toolchain or native Windows build prerequisites in the locations checked. Details in ignored `tracking/environment.local.md`. P0-02 mock blocked before build. Real Pi and later experiments untested. No downloads, installs or settings changes.

Resume when the owner specifies how to supply the tools. Verify availability and confirm the [proposed mock criteria](phase-1-readiness.md#next-decision) before implementation. Rollback only this entry, the status line change and the local inventory recheck section.

## 2026-12-17 — P0-02 Windows development tools

On `master` at `1adbe45`, the owner lifted the download hold for Rust, Cargo, Node.js, npm and TypeScript and requested discovery only for MSVC and the SDK. R29-A.02, R31-A.01 and R31-B.01 preparation only. No matrix changes or mock acceptance decisions.

Verified installer and archive SHA-256 values with `Get-FileHash`. Used `rustup-init -y --profile minimal --default-host x86_64-pc-windows-msvc --default-toolchain stable`, the official Node LTS ZIP and `npm install --save-exact --package-lock-only typescript@7.0.2` followed by `npm ci` with scripts disabled. Retried rustup with its required filename prefix and used Node to validate npm's lockfile after PowerShell rejected the empty root key. See [versions](versions.tsv) and ignored `tracking/environment.local.md` for pins, paths and outstanding advisory reviews. These are local development tools. No application dependencies were added.

A fresh PowerShell process with the persisted PATH resolved all five version commands under unchanged Restricted policy. On host and sandbox, `tsc --strict --target es2022` and Node ran a disposable sample, and `tsc --strict --noEmit` rejected a string assigned to a number (TS2322). `cargo check --offline` passed. `cargo build --offline --locked` failed with exit 101, linker link.exe missing. Registry and local filename searches could not establish a usable SDK or MSVC installation. Inaccessible paths remain inconclusive. P0-02 mock and real Pi untested.

Scratch projects and temporary downloads removed. To roll back, first check for subsequent use, then uninstall this new rustup installation with `rustup self uninstall`, remove just the two new Node and TypeScript version directories and their user PATH entries, and revert this task's tracking edits. Next verify the owner's MSVC and SDK findings by repeating the offline build before the proposed mock.

## 2026-12-17 — P0-02 portable toolchain in progress

R29-A.02 and R31-A.01/B.01, master at `1adbe45`. WinGet verified and installed `JonathanMarler.msvcup` version `2026_11_19` for this user. Started `msvcup install <kit> autoenv msvc-14.44.17.14 sdk-10.0.26100.18 --channel vs17-release --manifest-update-off` under local Programs in Aarvak-MSVC. All 95 URLs and hashes in the adjacent lockfile matched Microsoft's manifest. A separate prefetch was stopped after file sizes differed from the manifest. The sample SHA-256 matched. Removed the four partial prefetch files.

At 19:14 local time `Get-Process msvcup` still showed the installer running. The SDK, compiler and Rust link are unverified. `winget show` identified Microsoft.VisualStudio.BuildTools 18.13.2 as a separate bootstrapper using Visual Studio Installer. Reviewed the command only. No second install or matrix change. Check the portable process and verify a native build before proceeding. Rollback after the process exits by removing only this new kit and lockfile and using `winget uninstall --id JonathanMarler.msvcup -e` if no longer needed.

## 2026-12-17 — P0-02 portable download stopped

R29-A.02 and R31-A.01, master at `1adbe45`. Matched the AARVAK install command and start time before `Stop-Process`. Confirmed exit with `WaitForExit` and zero remaining `msvcup` processes with `Get-Process`. Retained the partial kit, lockfile, cache and manager for a possible retry. No Microsoft bootstrapper was launched. Only this log changed in the repository. Native builds remain blocked. Confirm the installation route before retrying the recorded command or switching installers, then verify linking.

## 2026-12-17 — P0-02 owner decision and native verification

On `master` at `1adbe45`, the owner selected "Approve the offline P0-02 mock test" for R05-A.01–02, R05-B.01–02 and R31-A.01. Stream one Rust to TypeScript mock turn with one synthetic `stock.read` result, cancel a second in-flight turn, and fail on a surviving worker or a proposal after cancellation acknowledgement. Record ordered redacted events, timing and exit status. No downloads, live services, product policy or real Pi run authorised by this decision.

The owner's Microsoft installation supersedes the stopped portable setup for testing. `vswhere` found both requested components, a complete Build Tools 2026 installation and no reboot requirement. Temporary x64 probes passed `cl /std:c++17 /W4 /WX`, `link` against kernel32, Win32 execution and `rc`. `cargo check --offline` and locked offline debug and release builds automatically found the linker. Both executables ran Node on strict TypeScript output. A deliberate type error produced TS2322. Corrected an initial relative executable path in the probe and removed disposable builds. No machine settings changed.

## 2026-12-17 — P0-02 offline evidence

Same revision and scope as above, plus R31-B.01. Added the isolated Rust crate, Cargo.lock, worker.ts and run.py in `experiments/p0-02`. Updated `tracking/versions.tsv` and local inventory. Fixed an initial runner syntax error and reproduced Node exit 134 with an empty environment. Passing SystemRoot alone resolved Windows crypto startup.

Ran `python experiments/p0-02/run.py` twice from fresh temporary builds after the final edits. Both passed the approved baseline and five deliberate failure checks with all direct worker exits observed. See [ordered events, timings and limits](p0-02-mock.md). `python tools/check.py` passed. No downloads, model calls, charges or live data. No whole SRS clause verified, so the product matrix remains unchanged.

The real Pi run is blocked pending a pinned package and permitted model. Pi was absent on the checked PATH. P0-03 and later experiments were not run. Next confirm the Pi source, permitted model and download authority for the same synthetic test. Roll back by removing only the new experiment and evidence and reverting this task's tracking edits. Leave the owner's toolchain and unrelated work intact.

## 2026-12-17 — P0-02 Pi experiment approval

The owner approved the pinned Pi download and local test for R05-A.01–02, R05-B.01–02 and R31-A.01. Use Pi Agent Core and Pi AI 1.10.0 with their dependencies in an isolated experiment and the existing local Ollama 9B model only. Repeat the synthetic scoped read and cancellation checks. This supersedes the download hold for these packages only. No other models, real data, cloud accounts, commits or pushes are authorised by this decision.

## 2026-12-17 — P0-02 Pi evidence and Git review

On `master` at `1adbe45`, same scope plus R31-B.01. Added `experiments/p0-02/pi/`, its npm lockfile and [Pi evidence](p0-02-pi.md). Updated the version register, readiness note, ignored inventory and experimental build exclusions. The initial local Pi test succeeded. Added explicit worker permission checks, transcript limits and a pinned package check, then repeated twice including a clean offline install. Both final runs returned one fixture result, acknowledged cancellation and left no direct child or loaded model. The model tag and digest are recorded locally.

Checks included `npm ci --ignore-scripts`, `npm audit --package-lock-only`, `python experiments/p0-02/run.py`, `python experiments/p0-02/pi/test_gate.py -v`, the digest-selected Pi runner, `git diff --check` and `python tools/check.py`. The mock and seven offline gate cases passed. The advisory check reported zero known vulnerabilities and npm reported one deprecated transitive dependency. Reviewed tracked edits and untracked files including lockfile integrity, sensitive strings and exclusions. No staging, commit or push. No entire product clause was demonstrated. Matrix unchanged.

Rollback by removing only the isolated Pi directory including its local dependencies, Pi evidence and corresponding tracking and ignore edits. Leave the existing Ollama installation and model intact. P0-03 remains untested. Proposed next test on a disposable scoped fixture — allow one permitted read, then deny a foreign scope, a grant revoked before dispatch, an unregistered tool and a forbidden worker write. Require persistent denial records and byte-identical protected files. Obtain owner confirmation before implementing.

## 2026-12-17 — Provider choices and P0-03 approval

On `master` at `033edd7`, the owner identified ChatGPT Plus for architecture, complex engineering and debugging, GitHub Copilot for implementation, refactoring and alternative models, and the Codex application for use with Pi. Under R06-A.01, R06-A.04, R07-A.04 and R20-B.01 the owner approved registration and offline tests only. These preferences grant no routing, authentication, external data access, overage or account use. The previous local Ollama test remains local.

Under R05-B.02, R12-B.02, R17-B.01–02 and R21-B.01 the owner approved the offline P0-03 test. Allow one scoped synthetic read. Deny a foreign scope, a grant revoked before dispatch, an unregistered tool and a direct worker file write. Verify persistent records and unchanged protected files. No download or cloud account is required.

## 2026-12-17 — Offline subscription registration and P0-03 results

Same revision and scope as the preceding decision. Added `subscriptions.ts` and `check-subscriptions.ts` under `experiments/p0-02/pi/`, the Rust gateway, scripted TypeScript worker and Python runner under `experiments/p0-03/`, and the evidence linked above. Updated `tracking/phase-1-readiness.md`. Reused Pi 1.10.0 without changing the lockfile. No accounts, tokens, model calls or new installs were used.

Strict TypeScript checks and the permission-restricted Node catalog check passed. A network-enabled configuration was rejected. Two fresh runs of `python experiments/p0-03/run.py` each produced one scoped result and four denials with intact protected files. Duplicate, cancellation and unavailable storage checks passed. Reran `python experiments/p0-02/pi/test_gate.py -v` and `python experiments/p0-02/run.py` successfully. `python tools/check.py` and `git diff --check` passed. No full product clause was established. Matrix unchanged.

Disposable builds were removed. Rollback by removing only this task's new experiment files and evidence and reverting its tracking edits. P0-04 was not run. `Get-Command` found no PostgreSQL, Docker or Podman tools on the checked PATH. Standard Program Files paths lacked postgres.exe and vector.control. Confirm a disposable environment and acceptance checks for two scoped Galaxies, filtered vector retrieval, restart, duplicate delivery and clean reseeding before proceeding. No download authorised.

## 2026-12-17 — Tool versions and Pi development handoff

On `master` at `033edd7`, reviewed R05-A.01–02, R26-A.01–03 and R31-B.01 preparation. Added [pi-handoff.md](pi-handoff.md) and updated this log. Used version commands, `Get-Command`, `vswhere`, installed package and catalog metadata, and public release and registry queries. Python, npm and rustup have newer stable releases. The active SDK matches the newest 26100 tools. The unused msvcup registration matches WinGet. A follow-up upstream label check was blocked by automatic review quota.

The Pi SDKs are current. The separate CLI was not found. No software changed, no model or login was used, and the proposed CLI setup and P0-04 remain untested. No matrix change. `python tools/check.py`, `git diff --check`, local link checks, sample JSON parsing and PowerShell syntax checks passed. Next review the pending local checkpoint and seek permission before downloading the CLI or using a model for project review. Roll back only this entry, its status link and the new handoff file.

## 2026-12-17 - Stable tool versions and Pi CLI transition review

Scope: R05-A.01-02, R31-A.01 and R31-B.01; tool readiness only. Reviewed on `master` at `033edd7`, including the current P0-02/P0-03 evidence and recorded provider decision. No product decision, install, sign-in, model call, source-code change or matrix update.

Observed the recorded project tools at Rustup 1.29.3, Rust/Cargo 1.100.1, Visual Studio Build Tools 18.13.2, Windows SDK 10.0.26100.0, Node 26.15.0/npm 11.21.3, TypeScript 7.0.2, Pi Agent Core/Pi AI 1.10.0, Python 3.12.3, Git 2.56.1.windows.2 and Ollama 0.40.23. Compared against the official [Rust stable manifest](https://static.rust-lang.org/rustup/release-stable.toml), [Node release index](https://nodejs.org/dist/index.json), [npm registry](https://registry.npmjs.org/npm/latest), [TypeScript registry](https://registry.npmjs.org/typescript/latest), [Pi package registry](https://registry.npmjs.org/%40earendil-works%2Fpi-agent-core/latest), [Python downloads](https://www.python.org/downloads/), [Git for Windows releases](https://github.com/git-for-windows/git/releases/latest), [Visual Studio release notes](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-notes), [Windows SDK downloads](https://learn.microsoft.com/en-us/windows/apps/windows-sdk/downloads) and [Ollama releases](https://github.com/ollama/ollama/releases/latest).

Updates are available for Rustup (1.29.4), Node LTS (26.15.1), npm (12.2.3), Python (3.15.3; 3.12 maintenance branch 3.12.16) and Windows SDK (10.0.28000.3231). Installed Rust/Cargo 1.100.1, TypeScript 7.0.2, Pi libraries 1.10.0, Git 2.56.1.windows.2, Ollama 0.40.23 and Build Tools 18.13.2 match the latest stable versions checked. The exact MSVC toolset servicing level was not independently compared. No updates were applied. These version checks do not replace dependency-security or compatibility reviews.

The project has Pi Agent Core and Pi AI libraries, not the Pi coding CLI. The official `@earendil-works/pi-coding-agent` 1.10.0 package is available and its Node requirement is met, so a separate CLI pilot is technically possible. The current PowerShell process does not resolve Node, npm, TypeScript or Rust from `PATH`; absolute-path checks succeeded, and Node/npm/TypeScript commands succeeded when Node was added to the process-only `PATH`. The persisted user `PATH` contains the Node and Cargo locations, so restart VS Code/terminals and recheck command resolution before relying on them.

The existing Pi subscription catalog is offline metadata only. Earlier approval covered registration and offline checks, not installing the coding CLI, account sign-in, cloud model calls or routing repository data to a provider. The Pi CLI has file and shell tools, so an authorised pilot should use a separate worktree and synthetic task, review its diff, and keep extensions/MCP/provider routing off unless specifically granted. The next recorded product step is still to resolve a disposable PostgreSQL/pgvector environment and P0-04 criteria; changing the coding assistant does not clear that prerequisite.

No P0 test was rerun for this advisory review. After this documentation update, run `python tools/check.py` and `git diff --check`. Rollback is removal of this entry only. Next safe step: owner confirms whether to install the pinned Pi coding CLI, and separately names the permitted provider/model and data scope for a pilot. Keep the existing P0-04 environment question open.

## 2026-12-17 — Pi CLI and local Ollama profile

On `master` at `033edd7`, the owner reported installing the CLI and requested verification and local Ollama configuration. R05-A.01, R26-A.01 and R31-B.01 preparation only. This supersedes the earlier missing CLI status. No cloud sign-in, external routing or product changes authorised.

`npm.cmd prefix -g`, package metadata and `pi.cmd --version` confirmed the global MIT-licensed CLI 1.10.0. The installed dist/bundle/cli.js SHA-256 was `e79626f2dd6f94aa45d30f3fa63cd84319a6eefcd150b353cfaf274366926774`. This is a local observation without a project lockfile or independent integrity review. Ollama's loopback /api/tags digest matched the private inventory and /v1/models listed the same tag. A default-profile help probe hit a sandbox lock error. Created fresh models.json and settings.json under %LOCALAPPDATA%\Aarvak-Pi\agent and updated the [launch guide](pi-handoff.md). Offline `--list-models ollama` and RPC `get_state` confirmed default selection at 127.0.0.1:11434/v1 with 32768 configured context tokens. Read tool only by default. No inference or project prompt tested. `ollama ps` showed no loaded models. No matrix change.

Rollback by omitting the agent directory flag and retaining the original profile. Remove the new profile only after checking for subsequent data. Next try a synthetic chat before granting repository review. P0-04 remains pending.

## 2026-12-18 — Developer profile check

On `master` at `033edd7` for R06-A.01 and R26-A.01, the owner confirmed local chat works and reported adding three subscription routes. With `PI_OFFLINE=1`, `pi.cmd --agent-dir <profile> auth check --provider <id> --no-refresh` returned ready for openai, openai-codex and github-copilot in the standard Pi profile, and not_ready for all three in the dedicated AARVAK profile. The latter defaults to Ollama and the read tool. This describes local CLI status only. The product catalog remains inactive. No live provider requests, permission changes or matrix updates.

Only this log changed for this check. Remove this entry to roll back. Keep profiles separate pending a routing decision. Next review the pending Git changes, preserve them in a local checkpoint and use the local Pi handoff to propose P0-04. Downloads and cloud use remain on hold.

## 2026-12-18 — Local model in the default Pi picker

R06-A.01 and R26-A.01, master at `033edd7`. The owner reported Ollama missing from the default picker. Confirmed the default profile lacked models.json and the local /v1/models endpoint listed the configured model. Copied only the verified Ollama models.json into the default Pi agent directory with overwrite disabled. The dedicated profile remains separate. Offline `pi.cmd --list-models` returned 62 entries including one Ollama model and all three subscription providers. The OpenAI startup default was unchanged. No inference, account changes or matrix updates. Next reopen /model and search for ollama before sending local prompts. To roll back, remove only the new Ollama entry from the default profile and this log entry. Preserve subsequent edits.

## 2026-12-18 — Switch to Pi for P0-04 planning

R05-A.01, R05-B.02 and R26-A.01–03 preparation on master at `033edd7`. Owner confirmed picker refresh. Updated this log and pi-handoff.md. Passed `python experiments/p0-02/run.py`, `python experiments/p0-02/pi/test_gate.py -v`, `python experiments/p0-03/run.py`, the restricted Node check-subscriptions.ts command, `python tools/check.py` and `git diff --check`. No live test or matrix change. Pending work includes untracked code and evidence. Review and checkpoint before branching. Confirm the P0-04 plan and download authority before implementation. Roll back only this entry, the summary change and the resume section.
