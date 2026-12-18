# Phase 3 offline connector checks

R12-B.02, R15-A.02, R16-A.01, R16-B.03, R19-A, R23-A.02 and R24-B.03. The fixture uses opaque local identifiers. There is no network client, credential loader, scheduling service or external write operation.

A trusted host grants a specific principal, Galaxy, source type, connection and resource. The host plans a read and checks the same grant immediately before invoking a reader. A reader receives the authorized binding. A replacement grant invalidates previous tickets. Tickets are in-memory only. They cannot serve as external authentication.

## Owner-approved offline scenarios

| Scenario | Synthetic input | Expected evidence |
|---|---|---|
| External task authority | An update, duplicate and older revision of one Notion task | A scoped briefing points to one current source record. An unrelated Galaxy cannot see the record. |
| Repository boundary | One allowed repository and a second with a similar name | Only the exact granted resource reaches the reader. A queued read fails after revocation. |
| Dispatch | A normal notice and an explicitly approved critical exception during simulated quiet hours | The normal notice waits. The approved exception appears once. Delivery status remains separate from task state. |

No production quiet hours, priority rules, account mappings or repository allowlists are selected. Activepieces CE workflow activation and live connections require separate review.
