<script>
  import {onMount,tick} from 'svelte'
  import Library from './Library.svelte'
  import Sky from './Sky.svelte'
  import Observatory from './Observatory.svelte'
  import Dashboards from './Dashboards.svelte'
  const views={home:'Observatory',chat:'Bernard',inbox:'Inbox',systems:'Systems'}
  const motion=matchMedia('(prefers-reduced-motion: reduce)')
  let page='home',pending=null,counter=0,settings,picker,paused=false,plain=false,gaming=false,reduced=motion.matches
  const drafts=new Map()
  $: blocked=busy||!!pending
  function navigate(next,scope=galaxy){
    if(blocked)return
    if(scope!==galaxy){
      drafts.set(galaxy,draft)
      select(scope)
    }
    if(next!=='demo')gaming=false
    page=next
    window.scrollTo(0,0)
    if(next==='chat')tick().then(focusChat)
  }
  function focusChat(){
    if(composer && scroll){composer.focus();scroll.scrollTop=scroll.scrollHeight}
  }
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
    navigate('chat')
  }
  function select(next) {
    galaxy=next
    busy=true
    draft=drafts.get(next)||''
    rows=[]
    epoch=0
    error=''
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
    if(m.op==='denied'||m.op==='busy') {error='Request rejected. Restart AARVAK to refresh your session.';return}
    if(m.op==='history' && m.galaxy===galaxy) {
      const height=scroll?.scrollHeight||0
      epoch=m.epoch
      more=m.rows.length===24
      rows=m.older?[...m.rows,...rows]:m.rows
      active=''
      busy=false
      partial=''
      await tick()
      if(!scroll)return
      if(m.older){ scroll.scrollTop=scroll.scrollHeight-height; return }
      composer.focus()
    } else if(m.op==='delta' && m.id===active) partial+=m.text
    else return
    await tick()
    if(scroll)scroll.scrollTop=scroll.scrollHeight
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
    tick().then(focusChat)
  }
  onMount(()=>{
    const changed=()=>reduced=motion.matches
    motion.addEventListener("change",changed)
    let mounted=true
    const stream=new Channel()
    stream.onmessage=m=>{if(mounted)receive(m)}
    invoke('connect',{stream}).then(()=>{if(mounted)select('personal')}).catch(()=>receive({op:'error'}))
    return ()=>{mounted=false;motion.removeEventListener('change',changed)}
  })
</script>
<Sky {page} index={Object.keys(names).indexOf(galaxy)} paused={paused||gaming} plain={plain||gaming}/>
<header class="top">
  <button class="brand" disabled={blocked} onclick={()=>navigate('home')}>
    <svg viewBox="0 0 40 40" aria-hidden="true"><path fill="currentColor" d="M20 1 37 35 20 25 3 35 20 1ZM20 12 13 25 20 21 27 25Z" fill-rule="evenodd"/><path fill="#c6e8b6" d="m20 28 4 5-4 5z"/></svg>
    AARVAK
  </button>
  <nav aria-label="Main">
    {#each Object.entries(views) as [id,title]}
      <button disabled={blocked} data-page={id} aria-current={page===id?'page':undefined} onclick={()=>navigate(id)}>{title}</button>
    {/each}
  </nav>
  <div class="tools">
    <button class="scope" disabled={blocked} onclick={()=>picker.showModal()}><span class="landscape" aria-hidden="true"></span>{names[galaxy]} ⌄</button>
    <button class="round" aria-label="Appearance and account" onclick={()=>settings.showModal()}>•••</button>
  </div>
</header>
<dialog bind:this={settings} aria-label="Appearance and account">
  <form method="dialog"><button class="round" aria-label="Close">×</button></form>
  <h2>Local only</h2>
  <button disabled={reduced || plain || gaming} onclick={()=>paused=!paused}>{reduced?'Reduced motion':paused?'Resume motion':'Pause motion'}</button>
  <button disabled={gaming} onclick={()=>plain=!plain}>{plain?'Show artwork':'Hide artwork'}</button>
  <button data-signout onclick={logout}>Sign out</button>
</dialog>
<dialog bind:this={picker} aria-label="Switch Galaxy">
  <form method="dialog"><button class="round" aria-label="Close">×</button></form>
  <h2>Switch Galaxy</h2>
  {#each Object.entries(names) as [key,name]}
    <button disabled={blocked} data-switch={key} onclick={()=>{picker.close();navigate('galaxy',key)}}>{name}</button>
  {/each}
</dialog>
{#if error}<p class="notice" role="alert">{error}</p>{/if}
{#if page==='home'||page==='galaxy'}
  <Observatory {names} {galaxy} {navigate} busy={blocked} local={page==='galaxy'}/>
{:else if page==='systems'}
  <main class="work">
    <small>Local only</small><h1>Systems</h1>
    <div class="systems">
      <button onclick={()=>navigate('memory')}>Memory Manager</button>
      <button onclick={()=>settings.showModal()}>Appearance and account</button>
      <button onclick={()=>navigate('demo')}>Dashboard demo · Synthetic data</button>
    </div>
  </main>
{:else if page==='demo'}
  <Dashboards {gaming} toggle={()=>gaming=!gaming}/>
{:else if page==='inbox'}
  <main class="work"><h1>The Dispatch</h1><article>
    <h2>Inbox disconnected</h2><p>This build has no live notification or approval feed.</p>
  </article></main>
{:else}
<div class="workspace">
  <aside>
    <div class="landscape" aria-hidden="true"></div>
    <small>Local only</small><h2>{names[galaxy]}</h2>
    <button disabled={blocked} aria-pressed={page==='chat'} onclick={()=>navigate('chat')}>Chat</button>
    <button disabled={blocked} aria-pressed={page==='memory'} onclick={()=>navigate('memory')}>Memory Manager</button>
    <button onclick={logout}>Sign out</button>
  </aside>
{#if page==='memory'}
  <Library {request} {useMemory} hasDraft={!!draft.trim()} name={names[galaxy]} />
{:else}
<main class="conversation">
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

</div>
{/if}
