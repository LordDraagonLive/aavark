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

Each Galaxy has a separate history. Switching discards an unsent draft. Enter sends, Shift + Enter inserts a newline and Stop cancels a pending reply. Rust checks the installed model digest and sends recent same-Galaxy context to local Ollama. Pi has no tools. There are no external providers or live business actions.

Preserve %LOCALAPPDATA%\Aarvak\Chat, the machine owner record and the matching HKCU\Software\AARVAK\Bastion values. The launcher refuses to create fresh keys over an existing owner folder. There is no independent recovery. Never delete profile data to troubleshoot. PostgreSQL uses SCRAM on loopback. Bootstrap briefly creates a password file. Message text uses ChaCha20-Poly1305 bound to owner, Galaxy, request and role. Metadata remains visible. Rust binds the owner and Galaxy inside each chat transaction. PostgreSQL row security denies unscoped access for the chat role. This protects against a missed filter. Code with the role credentials can set these variables, so the trusted Rust process still enforces authorization.

The one-time storage-access.ps1 migration backs up the root access descriptor in %LOCALAPPDATA%\Aarvak\ChatPermissions-v1 and restricts inherited access. The default run tests a disposable folder. Only -Apply changes the installed profile. WebView app-container exceptions are preserved. This is a permissions backup only. For an authorized permissions rollback with AARVAK closed, dot-source the script without -Apply and use Restore-AarvakAccess with the Chat folder and the matching root.sddl. This re-enables prior inheritance. Do not publish this backup. This prototype trusts the checkout and Windows account.

Older builds lack transaction settings. Before downgrading to a pre-policy build, with chat offline and owner approval, the setup role must disable row security on turns and drop scoped_turns in a transaction. Downgrading removes this protection. Rollback requires rebuilding the earlier committed version in a separate checkout with the app closed. Keep profile data intact and never run both versions against the same cluster at once.
