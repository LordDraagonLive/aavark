<script>
  import { onMount, tick } from 'svelte'
  let selected = $state(null)
  let turns = $state([])
  let draft = $state('')
  let busy = $state(false)
  let notice = $state('')
  let log
  let input
  let checking = false
  let task = $state(null)
  let taskBusy = $state(false)
  let watching = false
  const label = value => value[0].toUpperCase() + value.slice(1)

  async function request(payload) {
    const response = await fetch('/chat', {
      method:'POST', headers:{'Content-Type':'application/json'},
      body:JSON.stringify(payload), signal:AbortSignal.timeout(8000)
    })
    if (!response.ok) throw new Error(String(response.status))
    return response.json()
  }

  function scope() {
    const {galaxy, thread, revision} = selected
    return {galaxy, thread, revision}
  }

  async function work(action) {
    if (!selected || taskBusy || busy) return
    const current = selected
    const id = action === 'plan' ? crypto.randomUUID() : task.id
    if (action === 'events') {
      if (watching) return
      watching = true
    } else taskBusy = true
    const previous = task
    try {
      const result = await request({op:'task', ...scope(), task:id, action,
        argument:'sample', digest:task?.digest ?? null, after:0})
      if (selected !== current || (action === 'events' && task !== previous)) return
      task = {...result,id}
      notice = ''
    } catch (e) {
      if (selected !== current) return
      if (e.message === '429') notice = 'The test budget cannot cover this run.'
      else {
        task = null
        selected = null
        turns = []
        draft = ''
        notice = 'Task unavailable. Reconnect to check access.'
      }
    } finally {
      if (action === 'events') watching = false
      else taskBusy = false
    }
  }

  async function refresh() {
    const page = await request({op:'page', ...scope(), after:turns.at(-1)?.seq ?? 0})
    turns = [...turns, ...page.turns]
    notice = page.turns.length === 32 ? 'Reconnect for the next page.' : ''
    await tick()
    log.scrollTop = log.scrollHeight
  }

  async function update(op, galaxy) {
    if (busy || (op === 'send' && !draft.trim())) return
    busy = true
    notice = ''
    try {
      if (op === 'open' || op === 'switch') {
        const payload = op === 'open' ? {op} : {op,galaxy,revision:selected.revision}
        draft = ''
        turns = []
        task = null
        selected = null
        selected = await request(payload)
      } else if (op === 'send') {
        await request({op, ...scope(), retry:crypto.randomUUID(), body:draft})
        draft = ''
      }
      await refresh()
    } catch (e) {
      task = null
      selected = null
      turns = []
      draft = ''
      notice = e.message === '409' ? 'This view is out of date. Reconnect to continue.'
        : ['401','403'].includes(e.message) ? 'Access denied. Conversation closed.'
        : 'Could not confirm the latest messages. Reconnect to check history.'
    } finally {
      busy = false
      await tick()
      if (selected && op !== 'refresh') input?.focus()
    }
  }
  // Check the visible scope without touching the draft or moving focus.
  async function checkAccess() {
    if (!selected || busy || checking) return
    const current = selected
    checking = true
    try {
      const response = await request({op:'open'})
      if (response.revision !== current.revision || response.galaxy !== current.galaxy ||
          response.thread !== current.thread) throw new Error('409')
    } catch (e) {
      if (selected !== current || busy) return
      task = null
      selected = null
      turns = []
      draft = ''
      notice = e.message === '409' ? 'This view is out of date. Reconnect to continue.'
        : 'Access denied. Conversation closed.'
    } finally { checking = false }
  }
  onMount(() => {
    update('open')
    const timer = setInterval(checkAccess, 2000)
    const worker = setInterval(() => {
      if (task?.state === 'running') work('events')
    }, 200)
    window.addEventListener('focus',checkAccess)
    return () => {
      clearInterval(timer)
      clearInterval(worker)
      window.removeEventListener('focus',checkAccess)
    }
  })
</script>

<main>
  <aside>
    <div class="brand">AARVAK</div>
    <h2>Galaxies</h2>
    <nav aria-label="Galaxies">
      {#each selected?.choices ?? [] as choice}
        <button disabled={busy || taskBusy || task?.state === 'running' || choice === selected.galaxy}
          aria-current={choice === selected.galaxy ? 'page' : undefined}
          onclick={() => update('switch',choice)}>{label(choice)}</button>
      {/each}
    </nav>
    <small>Local test · Synthetic data only</small>
  </aside>
  <section>
    <header>
      <div><small>{selected ? label(selected.galaxy) : 'AARVAK'}</small>
        <h1>{selected ? label(selected.thread) : 'Conversations'}</h1></div>
      <button disabled={busy} onclick={() => update(selected ? 'refresh' : 'open')}>Reconnect</button>
    </header>
    <div class="history" role="log" aria-label="Message history" bind:this={log}>
      {#each turns as turn (turn.seq)}
        <article><small>Message {turn.seq}</small><p>{turn.body}</p></article>
      {:else}
        {#if !busy && selected}<p>No messages in this Galaxy yet.</p>{/if}
      {/each}
    </div>
    {#if selected}
      <div class="task">
        <small>Scripted Pi · No external services</small>
        {#if !task || task.receipt}
          {#if task?.receipt}
            <p>{task.events.map(e => e.text ?? '').join('')}</p>
            <p class="receipt">Execution {task.receipt.execution} · {task.receipt.verification} · {task.receipt.units} test units</p>
          {/if}
          <button disabled={taskBusy || busy} onclick={() => work('plan')}>Preview Pi task</button>
        {:else}
          <p>Sample reply · {task.model} · Reserve 60 test units</p>
          {#if task.state === 'pending'}
            <button disabled={taskBusy || busy} onclick={() => work('approve')}>Approve</button>
          {:else if task.state === 'approved'}
            <button disabled={taskBusy || busy} onclick={() => work('dispatch')}>Run sample</button>
          {:else}
            <span>{task.events.map(e => e.text ?? '').join('') || 'Waiting for worker…'}</span>
          {/if}
          <button disabled={taskBusy || busy} onclick={() => work('cancel')}>Cancel</button>
        {/if}
      </div>
    {/if}
    <div role="status">{busy ? 'Connecting…' : notice}</div>
    <form onsubmit={e => { e.preventDefault(); update('send') }}>
      <input aria-label="Message" placeholder="Write a test message" autocomplete="off"
        bind:this={input} bind:value={draft} disabled={busy || !selected} maxlength="500">
      <button disabled={busy || !selected || !draft.trim()}>Send</button>
    </form>
  </section>
</main>
