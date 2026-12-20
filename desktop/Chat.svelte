<script>
  import {onMount,tick} from 'svelte'
  import Foundry from './Foundry.svelte'
  import Library from './Library.svelte'
  import Sky from './Sky.svelte'
  import Observatory from './Observatory.svelte'
  import Dashboards from './Dashboards.svelte'
  const views={home:'Observatory',chat:'Bernard',inbox:'Inbox',systems:'Systems'}
  const motion=matchMedia('(prefers-reduced-motion: reduce)')
  let page='home',pending=null,counter=0,settings,picker,paused=false,plain=false,gaming=false,reduced=motion.matches
  import {providers, routeOf, accessRequest, permits} from './chat-routing.mjs'
  const drafts=new Map(), levels=new Map()
  $: route=routeOf(selected)
  $: cloud=route!=='ollama'
  $: account=cloud?(providers[route]||'Disabled account · select another model'):'Local · Ollama'
  $: canSubmit=!!accessRequest(draft)||permits(route,classification)
  let notice=''
  let classification='public'
  let routerStatus=''
  let modelDialog,catalog={},selected,choices=[],checking=false,modelError=''
  $: blocked=busy||!!pending||checking
  function refreshModels(model){
    checking=true
    modelError=''
    if(model)post('choose',{model})
    else post('models')
  }
  function openModels(){
    choices=[]
    modelDialog.showModal()
    refreshModels()
  }
  function current(item){
    return item.name===selected?.name && item.digest===selected?.digest
  }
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
      pending={request,resolve,reject,resuming:args.kind==='foundry'&&args.action==='resumeTask'?args.taskId:null}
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
    classification='internal'
    draft=text
    navigate('chat')
  }
  function select(next) {
    if(epoch)levels.set(galaxy,classification)
    classification=levels.get(next)||'public'
    notice=''
    galaxy=next
    busy=true
    draft=drafts.get(next)||''
    rows=[]
    selected=null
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
        const stale=task.resuming && m.result.task?.id===task.resuming && m.result.task.status==='stale'
        if(m.result.error&&!stale)task.reject(Error(m.result.error))
        else task.resolve(m.result)
      }
      return
    }
    if(pending && ['error','locked','denied','busy'].includes(m.op)){
      pending.reject(Error('Session changed. Reopen the Memory Manager.'))
      pending=null
    }
    if(m.op==='models' && m.galaxy===galaxy && m.epoch===epoch){
      catalog=m.catalog||{}
      routerStatus=m.router_status||''
      choices=m.items
      selected=m.selected
      checking=false
      modelError=m.error||''
      if(m.saved)modelDialog.close()
      return
    }
    if(['error','locked','busy','denied'].includes(m.op)){
      checking=false
      modelDialog?.close()
    }
    if(m.op==='locked'){lock();return}
    if(m.op==='error') {
      error='Could not open local chat. Close other AARVAK windows and restart the app.'
      active=''
      busy=true
      return
    }
    if(m.op==='denied'||m.op==='busy') {
      if(active && m.op==='denied'){
        draft=rows.find(row=>row.id===active)?.text||draft
        rows=rows.filter(row=>row.id!==active)
        active='';busy=false;partial=''
      }
      error='Request declined. Check the access level and refresh the model list.'
      return
    }
    if(m.op==='cloud_error' && m.id===active){error=m.message;return}
    if(m.op==='history' && m.galaxy===galaxy) {
      const height=scroll?.scrollHeight||0
      selected=m.selected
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
    if(blocked || !draft.trim())return
    const change=accessRequest(draft)
    if(change){
      classification=change
      notice='Bernard · '+names[galaxy]+' access set to '+change+' for this session. Command handled locally.'
      draft=''
      return
    }
    if(!selected || !canSubmit)return
    notice=''
    if(new TextEncoder().encode(draft).length>4096){error='Shorten your message to 4,096 UTF-8 bytes.';return}
    error=''
    stopped=false
    busy=true
    active=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('')
    rows=[...rows,{id:active,text:draft,model:cloud?route+' / '+selected.name:selected.name,state:'pending'}]
    post('send',{id:active,text:draft,model:selected,classification,route})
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
<dialog class="models" bind:this={modelDialog} aria-label="Switch model">
  <form method="dialog"><button class="round" aria-label="Close">&times;</button></form>
  <h2>Switch model</h2>
  <p>Saved for {names[galaxy]}. Your history stays here.</p>
  <h3>Local &middot; Ollama</h3>
  <div aria-live="polite">
    {#if checking}Checking local models...
    {:else if modelError}{modelError}
    {:else if !choices.length}No local models found.
    {:else if !cloud && !choices.some(item=>item.name===selected?.name && item.digest===selected?.digest)}The saved model is missing or has changed. Choose a model to continue.{/if}
  </div>
  {#each choices as item}
    <button class="choice" disabled={checking} aria-pressed={current(item)} onclick={()=>refreshModels(item)}>{item.name}{current(item)?'  (selected)':''}</button>
  {/each}
  <button disabled={checking} onclick={()=>refreshModels()}>Refresh models</button>
  {#if routerStatus}<p>FreeLLMAPI: {routerStatus}</p>{/if}
  <h3>Cloud · usage may be billed</h3>
  <p>Only your new Public message is sent. No previous turns, memories or files. FreeLLMAPI can switch providers within its active chain. AARVAK never buys credits.</p>
  <p>Pi lists cached models. Sign in to the provider in Pi before use. The selected route does not guarantee plan coverage.</p>
  {#each Object.entries(providers) as [provider,label]}
    <details open={route===provider}>
      <summary>{label} ({catalog[provider]?.length||0})</summary>
      {#each catalog[provider]||[] as id}
        {@const item={name:id,digest:'pi:'+provider}}
        <button class="choice" disabled={checking} aria-pressed={current(item)} onclick={()=>refreshModels(item)}>{id}{current(item)?' (selected)':''}</button>
      {:else}<p>No cached models</p>{/each}
    </details>
  {/each}
  <h3>Chat access</h3>
  <p>Every Galaxy starts Public. Set access for this session in chat or type /access internal. Internal and Confidential require Ollama. Restricted blocks inference. Never enter credentials.</p>
</dialog>
<dialog bind:this={settings} aria-label="Appearance and account">
  <form method="dialog"><button class="round" aria-label="Close">×</button></form>
  <h2>Appearance and account</h2>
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
    <small>{account}</small><h1>Systems</h1>
    <div class="systems">
      <button disabled={blocked} onclick={openModels}>Models, privacy and spending</button>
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
    <small>{account}</small><h2>{names[galaxy]}</h2>
    <button disabled={blocked} aria-pressed={page==='chat'} onclick={()=>navigate('chat')}>Chat</button>
    <button disabled={blocked} aria-pressed={page==='memory'} onclick={()=>navigate('memory')}>Memory Manager</button>
    {#if galaxy==='development'}<button disabled={blocked} aria-pressed={page==='foundry'} onclick={()=>navigate('foundry')}>The Foundry</button>{/if}
    <button disabled={blocked} onclick={openModels}>Models and privacy</button>
    <button onclick={logout}>Sign out</button>
  </aside>
{#if page==='foundry' && galaxy==='development'}
  <div>
    {#if cloud}<p role="status">Select Ollama for Foundry development requests. Source stays local.</p>{/if}
    <Foundry {request} {blocked} selected={cloud?null:selected}/>
  </div>
{:else if page==='memory'}
  <Library {request} {useMemory} hasDraft={!!draft.trim()} name={names[galaxy]} />
{:else}
<main class="conversation">
  <header><b>{names[galaxy]}</b><button class="model-picker" aria-label="Switch model" aria-haspopup="dialog" disabled={blocked||!selected} onclick={openModels}>{account} · {selected?.name||'Choose model'} &nbsp; &or;</button></header>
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
      <strong>BERNARD {#if row.model}&middot; {row.model}{/if}</strong>
      {#if row.reply}
        <p>{#each parts(row.reply) as part,i}{#if i%2===0}{part}{:else if part.startsWith('**')}<b>{part.slice(2,-2)}</b>{:else}<code>{part.slice(1,-1)}</code>{/if}{/each}</p>
      {:else if row.state==='pending'}
        <p>{partial || 'Thinking...'}</p>
      {:else}
        <p>{row.state==='failed' ? (row.model?.startsWith('freellmapi / ')?'FreeLLMAPI could not complete this reply. Check the active chain and provider limits.':row.model?.includes(' / ')?'Cloud reply unavailable. Check the Pi login, provider access and model. No fallback was used.':'No local reply. Check that Ollama is running and the selected model is installed.') : row.state}</p>
      {/if}
    {/each}
  </section>
  <footer>
    {#if notice}<span role="status">{notice}</span>{/if}
    <label class="classification">Data
      <select disabled={blocked} bind:value={classification} onchange={()=>notice=''}>
        <option value="public">Public</option>
        <option value="internal">Internal</option>
        <option value="confidential">Confidential</option>
        <option value="restricted">Restricted</option>
      </select>
      {classification==='restricted'?'Blocked · no inference':cloud?(classification==='public'?'Cloud · this message only · charges possible':'Select Ollama for private chat'):'Local only'}
    </label>
    <div class="box">
      <textarea aria-label="Message Bernard" bind:this={composer} bind:value={draft} disabled={busy}
        placeholder="Message Bernard..." onkeydown={e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();send()}}}></textarea>
      {#if active}
        <button disabled={stopped} onclick={()=>{stopped=true;post('cancel',{id:active})}}>Stop</button>
      {:else}
        <button disabled={blocked||!selected||!draft.trim()||!canSubmit} onclick={send}>Send</button>
      {/if}
    </div>
    <span>Enter to send &middot; Shift + Enter for a new line &middot; /access internal to change privacy locally</span>
  </footer>
</main>
{/if}

</div>
{/if}
