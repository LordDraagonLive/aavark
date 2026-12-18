<script>
  import {onMount,tick} from 'svelte'
  import Library from './Library.svelte'
  let managing=false, pending=null, counter=0
  function request(args){
    if(pending || busy)return Promise.reject(Error('Please wait until the current operation finishes.'))
    const request=++counter
    return new Promise((resolve,reject)=>{
      pending={request,resolve,reject}
      invoke('chat',{frame:{...args,op:'library',galaxy,epoch,request}}).catch(()=>{
        if(pending?.request===request){
          pending=null
          reject(Error('Request failed. Check your session and the selection size.'))
        }
      })
    })
  }
  // Only two inline styles. Keep HTML and links inert, including during streaming.
  function parts(text) {
    return text.split(/(\*\*[^*\n]+\*\*|`[^`\n]+`)/g)
  }
  const names={personal:'Personal',helagen:'HelaGen',osusala:'Adhikari Osusala',development:'AARVAK Development'}
  export let logout
  export let lock
  const {invoke,Channel}=window.__TAURI__.core
  let galaxy='personal', epoch=0, rows=[], draft='', active='', partial='', busy=true
  let scroll, composer, more=false, error='', stopped=false
  function post(op,extra={}) {
    invoke('chat',{frame:{op,galaxy,epoch,...extra}}).catch(()=>receive({op:'error'}))
  }
  function useMemory(text){
    if(draft.trim())return
    draft=text
    managing=false
    tick().then(()=>{composer.focus();scroll.scrollTop=scroll.scrollHeight})
  }
  function select(next) {
    managing=false
    galaxy=next
    busy=true
    draft=''
    rows=[]
    more=false
    post('select')
  }
  async function receive(m) {
    if(m.op==='library'){
      if(pending && m.request===pending.request && m.galaxy===galaxy && m.epoch===epoch){
        const task=pending
        pending=null
        if(m.result.error)task.reject(Error(m.result.error))
        else task.resolve(m.result)
      }
      return
    }
    if(pending && ['error','locked','denied','busy'].includes(m.op)){
      pending.reject(Error('Session changed. Reopen the Memory Manager.'))
      pending=null
    }
    if(m.op==='locked'){lock();return}
    if(m.op==='error') {
      error='Could not open local chat. Close other AARVAK windows and restart the app.'
      active=''
      busy=true
      return
    }
    if(m.op==='denied') {error='Message rejected. Reopen chat to refresh your session.'; return}
    if(m.op==='history' && m.galaxy===galaxy) {
      const height=scroll.scrollHeight
      epoch=m.epoch
      more=m.rows.length===24
      rows=m.older?[...m.rows,...rows]:m.rows
      active=''
      busy=false
      partial=''
      await tick()
      if(m.older){ scroll.scrollTop=scroll.scrollHeight-height; return }
      composer.focus()
    } else if(m.op==='delta' && m.id===active) partial+=m.text
    else return
    await tick()
    scroll.scrollTop=scroll.scrollHeight
  }
  function send(){
    if(busy || !draft.trim())return
    if(new TextEncoder().encode(draft).length>4096){error='Shorten your message to 4,096 UTF-8 bytes.';return}
    error=''
    stopped=false
    busy=true
    active=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('')
    rows=[...rows,{id:active,text:draft,state:'pending'}]
    post('send',{id:active,text:draft})
    draft=''
    tick().then(()=>scroll.scrollTop=scroll.scrollHeight)
  }
  onMount(()=>{
    let mounted=true
    const stream=new Channel()
    stream.onmessage=m=>{if(mounted)receive(m)}
    invoke('connect',{stream}).then(()=>{if(mounted)select('personal')}).catch(()=>receive({op:'error'}))
    return ()=>{mounted=false}
  })
</script>
<aside>
  <strong>A A R V A K</strong>
  <small>GALAXIES</small>
  {#each Object.entries(names) as [key,name]}
    <button disabled={busy||!!pending} aria-pressed={galaxy===key} onclick={()=>select(key)}>{name}</button>
  {/each}
  <small>WORKSPACE</small>
  <button disabled={busy||!!pending} aria-pressed={!managing} onclick={()=>{managing=false;tick().then(()=>{scroll.scrollTop=scroll.scrollHeight;composer.focus()})}}>Chat</button>
  <button disabled={busy||!!pending} aria-pressed={managing} onclick={()=>managing=true}>Memory Manager</button>
  <div class="local">&#9679; &nbsp; Local only</div>
  <button onclick={logout}>Sign out</button>
</aside>
{#if managing}
  <Library {request} {useMemory} hasDraft={!!draft.trim()} name={names[galaxy]} />
{:else}
<main>
  <header><b>{names[galaxy]}</b><span>Bernard &nbsp; / &nbsp; Qwen 3.5 &middot; 9B</span></header>
  <section bind:this={scroll}>
    {#if more}<button disabled={busy} onclick={()=>{busy=true;post('older',{before:rows[0].seq})}}>Earlier messages</button>{/if}
    {#if !rows.length}
      <article><strong>BERNARD</strong>
        <h1>{busy?'Opening local history...':'How can I help, sir?'}</h1>
        Each Galaxy keeps a separate conversation on this PC.
      </article>
    {/if}
    {#each rows as row}
      <p class="user">{row.text}</p>
      <strong>BERNARD</strong>
      {#if row.reply}
        <p>{#each parts(row.reply) as part,i}{#if i%2===0}{part}{:else if part.startsWith('**')}<b>{part.slice(2,-2)}</b>{:else}<code>{part.slice(1,-1)}</code>{/if}{/each}</p>
      {:else if row.state==='pending'}
        <p>{partial || 'Thinking...'}</p>
      {:else}
        <p>{row.state==='failed' ? 'No local reply. Check that Ollama is running and the selected model is installed.' : row.state}</p>
      {/if}
    {/each}
  </section>
  <footer>
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="box">
      <textarea aria-label="Message Bernard" bind:this={composer} bind:value={draft} disabled={busy}
        placeholder="Message Bernard..." onkeydown={e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();send()}}}></textarea>
      {#if active}
        <button disabled={stopped} onclick={()=>{stopped=true;post('cancel',{id:active})}}>Stop</button>
      {:else}
        <button disabled={busy||!draft.trim()} onclick={send}>Send</button>
      {/if}
    </div>
    <span>Enter to send &middot; Shift + Enter for a new line &middot; Local chat &middot; Manage saved information in Memory Manager</span>
  </footer>
</main>
{/if}
