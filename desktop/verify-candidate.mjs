// Trusted verifier embedded in the Rust worker. Candidate text is data only.
import {compile} from 'svelte/compiler'
import {SourceTextModule} from 'node:vm'
import {createInterface} from 'node:readline'
for(const cap of ['net','child','worker','fs.write','addons','ffi']){
  if(process.permission.has(cap))throw Error('unexpected permission')
}
const lines=createInterface({input:process.stdin})
const files=JSON.parse((await lines[Symbol.asyncIterator]().next()).value)
let current='',compiled=0,asserted=0
try {
  for(const [file,source] of Object.entries(files)){
    current=file
    if(file.endsWith('.svelte')){
      const {js,warnings}=compile(source,{filename:file})
      if(warnings.length)throw Error('compiler warning')
      new SourceTextModule(js.code)
      compiled++
    }else if(file.endsWith('.mjs')){
      new SourceTextModule(source)
      compiled++
    }else if(file==='desktop/foundry.check.json'){
      const check=JSON.parse(source)
      if(check.component!=='desktop/Foundry.svelte'||typeof check.contains!=='string'||
        !check.contains.trim()||!files[check.component]?.includes(check.contains))throw Error('assertion')
      asserted++
    }
  }
  console.log(JSON.stringify({ok:true,compiled,asserted,warnings:0}))
}catch(e){
  console.log(JSON.stringify({ok:false,file:current,line:e.start?.line||0,
    warnings:0,reason:e.message==='assertion'?'Expected text absent':'Compile or syntax check failed'}))
}
