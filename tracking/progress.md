# Session handoff

Current state — P0-01 complete. The [P0-02 offline mock](p0-02-mock.md) and [local Pi test](p0-02-pi.md) passed. Review P0-03 containment criteria next. No production capability is enabled.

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
