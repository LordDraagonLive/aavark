# Moving development to Pi on Windows

Reviewed 2026-12-17 on `master` at `033edd7` with pending changes. The owner installed Pi CLI 1.10.0 globally. The separate [AARVAK adapter](p0-02-pi.md) stays pinned and the [subscription catalog](pi-subscriptions.md) stays inactive.

## Resume on this PC · 2026-12-18

Pi now lists Ollama alongside OpenAI, OpenAI Codex and GitHub Copilot in the standard profile. Plain `pi.cmd` defaults to OpenAI. For a local review select Ollama before submitting project context. The dedicated command below starts a fresh local review with only the read tool. Go directly to [First prompt](#first-prompt). Review pending changes in the current checkout before creating a worktree. No further installation is needed for this review.

## Launch the configured profile

In a fresh PowerShell terminal from the intended checkout, run this command. The separate profile selects the local Ollama model and enables only the built-in read tool. Plain `pi.cmd` uses the normal profile. The command below disables session persistence and automatic network activity. It does not sandbox filesystem access.

```powershell
pi.cmd --agent-dir "$env:LOCALAPPDATA\Aarvak-Pi\agent" --offline --no-approve --no-extensions --no-mcp --no-skills --no-session
```

Use `/model` to inspect the selection. Local model discovery and startup selection passed without inference. The configuration steps below are for rebuilding a profile on another machine. Skip steps 3–5 on this installation.

## Before switching

1. Review `git status --short --untracked-files=all` and `git diff`. Include the untracked subscription checks, P0-03 code and evidence, and this handoff in a reviewed local checkpoint. A new worktree from the current HEAD alone would lose that context. Keep ignored inventory, credentials and dependencies out of Git. Run `python tools/check.py`.
2. After the local checkpoint, create an isolated development branch and worktree, for example `git worktree add -b dev/pi-p0-04 ..\Aarvak-pi HEAD`. Use one editor at a time. Keep the original checkout intact. A worktree separates changes but shares Git metadata and does not restrict host access.
3. Wait for owner permission to download the [Pi coding CLI](https://github.com/earendil-works/pi/blob/v1.10.0/packages/coding-agent/README.md). In a new, empty, user-owned tools directory outside both checkouts, run the following only after approval. Retain the separate lockfile, review its integrity and licences, and record the results before use.

```powershell
npm.cmd init -y
npm.cmd install --save-exact --ignore-scripts --no-fund --no-audit @earendil-works/pi-coding-agent@1.10.0
$pi = (Resolve-Path .\node_modules\.bin\pi.cmd).Path
& $pi --version
```

4. For a first local review, confirm permission to use the selected local model on project documents. Use a fresh private agent directory outside Git. Create its [models.json](https://github.com/earendil-works/pi/blob/v1.10.0/packages/coding-agent/docs/models.md) with the approved local tag substituted in both places below. Verify the tag and digest against the private inventory first. The literal key is a dummy value for local Ollama.

```json
{
  "providers": {
    "ollama": {
      "baseUrl": "http://127.0.0.1:11434/v1",
      "api": "openai-completions",
      "apiKey": "ollama",
      "models": [{ "id": "APPROVED_LOCAL_TAG" }]
    }
  }
}
```

5. From the new worktree in the same PowerShell session, use the directory containing that file. Run with no inherited provider secrets and access restricted to approved files and the local model endpoint. Pi's [CLI flags](https://github.com/earendil-works/pi/blob/v1.10.0/packages/coding-agent/docs/cli.md) limit automatic networking and available tools. They provide [no OS sandbox](https://github.com/earendil-works/pi/blob/v1.10.0/packages/coding-agent/docs/security.md). Confirm the active provider and model before prompting.

```powershell
$agent = Join-Path $env:LOCALAPPDATA 'Aarvak-Pi\agent'
& $pi --agent-dir $agent --offline --no-approve --no-session --no-extensions --no-mcp --no-skills --no-prompt-templates --no-themes --tools read --provider ollama --model 'APPROVED_LOCAL_TAG'
```

## First prompt

> Address me as Massa. Read AGENTS.md, README.md, the current state and latest entries of tracking/progress.md, tracking/questions.md, backlog/phase-0.md and the relevant entries in docs/SRS.md, docs/scope.md and docs/data.md. START.md is the original P0-01 bootstrap. Summarise the evidence for P0-01 through P0-03 and the remaining limits. Propose a disposable Windows PostgreSQL and pgvector test for P0-04 with two Galaxies sharing labels, scoped joins and vector filters, zero foreign IDs, restart, duplicate replay and clean reseeding. Include counts, plans, prerequisites and cleanup. Stop for review. No downloads, edits, shell, accounts, external routing or implementation.

Check the response against the [backlog](../backlog/phase-0.md) and [P0-03 evidence](p0-03.md). Resolve missing context before enabling edits. After approval, allow scoped edits in a restricted workspace and run reviewed tests separately. Record outcomes in progress.md. Keep Phase 1 pending P0-10. To switch back, exit Pi and reopen the same worktree with its diff and progress log. No chat export or credential migration is needed.

## Stable release audit

The active Windows tools were compared with public release metadata on the review date. This is a snapshot, separate from [tested pins](versions.tsv). No upgrade or full dependency advisory review was performed.

| Tool | Observed | Upstream comparison |
|---|---|---|
| [Python](https://www.python.org/downloads/windows/) | 3.12.3 | 3.15.3 stable. Prioritise a side-by-side test. The [3.12 series](https://www.python.org/downloads/release/python-31216/) now gets source-only security releases. |
| [npm](https://registry.npmjs.org/npm/latest) | 11.21.3 | 12.2.3 stable. Keep the bundled version for reproducibility until a separate upgrade test. |
| [rustup](https://static.rust-lang.org/rustup/release-stable.toml) | 1.29.3 | 1.29.4 stable |
| [Rust and Cargo](https://static.rust-lang.org/dist/channel-rust-stable.toml) | 1.100.1 | Stable compiler and Cargo commits match |
| [Build Tools 2026](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-history) | 18.13.2 | Latest stable. MSVC 14.52, compiler 19.52.37032 and linker 14.52.37032 match the installed x64 catalog. |
| [Windows SDK](https://learn.microsoft.com/en-us/windows/apps/windows-sdk/downloads) | 10.0.26100.0 directory, rc 10.0.26100.9457 | Latest tools on the [supported](https://learn.microsoft.com/en-us/windows/apps/windows-sdk/) 26100 line. Newest SDK overall is 10.0.28000.3231. |
| [Node.js](https://nodejs.org/en/download/current) and [TypeScript](https://github.com/microsoft/TypeScript/releases/tag/v7.0.2) | 26.15.0 LTS and 7.0.2 | Both current. Pi requires Node 22.19 or newer. |
| [Pi](https://github.com/earendil-works/pi/releases/tag/v1.10.0) Agent Core, AI and coding CLI | 1.10.0 | Libraries pinned in the experiment. Owner-installed CLI verified separately. |
| [Git for Windows](https://git-scm.com/install/windows) and [WinGet](https://github.com/microsoft/winget-cli/releases/tag/v1.30.320) | 2.56.1.windows.2 and 1.30.320 | Both current. Git Bash present. |
| [Ollama](https://github.com/ollama/ollama/releases/tag/v0.40.23) | 0.40.23 | Current |
| Unused [msvcup](https://github.com/microsoft/winget-pkgs/tree/master/manifests/j/JonathanMarler/msvcup) | 2026_11_19 | Matches newest WinGet manifest seen. Upstream stable label inconclusive. Leave the stopped portable setup unused. |
