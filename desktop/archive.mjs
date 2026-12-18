import {BlobReader,ZipReader} from '@zip.js/zip.js/lib/zip-native.js'

const limit=64*1024*1024
const encoder=new TextEncoder()
export const size=text=>encoder.encode(text).length
const valid=(value,max)=>typeof value==='string' && value.trim() && !value.includes('\0') && size(value)<=max
const invalid=()=>{throw Error('Invalid or unsupported ChatGPT export.')}

function conversation(c){
  if(!c || typeof c.mapping!=='object' || !c.mapping)return
  const conversation=c.conversation_id || c.id
  if(!valid(conversation,256))return
  const title=valid(c.title,1024)?c.title:'Untitled chat'
  let key=c.current_node
  if(!key){
    const leaves=Object.keys(c.mapping).filter(k=>c.mapping[k]?.children?.length===0)
    if(leaves.length!==1)return
    key=leaves[0]
  }
  const seen=new Set(), items=[]
  let skipped=0
  while(key!=null){
    if(!valid(key,256)||seen.has(key)||!Object.hasOwn(c.mapping,key))return
    seen.add(key)
    const node=c.mapping[key]
    if(!node || typeof node!=='object')return
    const m=node.message, role=m?.author?.role, content=m?.content
    if(m && ['user','assistant'].includes(role) && !m.metadata?.is_visually_hidden_from_conversation &&
      (!m.recipient || m.recipient==='all') && (!m.channel || m.channel==='final') &&
      ['text','multimodal_text'].includes(content?.content_type) && Array.isArray(content.parts)){
      const text=content.parts.filter(p=>typeof p==='string').join('\n')
      const message=m.id || key
      if(valid(message,256) && valid(text,65536)){
        items.push({title,conversation,message,role,text,created:Number.isFinite(m.create_time)?m.create_time:null})
      }else skipped++
    }else if(m)skipped++
    key=node.parent
  }
  if(items.length)return {title,items:items.reverse(),skipped}
}

export async function preview(file,signal){
  if(!file.size || file.size>1024**3)throw Error('Choose a file up to 1 GiB.')
  const chats=[]
  let total=0, skipped=0, messages=0
  function parse(bytes){
    let data
    try{data=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes))}
    catch{invalid()}
    if(!Array.isArray(data))invalid()
    for(const raw of data){
      const chat=conversation(raw)
      if(!chat){skipped++;continue}
      messages+=chat.items.length
      if(messages>100000 || chats.length>=10000)throw Error('Too many conversations or messages. Choose a smaller JSON file.')
      chats.push(chat)
    }
  }
  if(/\.json$/i.test(file.name)){
    if(file.size>limit)throw Error('Conversation JSON exceeds 64 MiB.')
    parse(await file.arrayBuffer())
  }else if(/\.zip$/i.test(file.name)){
    const zip=new ZipReader(new BlobReader(file),{useWebWorkers:false})
    try{
      let count=0
      for await(const entry of zip.getEntriesGenerator()){
        if(++count>50000)invalid()
        if(!/^(?:[^/\\:]+\/)*conversations(?:[-_]\d+)?\.json$/i.test(entry.filename) ||
          entry.filename.split('/').some(s=>s==='.'||s==='..'))continue
        if(entry.encrypted || entry.uncompressedSize>limit-total)throw Error('Encrypted or oversized conversation JSON. Choose an extracted JSON under 64 MiB.')
        const chunks=[]
        await entry.getData(new WritableStream({write(chunk){
          total+=chunk.byteLength
          if(total>limit)invalid()
          chunks.push(chunk)
        }}),{signal,checkSignature:true,useWebWorkers:false})
        parse(await new Blob(chunks).arrayBuffer())
      }
    }finally{await zip.close()}
  }else invalid()
  if(!chats.length)throw Error('No supported conversations. Choose a ChatGPT ZIP or conversations JSON with visible text.')
  return {chats,skipped}
}
