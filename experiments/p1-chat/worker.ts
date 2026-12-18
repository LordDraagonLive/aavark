// Offline scripted Pi adapter. No user text, database handle or live provider.
import { createInterface } from 'node:readline'
import { Agent } from '@earendil-works/pi-agent-core'
import { createAssistantMessageEventStream, type AssistantMessage } from '@earendil-works/pi-ai'

for (const cap of ['net','child','worker','fs.write','addons','ffi'] as const) {
  if (process.permission.has(cap)) throw Error('unexpected permission')
}
if (process.env.FIXTURE_PASSWORD || process.argv[2] !== 'offline-v1') throw Error('invalid context')
const input = createInterface({input:process.stdin})[Symbol.asyncIterator]()
const cost = {input:0,output:0,cacheRead:0,cacheWrite:0,total:0}
const agent = new Agent({
  initialState:{
    tools:[],
    model:{id:'offline-v1', name:'Scripted', provider:'fixture', api:'openai-completions',
      baseUrl:'https://fixture.invalid', input:['text'], reasoning:false, cost,
      contextWindow:4096, maxTokens:16}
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
      for (const delta of ['Local ','reply.']) {
        part.text += delta
        stream.push({type:'text_delta',contentIndex:0,delta,partial})
        const command = await input.next()
        if (command.done || command.value !== 'next') {
          agent.abort()
          stream.push({type:'error', reason:'aborted', error:{...partial,stopReason:'aborted'}})
          stream.end()
          return
        }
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
await agent.prompt('Emit the fixed two-part demonstration.')
await agent.waitForIdle()
const last = agent.state.messages.at(-1)
if (last?.role !== 'assistant' || agent.state.isStreaming) throw Error('incomplete stream')
console.log(last.stopReason)
await input.return?.()
process.stdin.destroy()
