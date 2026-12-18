<script>
  export let names
  export let galaxy
  export let navigate
  export let busy
  export let local
  const arrow='↗'
</script>

<main class="overview">
  <section class="hero">
    <div class="copy">
      <div class="eyebrow"><i></i>{local?'Galaxy / Local only':'The Observatory'}</div>
      <h1>{#if local}{names[galaxy]}{:else}Welcome<br/><em>back, sir.</em>{/if}</h1>
      <p>{local?'Your conversations and saved memories stay in this Galaxy on this PC.':'Four Galaxies in your Space. Where shall we begin?'}</p>
      <div class="actions">
        <button class="btn primary" disabled={busy} onclick={()=>navigate('chat')}>Ask Bernard {arrow}</button>
        <button class="btn" disabled={busy} onclick={()=>navigate(local?'memory':'inbox')}>{local?'Memory Manager':'Open Inbox'} {arrow}</button>
      </div>
    </div>
    <div class="orbit" aria-hidden="true"><b></b><b></b><b></b></div>
    <button class="marker" disabled={busy} onclick={()=>navigate(local?'chat':'galaxy')}>
      <small>{local?'Open Bernard':'Active Galaxy'}</small>{names[galaxy]} {arrow}
    </button>
  </section>
  <section class="deck">
    <div class="label"><h2>Galaxies</h2><span>04 / Space</span></div>
    <div class="tiles">
      {#each Object.entries(names) as [key,name],i}
        <button class={'tile t'+i} data-galaxy={key} aria-pressed={galaxy===key} disabled={busy} onclick={()=>navigate('galaxy',key)}>
          <small>0{i+1} / {galaxy===key?'Active':'Galaxy'}</small>
          <span class="landscape" aria-hidden="true"></span>
          <span class="title">{name} {arrow}</span>
        </button>
      {/each}
    </div>
  </section>
</main>
