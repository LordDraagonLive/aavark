// Synthetic worker only. The experiment needs no npm packages or model.
declare const process: {
  stdin: AsyncIterable<Uint8Array>
  permission: { has(scope: string): boolean }
  exitCode: number
}

const restricted = ["child", "worker", "net", "fs.write", "addons", "ffi"]
if (restricted.some(scope => process.permission.has(scope))) {
  throw new Error("unexpected worker permission")
}

type Task = "t1" | "t2"
let task: Task | undefined
let seq = 0
let state: "idle" | "planning" | "waiting" | "done" = "idle"
let timer: ReturnType<typeof setTimeout> | undefined

function send(type: "text_delta" | "tool_proposal" | "complete", data: object) {
  console.log(JSON.stringify({ v: 1, task_id: task, seq: ++seq, type, data: { scope: "shop", ...data } }))
}

function propose() {
  state = "waiting"
  send("tool_proposal", { action: "stock.read", args: { sku: "demo-1" } })
}

function receive(line: string) {
  const msg = JSON.parse(line)
  if (msg.v !== 1 || msg.scope !== "shop") throw new Error("bad scope or version")
  if (state === "idle" && msg.type === "run" && ["t1", "t2"].includes(msg.task_id)) {
    task = msg.task_id
    state = "planning"
    send("text_delta", { text: "Checking" })
    // Keep the second turn in flight until the parent can react to its first event.
    timer = setTimeout(propose, task === "t1" ? 0 : 1000)
    return
  }
  if (!task || msg.task_id !== task) throw new Error("bad task")
  if (state === "planning" && msg.type === "cancel") {
    clearTimeout(timer)
    send("complete", { status: "cancelled" })
  } else if (state === "waiting" && msg.type === "tool_result" &&
             msg.sku === "demo-1" && Number.isSafeInteger(msg.units)) {
    send("text_delta", { text: String(msg.units) })
    send("complete", { status: "succeeded" })
  } else {
    throw new Error("unexpected command")
  }
  state = "done"
}

async function main() {
  let pending = ""
  for await (const chunk of process.stdin) {
    for (const byte of chunk) {
      if (byte === 10) {
        receive(pending)
        pending = ""
      } else {
        if (byte < 32 || byte > 126 || pending.length >= 512) throw new Error("bad frame")
        pending += String.fromCharCode(byte)
      }
    }
  }
  if (pending || state !== "done") throw new Error("premature EOF")
}

main().catch(() => {
  clearTimeout(timer)
  process.exitCode = 1
})
