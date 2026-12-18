<script>
  import {approve, reconnect} from './client.js'
  let state = $state({message: 'Offline'})
  async function confirm() {
    const current = state.current
    const message = await approve(current)
    if (current === state.current) state = {message}
  }
</script>
<button onclick={async () => state = await reconnect()}>Reconnect</button>
<button disabled={!state.current} onclick={confirm}>Approve</button>
<output>{state.message}</output>
