# Bastion · local Windows sign-in and chat

Build from the project root on 64-bit Windows with Python 3 and the Windows .NET Framework compiler. Keep this checkout in place. The app runs the Rust binary and compiled Svelte and Pi files from desktop/target. This build assumes Rust with MSVC, WebView2 Runtime, Node 26.15.0 at %LOCALAPPDATA%\Programs\Aarvak-Node\node-v26.15.0-win-x64, the Phase 0 PostgreSQL 18.7 binaries at %LOCALAPPDATA%\Aarvak-P0-04\pgsql\bin and native Ollama on loopback port 11434. The build verifies the WebView2 SDK archive digest for 1.0.4402.50 and copies its license beside the executable.

```powershell
npm.cmd ci --prefix desktop --ignore-scripts --no-audit --no-fund
python -B windows/bastion/build.py --test
```

The test uses generated credentials, an isolated current-user registry key and an in-memory form callback. It never invokes UAC. The compiler builds a separate unsigned executable without the test harness. Build output stays under the ignored target directory.

## Existing account

Enter your username with its original capitalization once after updating. The old owner record contains only an exact-case username digest. After a successful sign-in, Bastion protects the original spelling in the Windows profile and checks future variations against the existing digest. Password capitalization still matters. There is no need to repeat setup or approve UAC.

Closing Bastion keeps you signed in. Open the app from the same Windows account after a restart to resume. **Sign out** clears the saved session and returns other open windows to sign-in on activation or the next two-second check. A missing or invalid session also requires sign-in. Losing the spelling cache requires the original capitalization again on version 1 accounts.

## First run on a new installation

1. Open `target\bastion\Aarvak.exe` normally from your intended local Windows account. Do not use Run as administrator.
2. Choose an AARVAK username and a unique password. Enter the password twice. Usernames ignore capitalization. Passwords are case-sensitive. Windows credentials belong only in Windows dialogs.
3. Select **Create account**. Check that the one-time Windows prompt is for the executable you just built. Cancel if it asks you to use a different administrator or the path is unexpected. This local build is unsigned.
4. After approval, sign in with the new AARVAK credentials. Close and reopen to check that the chat appears without another setup prompt.

Successful setup persists an owner on this PC. No password reset, recovery, account transfer or uninstall workflow is implemented. Use a password manager. Losing the Windows profile or the AARVAK password may prevent access. Do not use the prototype to protect real business data.

## Boundary

The WinForms UI stays unelevated. The helper reads only a bounded, protected handoff from the session-local mapping. The command line carries a random mapping identifier and a digest of ciphertext. It accepts no custom destination. The record binds a username digest, password verifier and Windows SID under current-user DPAPI. Password derivation uses Windows CNG PBKDF2-HMAC-SHA256 with a 32-byte random salt, 600,000 iterations and a 32-byte output.

The elevated process checks the binding against its own token and prepares a restricted key below 64-bit HKLM\SOFTWARE. Administrators and SYSTEM have full control. The designated account has read access. Rename publishes a complete key as `AARVAK.Bastion.Owner`. A malformed existing record fails closed. Cancelling UAC does not write an owner. A hard kill before rename could leave a protected temporary sibling. No automatic reset or takeover is offered.

The session is a random 32-byte value protected by Windows current-user DPAPI and bound to the owner record. The session and optional legacy spelling use separate purposes under HKCU\Software\AARVAK\Bastion. No password is saved there. Session state has no expiry. Anyone using the unlocked Windows profile can resume the app. Sign-out deletes the current session, but there is no independent service to prevent rollback of copied profile state.

## Connected local chat

Start native Ollama, open target\bastion\Aarvak.exe normally and use one window. Pick Personal, HelaGen, Adhikari Osusala or AARVAK Development. Switching discards an unsent draft. Enter sends, Shift + Enter adds a line and Stop cancels a pending reply. Closing the window interrupts outstanding work. Reopen after shutdown finishes. Sign out ends access without deleting history.

The desktop passes owner-bound keys through a private pipe after checking the saved session. The local database runs on demand at a loopback port. PostgreSQL uses SCRAM. Bootstrap briefly writes a random administrator password file under the profile and removes it after initdb. Interrupted setup may require manual investigation. Never delete a cluster to fix startup. Message text uses ChaCha20-Poly1305 with owner, Galaxy, request and role bound to the ciphertext. Metadata such as turn state and sequence remains visible. Preserve both %LOCALAPPDATA%\Aarvak\Chat and the matching DPAPI-protected Chat.v1 value under the Bastion profile. There is no independent key recovery.

Rust checks the installed huihui_ai/qwen3.5-abliterated:9b digest before sending recent same-Galaxy context to native Ollama. Pi runs as a restricted text adapter without tools. No fallback, remote provider or model pull. The prototype limits a prompt to 4096 UTF-8 bytes and generates up to 384 tokens with a 180-second timeout. A missing model or interrupted stream can leave a failed turn. Only completed turns supply context. These are implementation limits for this build.

For isolated checks run python -B windows/bastion/build.py --connected and python -B desktop/test.py. Both use generated inputs with local inference. The former opens a hidden WebView with a disposable Windows profile directory and temporary registry records. Neither needs the registered account.

The unsigned prototype trusts the local Windows account, writable checkout and local runtime. Sign-out is not a defense against malicious software in the same account. No TOTP, passkey, retry delay, ERP, voice, live task execution or production backup is enabled.
