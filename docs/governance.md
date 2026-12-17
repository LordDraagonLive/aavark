# Security and execution policy

Deny ungranted actions. Derive scope from authenticated sessions and trusted configuration. An agent can propose an action. Only the gateway can dispatch. Enforce identity, purpose, current mode, data clearance, target, budget and cancellation independently of the model.

| Condition | Required behaviour |
|---|---|
| Missing business meaning | Ask a focused clarification. Do not execute. |
| Missing scope, revoked permission or prohibited destination | Deny. A user approval does not enable an unavailable capability. |
| Uncertain risk | Escalate for review. Do not default to low risk. |
| Eligible routine operation | Apply valid standing authority and current limits. |
| Consequential operation | Require exact authenticated approval, fresh authority, applicable step-up and durable intent. |
| Material change | Expire the old approval and recompute risk. |
| No durable audit | Block consequential execution and alert through an available channel. |
| Ambiguous external outcome | Persist unknown, reconcile and prevent blind retries. |
| Emergency stop | Stop admission and cancel eligible work. Reconcile effects already dispatched. |

Bind approvals to actor, scope, action, target, normalised arguments, relevant preconditions and expiry. Consume once with a transactional state transition. A later transport retry must identify the same operation. Keep raw prompts, credentials, audio and business payloads out of diagnostic logs. Recheck source links and caches after revocation.

Test no direct host writes from Pi, workflow or advisory workers. Remove default tools that bypass the gateway and restrict worker credentials and egress. A Git worktree alone cannot enforce containment. Treat missing isolation evidence as an activation blocker for the affected capability. Maintain independent owner recovery credentials outside the agent environment.
