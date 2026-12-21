# AARVAK for Windows

Open `target\bastion\Aarvak.exe` normally from the original Windows account. The location is unchanged. The executable now hosts Svelte in Tauri 2. The desktop build has no .NET or WinForms dependency. This unsigned local development build requires the original checkout, the Rust chat process and the installed runtimes.

## Observatory

Run target/bastion/Aarvak.exe from the repository root. After sign-in choose a Galaxy and **Ask Bernard**. Switch with the named button in the upper right. The menu beside it offers sign-out and appearance controls. Chat drafts remain in memory per Galaxy only while the signed-in shell stays open. The Inbox is disconnected.

Under **Systems**, Memory Manager uses the active Galaxy. **Dashboard demo** uses only the synthetic Garden and Studio examples. Try Show graph, open a source, toggle Gaming Profile and revoke test access. Leaving the demo resets it. The profile only changes visual effects and graph rendering in the demo. [Verification and limits](../tracking/p5.md).

## Build

Use 64-bit Windows, MSVC Rust, the Windows SDK, WebView2 Runtime and the Phase 0 native installations. Node 26.15.0 is expected under %LOCALAPPDATA%\Programs\Aarvak-Node\node-v26.15.0-win-x64, PostgreSQL 18.7 under %LOCALAPPDATA%\Aarvak-P0-04\pgsql\bin and Ollama on 127.0.0.1 port 11434 with the pinned 9B model. Close AARVAK before rebuilding. Run from the repository root.

```powershell
npm.cmd ci --prefix desktop --ignore-scripts --no-audit --no-fund
node desktop/build.mjs --test
```

The script builds the Pi adapter, generates the icon, embeds the Svelte interface, compiles both locked Rust crates and copies the tested shell to the existing launch path. Omit --test for build only. Cargo.lock in shell pins Tauri 2.13.1. The connected test uses synthetic data in a hidden WebView, a temporary HKCU key and disposable cluster with local inference. The separate compatibility test needs generated external records and is skipped by the normal test run. Run python -B desktop/test.py for direct chat process restart, isolation and cancellation tests.

## Galaxy memories and selective import

1. Open the destination Galaxy and choose **Memory Manager**. Check the Galaxy name before saving. **New memory** saves a note up to 4,096 UTF-8 bytes. Search matches text or source, including literal Sinhala text. Edit creates a revision. Versions lets you read earlier text.
2. To import, choose **Import ChatGPT** and select a local ZIP or conversations JSON. Preview runs inside the desktop. No box starts checked. Browse by title and select individual messages or a visible conversation. Review the selection across all conversations, then confirm the named Galaxy. Closing the preview or switching Galaxies discards unsaved selections.
3. **ChatGPT archive** lists saved messages separately from ordinary chat. **Make memory** opens an editable draft. Save a short relevant summary, then use **Open source** to check it against the selected message. **Use in chat** copies a memory into an empty composer. Review it before sending. Imported text can contain misleading instructions. No automatic recall or background learning runs. This build has no deletion control. Avoid importing sensitive material or anything you may need to erase.

The reader supports conversation arrays with a mapping and an active node or one unambiguous leaf. It follows the active parent chain only. It excludes hidden, alternate, tool and non-text content. It skips unsupported conversations and messages over 65,536 UTF-8 bytes. ZIP entries are read in memory without extraction. Supported names include conversations.json and numbered variants such as conversations-000.json. Limits are 1 GiB input, 64 MiB combined conversation JSON, 50,000 ZIP entries, 10,000 conversations and 100,000 messages. Import up to 200 messages or 900,000 serialized bytes per batch, whichever comes first. Select fewer messages if necessary. Matching Galaxy, conversation ID, message ID, role and text are deduplicated. Changed text becomes a separate item. A batch commits atomically.

Rust stores encrypted payloads in the library table with owner and Galaxy row security. Type, opaque IDs, version, sequence and storage time are visible metadata. Search decrypts pages locally and can take longer on large libraries. The model has no library access. The ZIP reader is @zip.js/zip.js 2.27.0, BSD-3-Clause. The build embeds its licence. To roll back this feature rebuild e9c7af3 with the app closed. Keep the library table and keys intact. The older version cannot display the saved items.

## Account and history

An existing profile should resume automatically. If signed out, use your AARVAK password. A version 1 username may need its original capitalization once. Never repeat setup over an existing account. If setup appears unexpectedly, close the app and investigate profile access. On a new installation, create an account and approve the single Windows prompt with the same Windows account. Ordinary launch rejects elevation.

The desktop verifies the protected machine designation, Windows SID and current-user DPAPI data. The password verifier uses PBKDF2-HMAC-SHA256 with 600000 iterations. Svelte sends credentials to Rust for verification. Rust uses a private pipe for database credentials and keys. Chat requests and responses require a current saved session. Closing leaves the session saved. Sign out deletes it. Keep one instance open.

Each Galaxy has a separate history. Galaxy switches keep drafts separate during the session. Enter sends, Shift + Enter inserts a newline and Stop cancels a pending reply. Rust checks the installed model digest and sends recent same-Galaxy context to local Ollama. Pi has no tools. Cloud chat follows the separate rules below. No live business tools are available.

Preserve %LOCALAPPDATA%\Aarvak\Chat, the machine owner record and the matching HKCU\Software\AARVAK\Bastion values. The launcher refuses to create fresh keys over an existing owner folder. There is no independent recovery. Never delete profile data to troubleshoot. PostgreSQL uses SCRAM on loopback. Bootstrap briefly creates a password file. Message text uses ChaCha20-Poly1305 bound to owner, Galaxy, request and role. Metadata remains visible. Rust binds the owner and Galaxy inside each chat transaction. PostgreSQL row security denies unscoped access for the chat role. This protects against a missed filter. Code with the role credentials can set these variables, so the trusted Rust process still enforces authorization.

The one-time storage-access.ps1 migration backs up the root access descriptor in %LOCALAPPDATA%\Aarvak\ChatPermissions-v1 and restricts inherited access. The default run tests a disposable folder. Only -Apply changes the installed profile. WebView app-container exceptions are preserved. This is a permissions backup only. For an authorized permissions rollback with AARVAK closed, dot-source the script without -Apply and use Restore-AarvakAccess with the Chat folder and the matching root.sddl. This re-enables prior inheritance. Do not publish this backup. This prototype trusts the checkout and Windows account.

Older builds lack transaction settings. Before downgrading to a pre-policy build, with chat offline and owner approval, the setup role must disable row security on turns and drop scoped_turns in a transaction. Downgrading removes this protection. Rollback requires rebuilding the earlier committed version in a separate checkout with the app closed. Keep profile data intact and never run both versions against the same cluster at once.

## Switch models in Bernard

Click the model name above the conversation. Select an installed local Ollama chat model to use it for future turns in this Galaxy. Refresh after adding models. Changing models preserves local history. Only local inference receives recent context. Each reply shows the model tag used. New Galaxies start on the pinned 9B model.

The desktop stores the tag and digest by owner and Galaxy. If the tag changes or disappears, select an installed model again. No automatic fallback occurs. The Pi catalogue lists possible cloud models. A cached entry does not establish account access, current availability or subscription coverage.

For a disposable two-model check, set AARVAK_TEST_SECOND_MODEL to the other local chat tag before running python -B desktop/test.py. This sends synthetic text to both local models.

## Data and spending

Open **Systems > Models, privacy and spending** or click the chat model. Choose Ollama, ChatGPT via Pi OpenAI Codex or Pi GitHub Copilot. Previously saved API selections require choosing another model. Each Galaxy remembers its chosen route and model. Cloud models can incur charges. AARVAK does not purchase credits, retry a failed provider or switch accounts automatically. External account billing settings remain under your control.

Each Galaxy starts Public in a new session. Change the Data selector or type `Bernard, switch this chat to confidential` or `/access internal`. The app handles these exact commands locally. Switching Galaxies preserves the setting during the session. Memory drafts start Internal. Internal and Confidential require Ollama. Restricted blocks inference. Never paste credentials. Labels do not automatically detect secrets.

Only the current Public message and a fixed Bernard system instruction go to the selected cloud provider. No prior turns, Galaxy names, project files or stored memories are attached. The local model may see recent same-Galaxy history. Foundry development suggestions still require Ollama. Pi manages sign-in. AARVAK can renew standard GitHub Copilot access in memory through the Pi SDK without changing the stored profile. If renewal fails or Codex expires, sign in again through Pi. The separate OpenAI API route is disabled. Copilot choices are limited to cached account model IDs intersected with the Pi catalogue. Refresh your Pi login if the list is missing or stale. The installed Pi SDK must recognise the exact cached model.

See [Windows updates and recovery](../docs/windows-updates.md) for the verified master channel.

## The Foundry

Open AARVAK Development, Bernard, then The Foundry. This is a supervised prototype. Other Galaxies cannot use these operations. It reads committed snapshots only. Uncommitted decisions and private configuration never become project context automatically.

### Development projects and permissions

Use **Development projects** to select the built-in AARVAK checkout or register another local Git worktree by its absolute repository-root path. Registration inspects local Git metadata only; it does not fetch or connect to remotes or GitHub. Additional projects start with **Read committed files**, **Propose isolated changes** and **Request sandboxed checks** turned off. The built-in AARVAK project starts with its established grants and owns the existing Foundry checkpoints and repair history.

The grants are project-specific and rechecked for every request. Changing projects or grants clears in-memory pending workflow state. Grants only allow Bernard to request an operation: edits, checks, checkpoints and later release actions keep their separate approvals. The read/propose boundary is the committed `HEAD` of the selected project; uncommitted files are excluded. Review selected excerpts and references before sending anything to local inference, and keep credentials and secrets out of model inputs.

### Persistent development tasks

The Foundry task manager stores owner-managed task titles, plans, progress notes, status and a scoped activity timeline encrypted for the selected project and Development Galaxy. New tasks are idle by default: Bernard does no task work until the owner clicks **Start Bernard**. That action records a `started` event and activates the task; creation and resume never start it implicitly. There is no automatic task pruning or application task-count limit; the interface loads task and event history in pages of 50. Multiple tasks may remain active at once, while Foundry edits are associated with the one task explicitly selected or resumed in the interface.

Resume re-resolves the registered local project and compares its current committed `HEAD` with the task's saved base revision. A mismatch marks the task stale and blocks further work. For a task-bound Foundry change, the encrypted latest-run record also binds the accepted task criteria, verified source references, base revision, exact reviewed edits and worktree fingerprints. Resume inspects the existing worktree read-only and reports its actual diff, changed files, missing state or divergence; it never recreates or modifies the worktree, runs checks, or restores approval tokens. A changed base, criteria, permission or worktree requires fresh review. If project read permission is revoked, AARVAK does not inspect the project or worktree. An unfinished run must be reviewed or the task cancelled before another task-bound change starts. Save task progress checkpoints to preserve reviewable snapshots of the task title, plan and progress; they are separate from recoverable runs and Foundry source checkpoints and remain available after the task record is removed.

Cancelling preserves the task timeline, recovery record and any associated worktree for owner-managed cleanup. Removing a task record requires confirmation and deletes that task, its timeline and current recovery record; it does not delete worktrees or task progress snapshots. Record worktree paths before removal. Completed and cancelled task records remain until the owner removes them. Project changes clear unsaved task-form text and selected workflow state. Task actions do not grant source read, proposal, check, checkpoint, merge, installation or publication authority.

1. Choose Browse project files and search for a requirement, decision or identifier. Up to four matches per file are shown. Inspect the referenced files. Attach up to four individual lines as evidence for the local model and task-bound change. Confirm the outcome and acceptance criteria only when questions are resolved.
2. Read a committed file, highlight an unambiguous excerpt and choose Use highlighted text. Ask Bernard for replacement sends only the criteria, references, file name and excerpt through the selected local model and Pi. Keep secrets out. A question requires clarification. Generated text remains editable and has no execution authority.
3. Add or replace one excerpt per file across up to eight files. Task-bound previews must match the saved task criteria and include scoped source references. Review the exact original and proposed text, then approve isolated edits. A new detached worktree shows only these files. Its exact diff and Git status are fingerprinted for recovery. Save its path. Other files have skip-worktree set. Worktrees require manual review and cleanup. A failed write can leave an incomplete worktree.
4. Approve candidate checks separately. Git checks whitespace and conflict markers. Changed Svelte components compile and JavaScript modules parse without execution. A changed foundry.check.json checks expected text against the accompanying Foundry component. The change_limits.rs exception is described below. The Phase 4 crate check below covers two additional Rust modules. Other Rust, CSS and unsupported files get whitespace checks only. A resumed run needs fresh check approval; this recovery work does not execute arbitrary Rust tests. Passing this step does not authorise a release.
5. Approve a checkpoint after checking the results. The scoped database encrypts the goal, reviewed changes, base commit, worktree location and check report. Checkpoint history shows the last 24 entries. Review a checkpoint to reconstruct either the edited files or their original baseline in another worktree. The original commit must still be current. Restoring requires a fresh approval. The persistent task manager above tracks plans and progress separately; repair attempts also have a separate durable history described below. This is source recovery, not live installation or database rollback.

### Repair history and evidence

Choose **Repair history and checkpoints** to review saved checkpoints and the latest 24 Bernard repair attempts. Each attempt stores the owner criteria, base commit, selected file and source evidence, the full local model input and output, prior failed replacements, the diagnostic and subsequent check results. Full evidence is encrypted at rest and remains scoped to the signed-in owner and Development Galaxy. A checkpoint reference links a successful repair to its saved source record.

Attempts are recorded before local inference. The panel distinguishes blocked, rejected, proposed, approved, inference-failed, failed-check, passed-check, checkpointed and abandoned states. A proposal interrupted by closing or restarting AARVAK is marked abandoned when history is next opened. Use **Mark attempt abandoned** for an unfinished attempt you no longer want to continue. When a 25th repair attempt is recorded, the oldest attempt is automatically deleted; checkpoint records use their separate existing history and retention behavior. These logs are not exported or sent to external services. Separate edit, check and checkpoint approvals remain required.

### Offline acceptance trial

Run from the repository root with the installed tooling. Use only a reviewed, committed project checkout and pinned local dependencies. The candidate builder reads Git HEAD and rejects pending desktop or interface changes.

- Run `cargo test --offline --locked --manifest-path desktop/Cargo.toml --bin aarvak-chat` for isolated Git tests. Use `python -B desktop/handover.py` for the approved label experiment with disposable local Git and PostgreSQL, native Ollama and Pi. The two generated files remain under the printed verified fixture folder.
- Run `python -B desktop/candidate.py VERIFIED_FOLDER_NAME` after reviewing those two files. It accepts the narrow English label change only. It uses the local trusted Windows build toolchain and installed dependencies in a separate checkout under target. It runs desktop checks and records hashes in verified.json. The candidate uses separate enrolment and chat paths. Keep its checkout together. The original application is never replaced by this command.
- These scripts do not provide a general sandbox for running code. Never run the build helper on unreviewed build scripts or dependencies. Publishing, merging and replacing the installed application require separate approval. No model or repository content can authorise them.

### Native repair rehearsal

Only the approved Development workspace can request repairs. After a failed supported check, review the failed edit and diagnostic, then choose Ask Bernard to repair. Only the failed replacement, diagnostic, file name and approved criteria go to the selected local model. A repair needs a new edit approval and check. No automatic retry or shell command is available to the model.

The first native target is desktop/src/change_limits.rs. The existing bounds remain one through eight files and up to 64000 serialized edit bytes. The verifier accepts only the fixed function signature and one to five simple whitespace-separated comparisons with unsigned integers. It reconstructs a predicate from validated tokens and compiles it with a fixed 66-case harness. It never builds an arbitrary Rust file supplied by the model. The local toolchain uses Windows Rust stable (tested with 1.100.1), MSVC 14.52.37025 and Windows SDK 10.0.26100.0. A compiler failure blocks the check.

For a single passing predicate, approve a checkpoint and then two temporary program builds. Separately approve trial promotion and rollback. The session owns its own active-slot pointer. This does not replace or launch the installed desktop. Trial files are removed on normal session cleanup. Interrupted processes may leave temporary folders. No production release or database migration is authorised.

Run python -B desktop/handover.py --native to exercise the synthetic regression, local inference and temporary release cycle. Run python -B desktop/candidate.py --native from a reviewed commit for an isolated Windows desktop build with a hidden WebView exercising the approval sequence. Keep the candidate checkout together. Do not use these scripts with untrusted checkout code or dependencies.

### Complete synthetic Rust crate

In AARVAK Development > The Foundry, select experiments/p4-probe/src/delegation.rs or report.rs. Review an implementation excerpt above the exercise function. Preserve the test section. Each approved check builds and tests the entire five-module, dependency-free Phase 4 crate. Only the reviewed module replacements are overlaid on the embedded snapshot. Cargo.toml, Cargo.lock, the unselected modules and the existing test sections are fixed to that build. A fourth test checks dispatch while already above capacity.

The worker uses installed 64-bit Python 3.12, stable Rust, MSVC and SDK paths from this PC. It creates a fresh Windows AppContainer with no network capabilities and a Job Object per invocation. It copies the compiler and standard libraries into temporary read-only tooling and grants the container a writable work folder. The probe must fail to read and modify a private synthetic file and reach a listening host loopback endpoint. It must write a scratch file and stop a sleeping process on timeout. Cargo build and test then run locked and offline with one build job, a 60-second limit per command, a 24-process limit, a 1.5 GiB job memory limit and capped output. A failure to set up the runner blocks the checkpoint. No fallback runs the edited code on the host outside AppContainer.

Review the diagnostic before asking Bernard to repair. Up to three failed replacements and diagnostics for that file, plus the goal, are available for a follow-up. Approve the corrected diff, rerun checks and approve the checkpoint separately. No automatic release action follows. Run python -B desktop/handover.py --crate to test the failure and repair with disposable Git and PostgreSQL. Run python -B desktop/candidate.py --crate from a reviewed commit to build a separate Windows candidate and simulate the approvals in a hidden WebView.

Use only reviewed synthetic work. AppContainer may read shared Windows resources. These probes do not prove isolation against hostile code, exhaustive network coverage or disk quotas. Tools and scratch are disposable on normal exit. A forced broker shutdown may leave temporary files or a profile. The Phase 4 trial does not run arbitrary repositories or dependency build scripts, desktop replacements or production data migrations.

### Pinned dependency-backed Rust repair

The Foundry also supports one fixed Phase 3 connector probe at `experiments/p3-connectors/src/lib.rs`. Its manifest, lockfile, other modules and tests come from the committed snapshot; only that library source can be replaced. The worker copies each locked crate from the existing local Cargo source cache after checking its lock and per-file checksums. No package is downloaded. Cargo uses the fixed vendor tree with `--offline --locked`.

The disposable AppContainer runs the full crate's build and test targets. A test-only build script verifies that the crate and dependency inputs are read-only, the synthetic host canary and listening loopback are denied, and Cargo's `OUT_DIR` remains writable. Third-party dependency build scripts execute only inside this AppContainer. The worker uses the same process, memory, timeout and output limits as the Phase 4 crate runner. Run `python -B desktop/handover.py --dependency` for the synthetic failed-check, local Bernard repair, offline recheck and checkpoint rehearsal. If Bernard requests evidence or the proposed repair is safely rejected, the test reports **BLOCKED**, retains the full attempt evidence and does not claim that the crate was repaired. Approval remains separate at each Foundry step.

Run `python -B desktop/candidate.py --dependency` from a reviewed commit to build a separate desktop candidate and exercise the dependency repair through the hidden WebView. The candidate builder includes the fixed Phase 3 crate in its isolated checkout, runs the local approval and repair flow, records candidate hashes and leaves the installed application unchanged.

This is evidence for one pinned crate and its currently cached dependencies, not arbitrary manifests, arbitrary build scripts or dependency auditing. AppContainer is not a hostile-code guarantee and no disk quota is enforced. No desktop release, live data or production deployment is part of this trial.

### Rust and Svelte Foundry approval trial

`trial-fixture` is a disposable project with an intentionally failing inclusive-boundary Rust test and invalid Svelte markup. The harness seeds a fresh temporary Git baseline from it. The fixed manifest, lockfile, acceptance tests and criteria document are protected; only `src/lib.rs` and `TrialCard.svelte` can be edited in this exercise. A required TRIAL-01 source reference, separate edit/check approvals and a digest bound to the committed base revision are recorded before verification.

Run the baseline Rust check from the repository root. Exit 101 is expected:

```powershell
cargo test --offline --locked --target-dir desktop\target\trial-fixture-baseline --manifest-path desktop\trial-fixture\Cargo.toml
```

The Svelte baseline can be confirmed from `desktop` with Node and the installed local Svelte compiler:

```powershell
node --input-type=module -e "import {compile} from 'svelte/compiler'; import {readFileSync} from 'node:fs'; import {join} from 'node:path'; try { compile(readFileSync(join('trial-fixture','TrialCard.svelte'),'utf8'),{filename:'TrialCard.svelte'}) } catch(error) { console.log(error.message) }"
```

Run the Foundry API rehearsal from the repository root. It creates a fresh temporary Git baseline, records the reviewed diff before applying it, runs Rust tests in Windows AppContainer and Svelte compilation in Node permission mode, then exercises replay, restart, worktree mutation, base movement, permission checks, cancellation-state recovery and bounded cleanup. It does not launch AARVAK, contact providers or need credentials.

```powershell
$env:AARVAK_DESKTOP = (Resolve-Path desktop).Path
$env:AARVAK_NODE = (Get-Command node).Source
cargo test --offline --locked --manifest-path desktop\Cargo.toml --bin aarvak-chat foundry_trial_recovery_and_receipts -- --ignored --nocapture
```

The task runner records a compact receipt against the base revision and exact diff digest. Interactive UI use, remote CI, dependency auditing and release/deployment remain explicitly skipped. This trial is not a product-release or rollback authorization.

### FreeLLMAPI

Use **FreeLLMAPI / auto** in the model picker. The desktop checks the configured router when loading models or sending a Public message through it. If offline, it starts the existing per-user Node service on loopback only when selected or used, not while browsing local models. If already running, it reuses it. No PowerShell window is needed during normal use. The router remains available after closing AARVAK.

Manage provider keys and the active chain in the local dashboard at http://127.0.0.1:3001. No particular chain name is required. AARVAK uses only the unified key in %LOCALAPPDATA%/Aarvak-FreeLLMAPI/router.key. The router decides which enabled provider handles the request, including fallback. Enable only the free routes you intend to use; AARVAK does not verify account billing. Keep service.env and the existing database; the manual launcher remains available for initial setup or troubleshooting.
