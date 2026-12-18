<script>
  import {trial} from './trial.mjs'
  export let gaming
  export let toggle
  const tabs=['The Foundry','TARDIS','The Engine Room','The Hall of Trials']
  let scope='garden',session=trial(scope),tab=0,selected=null,graph=false,query=''
  $: report=session.report(scope)
  $: graphical=graph && !gaming
  function reset(next){
    session.revoke()
    selected=null
    scope=next
    query=''
    session=trial(next)
  }
  function revoke(){
    session.revoke()
    session=session
    selected=null
    query=''
  }
</script>
<main class="work demo">
  <small>Isolated demo / Synthetic records only</small>
  <div class="bar">
    <label>Test Galaxy
      <select value={scope} onchange={e=>reset(e.target.value)}>
        <option value="garden">Garden</option>
        <option value="studio">Studio</option>
      </select>
    </label>
    <button onclick={toggle} aria-pressed={gaming}>Gaming Profile · {gaming?'On':'Off'}</button>
    {#if report}<button onclick={revoke}>Revoke test access</button>{/if}
  </div>
  {#if report}
    <div class="bar">
      {#each tabs as name,i}
        <button aria-pressed={tab===i} onclick={()=>{tab=i;selected=null}}>{name}</button>
      {/each}
    </div>
    <article>
      <small>{report.nodes[0].label}</small>
      <h2>{tabs[tab]}</h2>
      {#if tab===0}
        <p>Isolated branch · demo/{scope} · Revision 2</p>
        <details open><summary>Heading change</summary><p>− Draft</p><p>+ {report.nodes[0].label}</p></details>
        <button onclick={()=>{tab=3;selected=null}}>Inspect checks</button>
      {:else if tab===1}
        <input type="search" aria-label="Search history" placeholder="Search history" bind:value={query}/>
        {#each report.nodes.filter(n=>(n.label+' '+n.detail).toLowerCase().includes(query.trim().toLowerCase())) as event,i}
          <details><summary>{event.type} · {event.label}</summary><p>{event.detail}</p></details>
        {:else}<p>No matching events.</p>{/each}
      {:else if tab===2}
        <p>Rendering · {graphical?'2D graph':'Lightweight list'}</p>
        <p>Decorative layers · {gaming?'Suppressed':'Follow appearance controls'}</p>
        <p>Gaming Profile affects this demo only. No operating system or worker settings change.</p>
      {:else}
        <p>{report.nodes[2].detail}</p>
        {#each report.checks as check}
          <p class="row">{check.label} · {check.state}</p>
        {/each}
        <p>{report.nodes[3].detail}</p>
      {/if}
    </article>
    <div class="bar">
      <h2>Evidence</h2>
      <button disabled={gaming} aria-pressed={graphical} onclick={()=>graph=!graph}>{graphical?'Use list':'Show graph'}</button>
      {#if gaming}<span>List active during Gaming Profile</span>{/if}
    </div>
    <div class="evidence" class:graph={graphical}>
      {#each report.nodes as node}
        <button aria-pressed={selected?.id===node.id} onclick={()=>selected=session.read(node.scope,node.id)}>
          <small>{node.type}</small>{node.label}
        </button>
      {/each}
    </div>
    {#if selected}<p role="status">{selected.scope} / {selected.type} · {selected.detail}</p>{/if}
  {:else}
    <p role="status">Access revoked. The records and source inspector have been cleared.</p>
    <button onclick={()=>reset(scope)}>Restart demo</button>
  {/if}
</main>
