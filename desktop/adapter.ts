// Rust owns network access. Pi receives one prompt and text frames only.
import { createInterface } from 'node:readline'
import { Agent } from '@earendil-works/pi-agent-core'
import { createAssistantMessageEventStream, type AssistantMessage } from '@earendil-works/pi-ai'

for (const cap of ['net','child','worker','fs.write','addons','ffi'] as const) {
  if (process.permission.has(cap)) throw Error('unexpected permission')
}
const input = createInterface({input:process.stdin})[Symbol.asyncIterator]()
const cost = {input:0,output:0,cacheRead:0,cacheWrite:0,total:0}
const prompt = JSON.parse((await input.next()).value)
const agent = new Agent({
  initialState:{
    tools:[],
    model:{id:prompt.model, name:'Bernard', provider:'ollama', api:'openai-completions',
      baseUrl:'http://127.0.0.1:11434', input:['text'], reasoning:false, cost,
      contextWindow:2048, maxTokens:384}
  },
  streamFn(model) {
    const stream = createAssistantMessageEventStream()
    const part = {type:'text' as const,text:''}
    const partial: AssistantMessage = {role:'assistant', api:model.api, provider:model.provider,
      model:model.id, timestamp:Date.now(), content:[part], stopReason:'stop',
      usage:{...cost,totalTokens:0,cost}}
    void (async () => {
      stream.push({type:'start',partial})
      stream.push({type:'text_start',contentIndex:0,partial})
      console.log('ready')
      while (true) {
        const frame = await input.next()
        if (frame.done) throw Error('missing terminal frame')
        if (frame.value === 'done') break
        const delta = JSON.parse(frame.value)
        part.text += delta
        stream.push({type:'text_delta',contentIndex:0,delta,partial})
      }
      stream.push({type:'text_end',contentIndex:0,content:part.text,partial})
      stream.push({type:'done',reason:'stop',message:partial})
      stream.end()
    })()
    return stream
  },
})
agent.subscribe(event => {
  if (event.type === 'message_update' && event.assistantMessageEvent.type === 'text_delta') {
    console.log(JSON.stringify(event.assistantMessageEvent.delta))
  }
})
await agent.prompt(prompt.text)
await agent.waitForIdle()
const last = agent.state.messages.at(-1)
if (last?.role !== 'assistant' || agent.state.isStreaming) throw Error('incomplete stream')
console.log(last.stopReason)
await input.return?.()
process.stdin.destroy()
