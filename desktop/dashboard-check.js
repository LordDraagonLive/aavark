// Loaded by the isolated WebView test. Exercise only the synthetic dashboard.
async function checkDashboards(){
  const find=selector=>document.querySelector(selector)
  const frame=()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))
  const check=(condition,reason)=>{if(!condition)throw Error(reason)}
  const press=async text=>{
    const button=[...document.querySelectorAll('button:enabled')].find(b=>b.textContent.trim().startsWith(text))
    check(button,'Missing '+text)
    button.click()
    await frame()
  }
  const has=text=>find('.demo')?.innerText.includes(text)
  await press('Systems')
  await press('Dashboard demo')
  check(has('Isolated branch')&&!find('.graph'),'foundry')
  await press('Inspect checks')
  check(has('Foreign source denied')&&has('Passed')&&has('Skipped'),'verification')
  await press('TARDIS')
  check(has('Revision 2'),'revision')
  const input=find('.demo input')
  input.value='Revision 2'
  input.dispatchEvent(new Event('input',{bubbles:true}))
  await frame()
  check(find('.demo article').querySelectorAll('details').length===1,'search')
  await press('The Engine Room')
  check(has('Lightweight list'),'fallback')
  await press('Show graph')
  check(find('.graph')&&has('2D graph'),'graph')
  find('.graph button').click()
  await frame()
  check(has('garden / Task'),'source navigation')
  const select=find('.demo select')
  select.value='studio'
  select.dispatchEvent(new Event('change',{bubbles:true}))
  await frame()
  check(!has('Planting calendar')&&!find('.demo [role=status]')&&has('Poster preview'),'scope change')
  const times=[[],[]]
  for(let i=0;i<10;i++){
    const start=performance.now()
    await press('Gaming Profile')
    const enabled=i%2===0
    times[Number(enabled)].push(performance.now()-start)
    check(!!find('.graph')!==enabled && document.body.classList.contains('plain')===enabled,'gaming')
    check(find('.evidence').children.length===4,'node count')
    if(enabled)check(!document.getAnimations().some(a=>a.playState==='running'),'motion')
  }
  find('.graph button').click()
  await frame()
  check(has('studio / Task'),'studio source')
  await press('Revoke test access')
  check(!find('.evidence')&&!has('Poster preview')&&has('Access revoked'),'revocation')
  await press('Observatory')
  return times.map(set=>set.sort((a,b)=>a-b)[2].toFixed(1))
}
