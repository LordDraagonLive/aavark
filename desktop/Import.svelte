<script>
  import {onDestroy} from 'svelte'
  import {preview,size} from './archive.mjs'
  export let name
  export let request
  export let close
  let chats=[],skipped=0,filter='',focus=null,chosen=[],error='',reading=false,saving=false,review=false
  let controller=new AbortController()
  let shown=40, visible=40
  $: found=chats.filter(c=>c.title.toLowerCase().includes(filter.trim().toLowerCase()))
  $: bytes=size(JSON.stringify(chosen))
  $: tooLarge=bytes>900000||chosen.length>200
  onDestroy(()=>controller.abort())
  async function read(event){
    const file=event.currentTarget.files?.[0]
    if(!file)return
    reading=true
    chats=chosen=[]
    focus=null
    filter=error=''
    try{
      const result=await preview(file,controller.signal)
      chats=result.chats
      skipped=result.skipped
    }catch(e){error=e.message?.length<120 && /^(Invalid|Choose|No supported|Too many|Conversation JSON|Encrypted)/.test(e.message)?e.message:'Cannot open this export. Check the file and try again.'}
    finally{reading=false}
  }
  function toggle(item){
    chosen=chosen.includes(item)?chosen.filter(m=>m!==item):[...chosen,item]
  }
  function toggleChat(){
    const set=new Set(chosen)
    const remove=focus.items.every(m=>set.has(m))
    for(const m of focus.items)remove?set.delete(m):set.add(m)
    chosen=[...set]
  }
  async function save(){
    if(!chosen.length||saving||tooLarge)return
    error=''
    saving=true
    try{
      const r=await request({action:'import',kind:'archive',items:chosen})
      close('Imported '+r.added+' messages into '+name+'. Skipped '+r.duplicates+' duplicates.')
    }catch(e){error=e.message}
    finally{saving=false}
  }
</script>

<h2>{review?'Confirm selection':'Import from ChatGPT'}</h2>
<p class="hint">Destination: {name} / ChatGPT archive. Only checked text is saved. Your source file stays unchanged. Saved messages cannot yet be deleted in this build.</p>
{#if !review}
  <label class="hint">Choose an export ZIP or conversations JSON
    <input disabled={reading} type="file" accept=".json,.zip" onchange={read}/>
  </label>
  <p class="hint">Local preview of the active branch. Attachments, tools and hidden messages are excluded. Up to 64 MiB of conversation JSON.</p>
{/if}
<div class="bar pick">
  <button disabled={saving} onclick={()=>review?review=false:close('')}>{review?'Back':'Cancel'}</button>
  {#if chosen.length}<button disabled={saving} onclick={()=>{chosen=[];review=false}}>Clear selection</button>{/if}
  <button class="primary" disabled={!chosen.length||tooLarge||saving||reading}
    onclick={()=>review?save():review=true}>{saving?'Saving...':review?'Import into '+name:'Review selection'} ({chosen.length})</button>
</div>
{#if tooLarge}<p role="alert">Select a smaller batch of up to 200 messages and 900,000 bytes. Current size: {bytes} bytes.</p>{/if}
{#if error}<p role="alert">{error}</p>{/if}
{#if reading}
  <p>Reading local export...</p>
{:else if review || focus}
  {#if !review}
    <div class="bar">
      <button onclick={()=>focus=null}>All conversations</button>
      <button onclick={toggleChat}>{focus.items.every(m=>chosen.includes(m))?'Deselect':'Select'} this conversation ({focus.items.length})</button>
    </div>
    <h3>{focus.title}</h3>
    {#if focus.skipped}<p class="hint">{focus.skipped} hidden, unsupported or oversized messages skipped.</p>{/if}
  {/if}
  {#each (review?chosen:focus.items.slice(0,visible)) as item}
    <div class="card">
      <label class="source">
        <input type="checkbox" checked={chosen.includes(item)} disabled={saving} onchange={()=>{toggle(item);if(!chosen.length)review=false}}/>
        {item.title} / {item.role}
      </label>
      <p class="text">{item.text}</p>
    </div>
  {/each}
  {#if !review && focus.items.length>visible}<button onclick={()=>visible+=40}>Show more messages</button>{/if}
{:else if chats.length}
  <p class="hint">{chats.length} conversations available. {skipped} unsupported or empty conversations skipped.</p>
  <input type="search" aria-label="Filter conversations" placeholder="Find a conversation by title" bind:value={filter}/>
  {#each found.slice(0,shown) as chat}
    <button class="conversation" onclick={()=>{focus=chat;visible=40}}>{chat.title} <span>{chat.items.length} messages</span></button>
  {/each}
  {#if found.length>shown}<button onclick={()=>shown+=40}>Show more conversations</button>{/if}
{/if}
