import {open} from 'node:fs/promises'
import {join} from 'node:path'
import {pathToFileURL} from 'node:url'
import {createModels} from '@earendil-works/pi-ai'
import {githubCopilotProvider} from '@earendil-works/pi-ai/providers/github-copilot'
import {openaiCodexProvider} from '@earendil-works/pi-ai/providers/openai-codex'


const factories = new Map([
  ['openai-codex',openaiCodexProvider],
  ['github-copilot',githubCopilotProvider]
])
const maxAuth=1024*1024
async function readLogin(provider) {
  const file=await open(join(process.env.USERPROFILE,'.pi','agent','auth.json'),'r')
  try {
    const buffer=Buffer.alloc(maxAuth+1)
    let size=0
    while(size<=maxAuth) {
      const {bytesRead}=await file.read(buffer,size,buffer.length-size,null)
      if(!bytesRead) return JSON.parse(buffer.toString('utf8',0,size))[provider]
      size+=bytesRead
    }
  } finally { await file.close() }
}

const copilotOrigin=/^https:\/\/api\.(?:(?:individual|business|enterprise)\.)?githubcopilot\.com$/

// Pi's OAuth helper uses global fetch for these two GETs. This worker handles
// one request per process. Restore fetch before the separate inference POST.
async function refreshCopilot(adapter,row) {
  if(row.enterpriseUrl||typeof row.refresh!=='string'||!/^\S+$/.test(row.refresh))throw Error()
  const original=globalThis.fetch
  let step=0
  try {
    globalThis.fetch=(url,init)=>{
      if((init?.method??'GET')!=='GET'||init?.body!==undefined)throw Error()
      if(step===0 && url==='https://api.github.com/copilot_internal/v2/token')step++
      else if(step===1 && copilotOrigin.test(new URL(url).origin) && url===new URL(url).origin+'/models')step++
      else throw Error()
      return original(url,{...init,redirect:'error'})
    }
    return await adapter.auth.oauth.refresh({type:'oauth',refresh:row.refresh},AbortSignal.timeout(15000))
  } finally {globalThis.fetch=original}
}

async function login(provider,row,adapter) {
  if(provider==='github-copilot' && row?.type==='oauth' && Number.isFinite(row.expires)
      && row.expires<=Date.now()+300000)row=await refreshCopilot(adapter,row)
  if(row?.type!=='oauth'||typeof row.access!=='string'||!row.access.trim()||
      !Number.isFinite(row.expires)||row.expires<=Date.now()+300000)return
  return {type:'oauth',access:row.access,expires:row.expires,availableModelIds:row.availableModelIds}
}

export async function dispatch(input,emit,read=readLogin) {
  let error='invalid_request'
  try {
    const {provider,model,text,system}=input
    if(!factories.has(provider)||typeof model!=='string'||!/^[a-zA-Z0-9._:/-]{1,128}$/.test(model)||
       Object.keys(input).length!==4||![text,system].every(v=>typeof v==='string'&&v.trim()&&Buffer.byteLength(v)<=4096))
      throw Error()
    error='auth_required'
    const adapter=factories.get(provider)()
    let credential
    const models=createModels({
      authContext:{env:async()=>undefined,fileExists:()=>false},
      credentials:{
        async read(id){if(id!==provider)throw Error(); return credential},
        async modify(){throw Error()}, async delete(){throw Error()}, async list(){return []}
      }
    })
    models.setProvider(adapter)
    const selected=models.getModel(provider,model)
    if(!selected||selected.id!==model||selected.provider!==provider){error='unknown_model';throw Error()}
    credential=await login(provider,await read(provider),adapter)
    if(!credential)throw Error()
    if(provider==='github-copilot' &&
      (!Array.isArray(credential.availableModelIds)||!credential.availableModelIds.includes(model))){
      error='model_unavailable'
      throw Error()
    }
    const auth=await models.getAuth(selected)
    if(!auth?.auth?.apiKey||auth.auth.apiKey!==(credential.access??credential.key))throw Error()
    const endpoint=auth.auth.baseUrl??selected.baseUrl
    if(provider==='github-copilot'&&!copilotOrigin.test(endpoint))throw Error()
    error='provider_failed'
    const origin=new URL(endpoint).origin
    let dispatched=false,completed=false,accepted=false
    // Pi normalizes queued and in_progress to stop. Inspect Responses events first.
    const onProviderStreamEvent=event=>{
      if(!['response.completed','response.done','response.incomplete'].includes(event?.type))return
      const response=event.response
      if(completed||event.type==='response.incomplete'||response?.status!=='completed'||
        (response.model!==undefined&&response.model!==model)){
        error='invalid_completion'
        throw Error()
      }
      completed=true
    }
    const sendOnce=async(url,init)=>{
      if(dispatched||new URL(url).origin!==origin||init?.method!=='POST')throw Error()
      dispatched=true
      let response
      try{response=await globalThis.fetch(url,{...init,redirect:'error'})}
      catch{error='connection_failed';throw Error()}
      accepted=response.ok
      if(accepted)error='stream_failed'
      if(response.status===401)error='auth_required'
      if(response.status===403)error='access_denied'
      if(response.status===429)error='rate_limited'
      if(response.status===400||response.status===422)error='request_rejected'
      if(response.status>=500)error='service_error'
      return response
    }
    const events=models.streamSimple(selected,{
      systemPrompt:system,messages:[{role:'user',content:text,timestamp:Date.now()}],tools:[]
    },{fetch:sendOnce,onProviderStreamEvent,transport:'sse',maxRetries:0,signal:AbortSignal.timeout(150000)})
    let size=0
    for await(const event of events) {
      if(event.type==='text_delta'){
        size+=Buffer.byteLength(event.delta)
        if(size>32768)throw Error()
        emit({delta:event.delta})
      }
      if(event.type==='error'||event.type==='toolcall_start')throw Error()
      if(event.type==='done'){
        if(!accepted||error==='invalid_completion')throw Error()
        if((['openai-responses','openai-codex-responses'].includes(selected.api)&&!completed)||
          event.reason!=='stop'||event.message.provider!==provider||event.message.model!==model){
          error='invalid_completion';throw Error()
        }
        if(!size){error='empty_response';throw Error()}
        emit({done:true})
        return
      }
    }
    throw Error()
  } catch {emit({error})}
}

if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url){
  const emit=frame=>process.stdout.write(JSON.stringify(frame)+'\n')
  try{
    let input=''
    process.stdin.setEncoding('utf8')
    for await(const part of process.stdin){
      input+=part
      if(input.length>65536)throw Error()
    }
    await dispatch(JSON.parse(input),emit)
  }catch{emit({error:'invalid_request'})}
}
