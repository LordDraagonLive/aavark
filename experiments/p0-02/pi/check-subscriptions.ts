import assert from "node:assert/strict"
import { subscriptionCatalog } from "./subscriptions.ts"

for (const permission of ["net", "child", "fs.write", "addons", "worker", "ffi"] as const) {
  assert.equal(process.permission.has(permission), false, "run with node --permission")
}
const entries = await subscriptionCatalog()
assert.deepEqual(entries.map(e => e.id), ["openai", "github-copilot", "openai-codex"])
assert.equal(new Set(entries.map(e => e.plan)).size, 2)
assert.equal(entries[0].plan, entries[2].plan)
for (const entry of entries) {
  assert.equal(entry.auth, "oauth")
  assert.equal(entry.enabled, false)
  assert.equal(entry.fallback, false)
  console.log(entry.id, entry.plan, "OAuth registered, inactive")
}
