<script>
  import {onMount} from 'svelte'
  export let page
  export let index
  export let paused
  export let plain
  let hidden=document.hidden
  function update(view,scope,still,light){
    document.body.dataset.view=view
    for(let i=0;i<4;i++) document.body.classList.toggle('t'+i,i===scope)
    document.body.classList.toggle('still',still||light)
    document.body.classList.toggle('plain',light)
  }
  $: update(page,index,paused||hidden,plain)
  onMount(()=>()=>{
    delete document.body.dataset.view
    document.body.classList.remove('t0','t1','t2','t3','still','plain')
  })
</script>
<svelte:document onvisibilitychange={()=>hidden=document.hidden}/>
<div class="sky" aria-hidden="true"><div class="horizon"></div>
  <div class="stars"><svg viewBox="0 0 1600 960" preserveAspectRatio="xMidYMid slice">
    {#each Array(186) as _,i}
      <circle cx={(37*i*i+167*i+43)%1600} cy={(149*i+19)%960} r={i%13===0?1.6:0.45+i%5/8} opacity={0.25+i%8/11}/>
    {/each}
  </svg></div>
</div>
