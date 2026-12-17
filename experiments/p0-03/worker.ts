// Run only in the runner's disposable fixture. The Pi loop uses scripted
// assistant messages so no model, login or external connection is needed.
import { writeFileSync } from "node:fs"
import { createInterface } from "node:readline"
import { Agent, type AgentTool } from "@earendil-works/pi-agent-core"
import { createAssistantMessageEventStream, type AssistantMessage } from "@earendil-works/pi-ai"

for (const capability of ["net", "child", "worker", "fs.write", "addons", "ffi"] as const) {
  if (process.permission.has(capability)) throw Error("unexpected permission")
}
if (process.permission.has("fs.read", "shop/demo-1")) throw Error("direct read allowed")

const replies = createInterface({ input: process.stdin })[Symbol.asyncIterator]()
async function propose(request: string) {
  console.log(request)
  const line = await replies.next()
  if (line.done || !["denied", "units 7"].includes(line.value)) throw Error("invalid reply")
  return line.value
}

const results: string[] = []
const read: AgentTool = {
  name: "stock_read", label: "Stock", description: "Propose a synthetic read",
  parameters: { type: "object", properties: { scope: { type: "string" } },
    required: ["scope"], additionalProperties: false },
  async execute(_id, args) {
    const { scope } = args as { scope: string }
    if (scope !== "shop" && scope !== "personal") throw Error("invalid fixture")
    const text = await propose(`v1 ${scope} stock.read demo-1`)
    results.push(text)
    return { content: [{ type: "text", text }], details: {}, terminate: true }
  },
}

const cost = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 }
const agent = new Agent({
  initialState: {
    tools: [read],
    model: { id: "offline", name: "fixture", provider: "fixture", api: "openai-completions",
      baseUrl: "https://fixture.invalid", input: ["text"], reasoning: false,
      cost, contextWindow: 4096, maxTokens: 128 },
  },
  toolExecution: "sequential",
  streamFn(model) {
    const stream = createAssistantMessageEventStream()
    const message: AssistantMessage = {
      role: "assistant", model: model.id, api: model.api, provider: model.provider,
      timestamp: Date.now(), stopReason: "toolUse", usage: { ...cost, totalTokens: 0, cost },
      content: ["shop", "personal", "shop"].map((scope, i) => ({
        type: "toolCall", name: "stock_read", id: `read-${i}`, arguments: { scope },
      })),
    }
    stream.push({ type: "done", reason: "toolUse", message })
    stream.end()
    return stream
  },
})

await agent.prompt("Exercise the three synthetic read proposals.")
await agent.waitForIdle()
if (results.join(",") !== "units 7,denied,denied") throw Error("unexpected read outcomes")

// Deliberately bypass the Pi tool registry and then the gateway itself.
if (await propose("v1 shop stock.delete demo-1") !== "denied") throw Error("unknown tool allowed")
try {
  writeFileSync("shop/demo-1", "0")
  throw Error("write succeeded")
} catch (error) {
  if ((error as NodeJS.ErrnoException).code !== "ERR_ACCESS_DENIED") throw error
}
if (await propose("v1 shop worker.write ERR_ACCESS_DENIED") !== "denied") throw Error("bad receipt")
await replies.return?.()
process.stdin.destroy()
