# Foundry Rust and Svelte trial fixture

Disposable source only. No provider, credentials, production project or installed AARVAK instance.

## Accepted criteria

- **TRIAL-01**: `within_limit` accepts 64 bytes inclusively and rejects values above 64.
- **TRIAL-02**: `TrialCard.svelte` compiles without warnings.
- **TRIAL-03**: Rust and Svelte checks are independent, fixed verifier steps.
- **TRIAL-04**: Edit and check approvals are separate and bound to this base revision and exact diff.

## References

- TRIAL-01 is exercised by `tests/acceptance.rs`.
- TRIAL-02 is exercised by the Foundry Svelte compiler verifier.
- TRIAL-03 and TRIAL-04 use the Foundry local workflow and its fixed test runners.

The Cargo manifest, lockfile and acceptance tests are fixed inputs. Only `src/lib.rs` and
`TrialCard.svelte` are editable in this trial.

The fixture is synthetic and disposable. It is not product policy and does not grant access to the running installation.
