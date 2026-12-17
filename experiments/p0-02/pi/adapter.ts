import { createInterface } from "node:readline"
import { Agent, type AgentTool } from "@earendil-works/pi-agent-core"
import { streamSimple } from "@earendil-works/pi-ai/api/openai-completions"
import type { Model } from "@earendil-works/pi-ai"

const input = createInterface({ input: process.stdin })[Symbol.asyncIterator]()
const model: Model<"openai-completions"> = {
  id: "fixture-local", name: "Local fixture", provider: "ollama",
  api: "openai-completions", baseUrl: "http://127.0.0.1:11434/v1",
  input: ["text"], reasoning: false, contextWindow: 4096, maxTokens: 128,
  cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
}

async function turn(task: "t1" | "t2") {
  const read = task === "t1"
  const header = { v: 1, task_id: task, scope: "shop" }
  let seq = 0, calls = 0, tools = 0, answer = "", cancelled = false
  function emit(type: string, fields: object) {
    console.log(JSON.stringify({ v: 1, task_id: task, seq: ++seq, scope: "shop", type, ...fields }))
  }
  async function command(type: string) {
    const line = await input.next()
    if (line.done || line.value.length > 512) throw Error()
    const msg = JSON.parse(line.value)
    if (msg.type !== type || msg.task_id !== task || msg.v !== 1 || msg.scope !== "shop") throw Error()
    return msg
  }
  await command("run")

  // Pi builds and parses the OpenAI-compatible request. Only the outer test
  // runner can reach Ollama. No provider headers or raw model text are logged.
  const relay: typeof fetch = async (url, init) => {
    if (String(url) !== model.baseUrl + "/chat/completions" || init?.method !== "POST" ||
        typeof init.body !== "string" || init.body.length > 16384 ||
        ++calls > (read ? 2 : 1)) throw Error()
    console.log(JSON.stringify({ ...header, type: "inference", payload: JSON.parse(init.body) }))
    const body = new ReadableStream<Uint8Array>({
      async start(controller) {
        const encoder = new TextEncoder()
        init.signal?.addEventListener("abort", () => controller.error(new DOMException("Cancelled", "AbortError")), { once: true })
        for (;;) {
          const line = await input.next()
          if (line.done) throw Error()
          if (line.value === "END") return controller.close()
          if (line.value === "PAUSE") return
          if (!line.value.startsWith("data: ")) throw Error()
          controller.enqueue(encoder.encode(line.value + "\n\n"))
        }
      },
    })
    return new Response(body, { headers: { "content-type": "text/event-stream" } })
  }
  const stock: AgentTool = {
    name: "stock_read", label: "Stock", description: "Look up stock for one SKU.",
    parameters: { type: "object", properties: { sku: { type: "string", enum: ["demo-1"] } },
      required: ["sku"], additionalProperties: false },
    async execute(_id, args) {
      if (!read || ++tools !== 1 || JSON.stringify(args) !== '{"sku":"demo-1"}') throw Error()
      emit("tool_proposal", { action: "stock.read", sku: "demo-1" })
      const result = await command("tool_result")
      if (!Number.isSafeInteger(result.units)) throw Error()
      return { content: [{ type: "text", text: String(result.units) }], details: {} }
    },
  }
  const agent = new Agent({
    initialState: { model, tools: read ? [stock] : [], systemPrompt: "Follow the synthetic test instructions exactly." },
    toolExecution: "sequential",
    streamFn: (_, context, options) => streamSimple(model, context, {
      // The SDK requires a nonempty placeholder. No headers reach the relay.
      ...options, fetch: relay, apiKey: "local", maxTokens: 128, maxRetries: 0,
    }),
  })
  agent.subscribe(async event => {
    if (event.type !== "message_update" || event.assistantMessageEvent.type !== "text_delta") return
    const text = event.assistantMessageEvent.delta
    if (!text) return
    if (read) {
      if (tools === 1) {
        answer += text
        if (answer.trim() === "7" && seq === 1) emit("text_delta", { text: "7" })
      }
    } else if (!cancelled) {
      emit("text_delta", { redacted: true })
      await command("cancel")
      cancelled = true
      agent.abort()
    }
  })
  await agent.prompt(read
    ? "Call stock_read exactly once for SKU demo-1. After the tool returns, reply with just the integer it returned."
    : "Count from one to one hundred, writing each number in words.")
  await agent.waitForIdle()
  const last = agent.state.messages.at(-1)
  if (last?.role !== "assistant" || agent.state.isStreaming) throw Error()
  if (read ? last.stopReason !== "stop" || answer.trim() !== "7" || calls !== 2 || tools !== 1
           : last.stopReason !== "aborted" || !cancelled || calls !== 1) throw Error()
  emit("complete", { status: read ? "succeeded" : "cancelled" })
}

try {
  for (const capability of ["net", "child", "worker", "fs.write", "addons", "ffi"] as const) {
    if (process.permission.has(capability)) throw Error()
  }
  await turn("t1")
  await turn("t2")
} catch {
  process.exitCode = 1
} finally {
  await input.return?.()
  process.stdin.destroy()
}
