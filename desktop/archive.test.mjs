import assert from 'node:assert/strict'
import {writeFileSync} from 'node:fs'
import {ZipWriter,BlobWriter,TextReader} from '@zip.js/zip.js/lib/zip-native.js'
import {preview} from './archive.mjs'

const node=(parent,role,text,extra={})=>({parent,message:{author:{role},content:{content_type:'text',parts:[text]},...extra}})
const chat={id:'example',title:'Test',current_node:'final',mapping:{
  root:{parent:null,message:null},
  q:node('root','user','Choose'),
  branch:node('q','assistant','Discarded'),
  internal:node('q','assistant','hidden',{metadata:{is_visually_hidden_from_conversation:true}}),
  tool:node('internal','tool','result'),
  final:node('tool','assistant','<img src=x>',{channel:'final'})
}}
const cycle={...chat,current_node:'bad',mapping:{bad:node('bad','user','loop')}}
const raw=JSON.stringify([chat,cycle])
const zip=new ZipWriter(new BlobWriter(),{useWebWorkers:false})
for(const name of ['unrelated.json','export/conversations-000.json']){
  await zip.add(name,new TextReader(name==='unrelated.json'?'ignore':raw))
}
for(const file of [new File([raw],'conversations.json'),new File([await zip.close()],'export.zip')]){
  const {chats,skipped}=await preview(file)
  assert.equal(skipped,1)
  assert.equal(chats.length,1)
  assert.deepEqual(chats[0].items.map(x=>x.text),['Choose','<img src=x>'])
  assert.equal(chats[0].skipped,2)
}
for(const bad of ['{','[]','null','[{}]'])await assert.rejects(preview(new File([bad],'conversations.json')))
await assert.rejects(preview(new File(['corrupt'],'export.zip')))
await assert.rejects(preview({name:'large.json',size:64*1024*1024+1}))
console.log('PASS local ZIP and JSON, split name, selected branch, escaped text input, hidden and tool filtering, cycles, malformed and oversized files')

if(process.argv.includes('--desktop-fixture')){
  const sample={id:'example',title:'Sample',current_node:'two',mapping:{
    one:node(null,'user','Do not import'),two:node('one','user','<b>Selected</b>')
  }}
  const fixture=new ZipWriter(new BlobWriter(),{useWebWorkers:false})
  await fixture.add('conversations.json',new TextReader(JSON.stringify([sample])),{level:6})
  writeFileSync('target/synthetic.zip',new Uint8Array(await (await fixture.close()).arrayBuffer()))
}
