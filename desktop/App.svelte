<script>
  import {onMount} from 'svelte'
  import Chat from './Chat.svelte'
  const {invoke}=window.__TAURI__.core
  let screen='loading',name='',password='',repeat='',error='',waiting=false
  function lock(){
    screen='login'
    name=password=repeat=''
  }
  async function logout(){
    waiting=true
    lock()
    try {await invoke('logout')}
    catch {error='Could not clear the saved session. Close AARVAK and check your Windows profile.'}
    finally {waiting=false}
  }
  async function start(){
    try {screen=await invoke('status')}
    catch {screen='blocked';error='Account verification failed. Open AARVAK from the original Windows account.'}
  }
  onMount(()=>{void start()})
  async function submit(e){
    e.preventDefault()
    if(waiting)return
    const setup=screen==='setup'
    if(setup && password!==repeat){error='The passwords do not match.';return}
    waiting=true
    error=''
    try{
      await invoke('authenticate',{name,password,setup})
      if(setup) {screen='login';error='Account created. Sign in to continue.'}
      else {screen='chat';name=''}
    }catch{
      error=setup?'Setup was not completed. Check Windows approval and reopen the app.':'Sign-in failed. Check your username and password.'
    }finally{
      password=repeat=''
      waiting=false
    }
  }
</script>
{#if screen==='chat'}
  <Chat {logout} {lock}/>
{:else}
  <div class="gate">
    <form onsubmit={submit}>
      <strong>A A R V A K &nbsp; / &nbsp; B A S T I O N</strong>
      {#if screen==='login' || screen==='setup'}
        <h1>{screen==='login'?'Welcome back':'Create your account'}</h1>
        <p>{screen==='login'?'Stay signed in on this Windows account until you sign out.':'Choose a separate AARVAK password. Approve setup with this same Windows account.'}</p>
        <label>Username<input required autocomplete="off" bind:value={name}/></label>
        <label>AARVAK password<input type="password" required autocomplete="off" bind:value={password}/></label>
        {#if screen==='setup'}
          <label>Confirm password<input type="password" required autocomplete="off" bind:value={repeat}/></label>
        {/if}
        <button disabled={waiting}>{waiting?'Verifying...':screen==='login'?'Sign in':'Create account'}</button>
      {:else}
        <h1>{screen==='loading'?'Opening AARVAK...':'Account unavailable'}</h1>
      {/if}
      {#if error}<p role="alert">{error}</p>{/if}
    </form>
  </div>
{/if}
