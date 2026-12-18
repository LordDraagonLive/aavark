<script>
  import {onMount} from 'svelte'
  import Import from './Import.svelte'
  export let name
  export let request
  export let useMemory
  export let hasDraft
  let kind='memory', rows=[], historyId='', draft='', edit=null, mode='list'
  let busy=false, note='', error='', query='', cursor=null, filter='', panel
  const bytes=text=>new TextEncoder().encode(text).length
  const randomId=()=>Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('')

  async function load(more=false){
    error=''
    busy=true
    if(!more){rows=[];cursor=null;filter=query;panel.scrollTop=0}
    try{
      const result=await request({action:historyId?'versions':'list',kind,id:historyId,query:filter,before:more?cursor:null})
      rows=more?[...rows,...result.items]:result.items
      cursor=result.before
    }catch(e){error=e.message}
    finally{busy=false}
  }
  function show(next,history='',message=''){
    mode='list'
    kind=next
    historyId=history
    edit=null
    draft=query=''
    note=message
    return load()
  }
  function compose(item=null,promote=false){
    draft=item?.text || ''
    edit=promote?{id:randomId(),version:0,origin:item.id,source:item.source}:item||{id:randomId(),version:0}
    mode='edit'
    note=error=''
    panel.scrollTop=0
  }
  async function save(){
    if(!draft.trim()||busy||bytes(draft)>4096)return
    busy=true
    error=''
    try{
      const response=await request({kind:'memory',action:'save',id:edit.id,version:edit.version,text:draft,origin:edit.origin})
      await show('memory','', 'Saved in '+name+' - Version '+response.version)
    }catch(e){error=e.message}
    finally{busy=false}
  }
  onMount(()=>{void load()})
</script>

<main class="library">
  <header><div><strong>{name}</strong><h1>Memory Manager</h1></div>
    <button disabled={busy} class="primary" onclick={()=>{mode='import';error=note='';panel.scrollTop=0}}>Import ChatGPT</button>
  </header>
  <section bind:this={panel}>
    {#if mode==='import'}
      <Import {name} {request} close={(msg)=>show('archive','',msg)}/>
    {:else if mode==='edit'}
      <h2>{edit.version?'Edit memory':'New memory'}</h2>
      <p class="hint">Saved only in {name}. Changes preserve previous versions.</p>
      {#if edit.source}<p class="source">{edit.source}</p>{/if}
      <textarea aria-label="Memory text" placeholder="What should Bernard remember in this Galaxy?" bind:value={draft}></textarea>
      <span>{bytes(draft)} / 4096 bytes</span>
      {#if bytes(draft)>4096}<p role="alert">Shorten the text before saving.</p>{/if}
      <div class="bar">
        <button class="primary" disabled={busy||!draft.trim()||bytes(draft)>4096} onclick={save}>Save memory</button>
        <button disabled={busy} onclick={()=>show(kind)}>Cancel</button>
      </div>
    {:else}
      <div class="bar">
        <button disabled={busy} aria-pressed={kind==='memory'} onclick={()=>show('memory')}>Memories</button>
        <button disabled={busy} aria-pressed={kind==='archive'} onclick={()=>show('archive')}>ChatGPT archive</button>
        {#if historyId}<button disabled={busy} onclick={()=>show(kind)}>Back to list</button>
        {:else if kind==='memory'}<button class="primary" disabled={busy} onclick={()=>compose()}>New memory</button>{/if}
      </div>
      {#if historyId}
        <h2>{kind==='archive'?'Source message':'Version history'}</h2>
      {:else}
        <p class="hint">{kind==='memory'?'Saved in this Galaxy. Use in chat copies text into the composer for your review.':'Review selected messages and turn useful details into editable memories.'}</p>
        <form class="bar" onsubmit={e=>{e.preventDefault();if(!busy){note='';load()}}}>
          <input type="search" aria-label="Search" placeholder="Search text or source in this Galaxy" bind:value={query} maxlength="120"/>
          <button disabled={busy}>Search</button>
          {#if filter}<button type="button" disabled={busy} onclick={()=>show(kind)}>Clear</button>{/if}
        </form>
      {/if}
      {#if note}<p role="status">{note}</p>{/if}
      {#each rows as item}
        <div class="card">
          <div class="source">{item.source}</div>
          <p class="text">{item.text}</p>
          <span>{new Date(item.date).toLocaleString()} - Version {item.version}</span>
          {#if !historyId}
            <div class="bar">
              {#if kind==='memory'}
                <button disabled={busy||hasDraft} title={hasDraft?'Finish your draft in Chat first.':'Copy to the chat composer'} onclick={()=>useMemory(item.text)}>Use in chat</button>
                <button disabled={busy} onclick={()=>compose(item)}>Edit</button>
                <button disabled={busy} onclick={()=>show(kind,item.id)}>Versions</button>
                {#if item.origin}<button disabled={busy} onclick={()=>show('archive',item.origin)}>Open source</button>{/if}
              {:else}
                <button disabled={busy} onclick={()=>compose(item,true)}>Make memory</button>
              {/if}
            </div>
          {/if}
        </div>
      {/each}
      {#if busy}<p>Loading...</p>
      {:else if !rows.length && !error}
        <div class="empty">{filter?'No matches.':historyId?'Source unavailable.':kind==='memory'?'No memories saved in '+name+'.':'No imported messages in '+name+'.'}</div>
      {/if}
      {#if cursor}<button disabled={busy} onclick={()=>load(true)}>Show more</button>{/if}
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </section>
</main>
