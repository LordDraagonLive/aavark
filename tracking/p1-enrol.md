# Phase 1 · Disposable owner enrolment

2026-12-18 · R17-A.01–03 and R17-B.03 exploration. The local command starts a synthetic test only. It cannot register a real owner. Do not provide passwords, PINs, TOTP codes or account information.

From the repository root on the Windows test host with the [P0-04 tools](p0-04.md) available, run

```powershell
cargo build --locked --manifest-path experiments/p1-enrol/Cargo.toml
python -B experiments/p1-enrol/run.py
```

The [runner](../experiments/p1-enrol/run.py) builds offline after initial dependency retrieval. Each invocation creates a fresh loopback PostgreSQL cluster. The [schema](../experiments/p1-enrol/schema.sql) designates a synthetic Windows SID and grants a limited login read and insert access for one installation. The [Rust probe](../experiments/p1-enrol/src/main.rs) verifies the simulated identity and TOTP before atomically inserting the password verifier and sealed seed. The parent supplies generated inputs over a pipe and retains test material in memory across process restarts.

| Check | Observed in both complete runs |
|---|---|
| Different synthetic SID or wrong code | Denied. No owner record. |
| Child exits with code 42 after insert before commit | Zero owners after database restart. |
| Two concurrent requests with the same factors | Exactly one commit and one owner row. |
| New factors after restart | Replacement denied. Original password verified, replacement password rejected and original seed matched a subsequent time step. |
| Tampered encrypted seed | Decryption failed. |
| Cleanup | Cluster stopped, listener closed and disposable storage removed. |

The [lockfile](../experiments/p1-enrol/Cargo.lock) pins SQLx 0.8.6, Tokio 1.54.2, Argon2 0.5.3, totp-rs 5.7.2, chacha20poly1305 0.10.1 and zeroize 1.9.2. The fixed clock, OTP parameters and ephemeral key are test inputs. The limited login still trusts the Rust process to report the SID and enforce proof checks. No Windows access token, interactive prompt, authenticator application, vault, passkey, rate limits, replay protection for sign-in or recovery flow was verified. Production enrolment remains disabled.
