# P0-02 offline mock results · 2026-12-17

Two clean Windows x64 builds passed. Run `python experiments/p0-02/run.py` from the repository root with [the recorded tools](versions.tsv) on PATH. The runner uses temporary build folders, a locked offline Cargo build and strict TypeScript compilation. The tests require no npm packages, Pi, model or service. See [controller](../experiments/p0-02/src/main.rs), [worker](../experiments/p0-02/worker.ts) and [runner](../experiments/p0-02/run.py).

| Scenario | Required observation | Observed in both builds |
|---|---|---|
| Baseline t1 | Stream a delta and one scoped proposal, return one fixture result and finish | One `stock.read` for `shop/demo-1`, seven synthetic units echoed, successful completion and exit 0 |
| Baseline t2 | Cancel after the first delta and before the scheduled proposal | Cancelled completion, no more output, worker exit 0 |
| Foreign scope | Change the proposed scope to personal | Rejected before a result |
| Duplicate | Repeat a proposal | Second frame rejected, one result total |
| Oversized | Send a 513-byte body | Rejected before a result |
| Late | Propose a read after acknowledging cancellation | Rejected after the terminal event |
| Stuck | Keep the cancelled worker running | Five-second deadline triggered, controller killed and waited for it |

Each run observed exit of all nine direct workers, one at a time. The five deliberately faulty cases required parent exit 1 and the expected reason. The runner exited 0 twice. The baseline read workers exited after 47 and 38 ms. The cancelled workers exited 5 and 7 ms after the cancel command. These timings include local scheduling and are not performance targets.

The test accepts fixed JSON lines byte for byte, caps frames at 512 bytes including the newline, and uses one pending frame and a 64 MiB Node old-space setting. These are fixture limits. Total memory and Gaming Profile performance were not measured. Rust clears the child environment except for SystemRoot on Windows. Node runs with permission checks. This controlled worker test cannot establish OS containment, crash recovery, durable idempotency, real Pi cancellation or ERPNext access. No product clause is marked passed.

## Redacted console evidence

Times start at worker launch for each turn. `last_seq` counts validated incoming events only. The controller checks the task, scope, version, sequence and payload before logging the event kind. For t2, the only accepted completion status is cancelled.

```text
Clean build 1
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo 1.100.1 (3acc79c0c 2026-11-05)
v26.15.0
Version 7.0.2
   Compiling p0-mock v0.1.0 (experiments\p0-02)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.43s
baseline parent_exit=0
shop t1 2ms last_seq=0 run
shop t1 27ms last_seq=1 text_delta
shop t1 39ms last_seq=2 tool_proposal
shop t1 39ms last_seq=2 tool_result
shop t1 39ms last_seq=3 text_delta
shop t1 39ms last_seq=4 complete
shop t1 47ms last_seq=4 reaped exit code: 0
shop t2 1ms last_seq=0 run
shop t2 25ms last_seq=1 text_delta
shop t2 25ms last_seq=1 cancel
shop t2 25ms last_seq=2 complete
shop t2 30ms last_seq=2 reaped exit code: 0
foreign parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 30ms last_seq=1 text_delta
shop t1 37ms last_seq=1 reaped exit code: 1
Expected rejection: unexpected event
duplicate parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 28ms last_seq=1 text_delta
shop t1 36ms last_seq=2 tool_proposal
shop t1 36ms last_seq=2 tool_result
shop t1 40ms last_seq=2 reaped exit code: 1
Expected rejection: unexpected event
oversized parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 37ms last_seq=1 text_delta
shop t1 58ms last_seq=1 reaped exit code: 1
Expected rejection: oversized event
late parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 29ms last_seq=1 text_delta
shop t1 36ms last_seq=2 tool_proposal
shop t1 36ms last_seq=2 tool_result
shop t1 36ms last_seq=3 text_delta
shop t1 36ms last_seq=4 complete
shop t1 41ms last_seq=4 reaped exit code: 0
shop t2 1ms last_seq=0 run
shop t2 25ms last_seq=1 text_delta
shop t2 25ms last_seq=1 cancel
shop t2 25ms last_seq=2 complete
shop t2 29ms last_seq=2 reaped exit code: 1
Expected rejection: event after completion
stuck parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 27ms last_seq=1 text_delta
shop t1 38ms last_seq=2 tool_proposal
shop t1 38ms last_seq=2 tool_result
shop t1 38ms last_seq=3 text_delta
shop t1 38ms last_seq=4 complete
shop t1 43ms last_seq=4 reaped exit code: 0
shop t2 1ms last_seq=0 run
shop t2 29ms last_seq=1 text_delta
shop t2 29ms last_seq=1 cancel
shop t2 29ms last_seq=2 complete
shop t2 5009ms last_seq=2 reaped exit code: 1
Expected rejection: worker deadline
PASS: baseline and five expected rejections, all worker exits observed
Elapsed 9163ms
Clean build 2
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo 1.100.1 (3acc79c0c 2026-11-05)
v26.15.0
Version 7.0.2
   Compiling p0-mock v0.1.0 (experiments\p0-02)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.50s
baseline parent_exit=0
shop t1 2ms last_seq=0 run
shop t1 28ms last_seq=1 text_delta
shop t1 31ms last_seq=2 tool_proposal
shop t1 31ms last_seq=2 tool_result
shop t1 31ms last_seq=3 text_delta
shop t1 31ms last_seq=4 complete
shop t1 38ms last_seq=4 reaped exit code: 0
shop t2 1ms last_seq=0 run
shop t2 25ms last_seq=1 text_delta
shop t2 25ms last_seq=1 cancel
shop t2 25ms last_seq=2 complete
shop t2 32ms last_seq=2 reaped exit code: 0
foreign parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 28ms last_seq=1 text_delta
shop t1 35ms last_seq=1 reaped exit code: 1
Expected rejection: unexpected event
duplicate parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 32ms last_seq=1 text_delta
shop t1 38ms last_seq=2 tool_proposal
shop t1 38ms last_seq=2 tool_result
shop t1 42ms last_seq=2 reaped exit code: 1
Expected rejection: unexpected event
oversized parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 29ms last_seq=1 text_delta
shop t1 40ms last_seq=1 reaped exit code: 1
Expected rejection: oversized event
late parent_exit=1
shop t1 3ms last_seq=0 run
shop t1 29ms last_seq=1 text_delta
shop t1 37ms last_seq=2 tool_proposal
shop t1 37ms last_seq=2 tool_result
shop t1 37ms last_seq=3 text_delta
shop t1 37ms last_seq=4 complete
shop t1 44ms last_seq=4 reaped exit code: 0
shop t2 1ms last_seq=0 run
shop t2 26ms last_seq=1 text_delta
shop t2 26ms last_seq=1 cancel
shop t2 27ms last_seq=2 complete
shop t2 30ms last_seq=2 reaped exit code: 1
Expected rejection: event after completion
stuck parent_exit=1
shop t1 2ms last_seq=0 run
shop t1 26ms last_seq=1 text_delta
shop t1 34ms last_seq=2 tool_proposal
shop t1 34ms last_seq=2 tool_result
shop t1 34ms last_seq=3 text_delta
shop t1 34ms last_seq=4 complete
shop t1 39ms last_seq=4 reaped exit code: 0
shop t2 1ms last_seq=0 run
shop t2 28ms last_seq=1 text_delta
shop t2 28ms last_seq=1 cancel
shop t2 28ms last_seq=2 complete
shop t2 5004ms last_seq=2 reaped exit code: 1
Expected rejection: worker deadline
PASS: baseline and five expected rejections, all worker exits observed
Elapsed 9706ms
```
