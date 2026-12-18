# Phase 3 | Activepieces CE receipt rehearsal

R14-A.01 to 03, R14-B.02, R15-B.01 to 02 and R21-B. Windows hosts the [test runner](../experiments/p3-ce/run.py) and the [Rust gate](../experiments/p3-connectors/src/bin/ce_gate.rs). Debian WSL2 Docker hosts the [disposable container](../experiments/p3-ce/instance.py). The image is pinned to the [P0-06 digest](p0-06.md). No production grants or user data.

## Reproduce

With the approved Windows and Debian setup, the cached CE image and Cargo dependencies, run from the project root.

```powershell
cargo build --locked --offline --manifest-path experiments/p3-connectors/Cargo.toml --bin ce_gate
python -B experiments/p3-ce/run.py
```

The harness uses Debian root for Docker only, loopback port 18716, no mounts, generated credentials, a 3 GiB container limit, two CPUs and one worker. Docker networking permits package retrieval. The webhook is an isolated test endpoint without authentication. Do not run on an untrusted host. Only the test client has the temporary management token. The [client](../experiments/p3-ce/client.py) uses internal UI endpoints for this release. No supported production management API entitlement is assumed.

## What is verified

- Register a synthetic webhook and code action. Publish it and capture the flow version. Check status and version before requesting dispatch. Retry only the unpublished draft trigger update on a transient 404.
- Bind the fixture owner, Galaxy, project, flow and occurrence in the local journal key. Match the registered version and argument against a stored intent. A new Rust process handles each call. The host supplies trusted fixture grants and revocation. This is not an authentication service.
- Race two submissions. Atomic creation of an immutable intent admits a single dispatcher. Reuse with a changed argument conflicts. An intent without a receipt requires reconciliation even if the dispatcher never submitted the webhook.
- Ignore the webhook acknowledgement. Check CE run history for the expected project, flow, version, successful run, input and action output. Restart CE after completion but before saving a local receipt. Repeat the readback and verify the same run ID. Refuse wrong evidence, revoked reads and conflicting receipts.
- Disable the flow and remove the test container with its anonymous volumes. If interrupted, inspect the lease and use `python -B experiments/p3-ce/instance.py stop` for the matching temporary instance only.

## Limits

The synthetic action only echoes an occurrence. The harness checks one isolated flow with bounded run history and a trusted temporary Windows filesystem supporting hard links. Duplicate suppression applies to requests passing through the gate. Direct CE calls bypass it. CE restart with a completed run does not establish in-flight recovery, power-loss durability, authenticated webhooks, exactly-once business effects, or independent reconciliation against a real destination. No external write, persistent workflow activation, live retry policy or desktop change. ERPNext remains deferred.
