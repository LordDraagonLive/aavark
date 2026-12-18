# AARVAK for Windows

Open `target\bastion\Aarvak.exe` normally from the original Windows account. The location is unchanged. The executable now hosts Svelte in Tauri 2. The desktop build has no .NET or WinForms dependency. This unsigned local development build requires the original checkout, the Rust chat process and the installed runtimes.

## Build

Use 64-bit Windows, MSVC Rust, the Windows SDK, WebView2 Runtime and the Phase 0 native installations. Node 26.15.0 is expected under %LOCALAPPDATA%\Programs\Aarvak-Node\node-v26.15.0-win-x64, PostgreSQL 18.7 under %LOCALAPPDATA%\Aarvak-P0-04\pgsql\bin and Ollama on 127.0.0.1 port 11434 with the pinned 9B model. Close AARVAK before rebuilding. Run from the repository root.

```powershell
npm.cmd ci --prefix desktop --ignore-scripts --no-audit --no-fund
node desktop/build.mjs --test
```

The script builds the Pi adapter, generates the icon, embeds the Svelte interface, compiles both locked Rust crates and copies the tested shell to the existing launch path. Omit --test for build only. Cargo.lock in shell pins Tauri 2.13.1. The connected test uses synthetic data in a hidden WebView, a temporary HKCU key and disposable cluster with local inference. The separate compatibility test needs generated external records and is skipped by the normal test run. Run python -B desktop/test.py for direct chat process restart, isolation and cancellation tests.

## Account and history

An existing profile should resume automatically. If signed out, use your AARVAK password. A version 1 username may need its original capitalization once. Never repeat setup over an existing account. If setup appears unexpectedly, close the app and investigate profile access. On a new installation, create an account and approve the single Windows prompt with the same Windows account. Ordinary launch rejects elevation.

The desktop verifies the protected machine designation, Windows SID and current-user DPAPI data. The password verifier uses PBKDF2-HMAC-SHA256 with 600000 iterations. Svelte sends credentials to Rust for verification. Rust uses a private pipe for database credentials and keys. Chat requests and responses require a current saved session. Closing leaves the session saved. Sign out deletes it. Keep one instance open.

Each Galaxy has a separate history. Switching discards an unsent draft. Enter sends, Shift + Enter inserts a newline and Stop cancels a pending reply. Rust checks the installed model digest and sends recent same-Galaxy context to local Ollama. Pi has no tools. There are no external providers or live business actions.

Preserve %LOCALAPPDATA%\Aarvak\Chat, the machine owner record and the matching HKCU\Software\AARVAK\Bastion values. The launcher refuses to create fresh keys over an existing owner folder. There is no independent recovery. Never delete profile data to troubleshoot. PostgreSQL uses SCRAM on loopback. Bootstrap briefly creates a password file. Message text uses ChaCha20-Poly1305 bound to owner, Galaxy, request and role. Metadata remains visible. Rust binds the owner and Galaxy inside each chat transaction. PostgreSQL row security denies unscoped access for the chat role. This protects against a missed filter. Code with the role credentials can set these variables, so the trusted Rust process still enforces authorization.

The one-time storage-access.ps1 migration backs up the root access descriptor in %LOCALAPPDATA%\Aarvak\ChatPermissions-v1 and restricts inherited access. The default run tests a disposable folder. Only -Apply changes the installed profile. WebView app-container exceptions are preserved. This is a permissions backup only. For an authorized permissions rollback with AARVAK closed, dot-source the script without -Apply and use Restore-AarvakAccess with the Chat folder and the matching root.sddl. This re-enables prior inheritance. Do not publish this backup. This prototype trusts the checkout and Windows account.

Older builds lack transaction settings. Before downgrading to a pre-policy build, with chat offline and owner approval, the setup role must disable row security on turns and drop scoped_turns in a transaction. Downgrading removes this protection. Rollback requires rebuilding the earlier committed version in a separate checkout with the app closed. Keep profile data intact and never run both versions against the same cluster at once.
