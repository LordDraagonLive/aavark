import * as zlib from 'node:zlib'
import assert from 'node:assert/strict'
import {dispatch} from './cloud.mjs'

const requests=[]
let terminal={status:'completed'}
globalThis.fetch=async(url,init)=>{
  assert.equal(init.redirect,'error')
  requests.push({url:String(url),method:init.method,body:JSON.parse(typeof init.body==='string'?init.body:zlib.zstdDecompressSync(init.body))})
  const item={type:'message',role:'assistant',id:'fixture',content:[]}
  const output={...item,content:[{type:'output_text',text:'hello',annotations:[]}]}
  const events=[
    {type:'response.created',response:{id:'fixture',status:'in_progress'}},
    {type:'response.output_item.added',output_index:0,item},
    {type:'response.content_part.added',output_index:0,content_index:0,part:{type:'output_text',text:'',annotations:[]}},
    {type:'response.output_text.delta',output_index:0,content_index:0,delta:'hello'},
    {type:'response.output_item.done',output_index:0,item:output},
    {type:'response.completed',response:{id:'fixture',...terminal,output:[output],usage:{input_tokens:1,output_tokens:1,total_tokens:2}}}
  ]
  return new Response(events.map(x=>'event: '+x.type+'\ndata: '+JSON.stringify(x)+'\n\n').join(''),{headers:{'content-type':'text/event-stream'}})
}
const claim={'https://api.openai.com/auth':{chatgpt_account_id:'fixture'}}
const oauth={type:'oauth',expires:Date.now()+3600000,access:'x.'+Buffer.from(JSON.stringify(claim)).toString('base64')+'.x'}
const api={type:'api_key',key:'sk-synthetic'}
const copilot={...oauth,access:'fixture;proxy-ep=proxy.individual.githubcopilot.com;',availableModelIds:['gpt-5.6-luna','gpt-5.4-nano']}
const base={text:'public test',system:'synthetic'}
async function run(input,row){
  const events=[]
  await dispatch(input,x=>events.push(x),async id=>{assert.equal(id,input.provider);return row})
  return events
}
const input={...base,provider:'openai-codex',model:'gpt-5.6-sol'}
for (const [req,row] of [
 [input,api],[input,{...oauth,expires:1}],[{...input,history:[]},oauth],
 [{...input,provider:'other'},oauth],[{...input,model:'unknown'},oauth],
 [{...input,provider:'github-copilot',model:'gpt-5.4-nano'},{...copilot,access:'fixture;proxy-ep=proxy.invalid;'}],
 [{...input,provider:'openai',model:'gpt-5.4'},{...api,key:'!echo secret'}]
]){
  assert.ok((await run(req,row))[0].error)
}
assert.equal(requests.length,0)
for(const [provider,model,row,host] of [
 ['openai-codex',input.model,oauth,'chatgpt.com'],
 ['github-copilot','gpt-5.6-luna',copilot,'api.individual.githubcopilot.com'],
 ['github-copilot','gpt-5.4-nano',copilot,'api.individual.githubcopilot.com']
]){
  const result=await run({...base,provider,model},row)
  assert.deepEqual(result,[{delta:'hello'},{done:true}],provider+' '+JSON.stringify(result))
  assert.equal(requests.length,1)
  const request=requests.pop()
  assert.equal(new URL(request.url).hostname,host)
  assert.equal(request.method,'POST')
  assert.equal(request.body.model,model)
  assert.equal(request.body.stream,true)
  assert.equal(request.body.store,false)
  assert.ok(Array.isArray(request.body.input))
  if(provider==='github-copilot')assert.equal(new URL(request.url).pathname,'/responses')
  assert.match(JSON.stringify(request.body),/public test/)
  assert.ok(!request.body.tools?.length)
}
const apiInput={...base,provider:'openai',model:'gpt-5.4'}
for(const row of [oauth,api,{type:'api_key',env:{OPENAI_API_KEY:'sk-proj-example'}}])
  assert.deepEqual(await run(apiInput,row),[{error:'invalid_request'}])
assert.equal(requests.length,0)
const cpInput={...base,provider:'github-copilot',model:'gpt-5.4-nano'}
for(const [req,row] of [[cpInput,copilot],[input,oauth]]){
  for(const invalid of [{status:'queued'},{status:'in_progress'},{},{status:'completed',model:'other'}]){
    terminal=invalid
    const frames=await run(req,row)
    assert.equal(requests.length,1)
    requests.pop()
    assert.ok(!frames.some(frame=>frame.done),JSON.stringify(invalid))
    assert.deepEqual(frames.at(-1),{error:'invalid_completion'})
  }
}
terminal={status:'completed',model:cpInput.model}
const stale=Object.freeze({...copilot,refresh:'fixture',expires:1})
const stream=globalThis.fetch
const seen=[]
globalThis.fetch=async(url,init)=>{
  assert.equal(init.redirect,'error')
  if(init.method==='POST')return stream(url,init)
  seen.push(url)
  if(url==='https://api.github.com/copilot_internal/v2/token'){
    assert.equal(init.headers.Authorization,'Bearer fixture')
    return Response.json({token:copilot.access,expires_at:Date.now()/1000+3600})
  }
  assert.equal(url,'https://api.individual.githubcopilot.com/models')
  assert.equal(init.headers.Authorization,'Bearer '+copilot.access)
  return Response.json({data:[{id:cpInput.model,model_picker_enabled:true}]})
}
assert.deepEqual(await run(cpInput,stale),[{delta:'hello'},{done:true}])
assert.equal(seen.length,2)
assert.equal(requests.length,1)
assert.deepEqual(await run(cpInput,{...stale,enterpriseUrl:'https://invalid.example'}),[{error:'auth_required'}])
assert.deepEqual(await run(cpInput,{...copilot,availableModelIds:[]}),[{error:'model_unavailable'}])
assert.equal(seen.length,2)
requests.length=0
assert.deepEqual(await run(cpInput,{...copilot,availableModelIds:undefined}),[{error:'model_unavailable'}])
assert.deepEqual(await run(cpInput,{...copilot,availableModelIds:'stale'}),[{error:'model_unavailable'}])
assert.equal(requests.length,0)
for(const [status,error] of [[400,'request_rejected'],[422,'request_rejected'],[429,'rate_limited'],[503,'service_error']]){
  globalThis.fetch=async()=>new Response('private',{status})
  assert.deepEqual(await run(cpInput,copilot),[{error}])
}
globalThis.fetch=async()=>new Response('private',{status:401})
assert.deepEqual(await run(input,oauth),[{error:'auth_required'}])
assert.deepEqual(await run(cpInput,stale),[{error:'auth_required'}])
let calls=0
globalThis.fetch=async()=>{calls++;throw Error('private provider failure')}
assert.deepEqual(await run(input,oauth),[{error:'connection_failed'}])
assert.equal(calls,1)

async function failureCase(response,expected){
  let posts=0
  const accounts=[]
  const frames=[]
  globalThis.fetch=async(url,init)=>{
    posts++
    assert.equal(init.method,'POST')
    if(response instanceof Error)throw response
    return response
  }
  await dispatch(cpInput,x=>frames.push(x),async id=>{
    accounts.push(id)
    return {...copilot,availableModelIds:[cpInput.model]}
  })
  assert.deepEqual(frames,[{error:expected}])
  assert.equal(posts,1)
  assert.deepEqual(accounts,['github-copilot'])
}

for(const [status,error] of [[401,'auth_required'],[403,'access_denied'],[408,'provider_failed'],
  [409,'provider_failed'],[429,'rate_limited'],[503,'service_error']]){
  await failureCase(new Response('',{status}),error)
}
await failureCase(Error('synthetic socket failure'),'connection_failed')

const sse=events=>new Response(events.map(x=>'event: '+x.type+'\ndata: '+JSON.stringify(x)+'\n\n').join(''),
  {headers:{'content-type':'text/event-stream'}})
const savedConsole={log:console.log,warn:console.warn,error:console.error}
console.log=console.warn=console.error=()=>{}
try{
  await failureCase(new Response('event: response.output_text.delta\ndata: {bad-json}\n\n',
    {headers:{'content-type':'text/event-stream'}}),'stream_failed')
}finally{
  console.log=savedConsole.log
  console.warn=savedConsole.warn
  console.error=savedConsole.error
}
await failureCase(sse([{type:'response.failed',response:{status:'failed',error:{code:'synthetic',message:'redacted'}}}]),
  'stream_failed')
await failureCase(sse([{type:'response.completed',response:{id:'fixture',status:'completed',output:[]}}]),
  'empty_response')
await failureCase(sse([{type:'response.incomplete',response:{id:'fixture',status:'incomplete',
  incomplete_details:{reason:'max_output_tokens'},output:[]}}]),'invalid_completion')

console.log('PASS Responses fixture, account model availability, disabled API routes and single-post failure cases')
