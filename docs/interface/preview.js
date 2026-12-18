// Standalone design study. No session storage, network or application commands.
const $ = s => document.querySelector(s)
const main = $('main'), dialog = $('dialog')
const paths = {
  home:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M16 8l-3 5-5 3 3-5z',
  chat:'M4 17a9 9 0 1 1 4 3l-6 2z M8 11h8 M8 15h5',
  inbox:'M3 13l3-9h12l3 9v7H3z M3 13h5l2 3h4l2-3h5',
  systems:'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
  search:'M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0M15 15l6 6',
  open:'M5 19 19 5M6 5h13v13', down:'M6 9l6 6 6-6',
  star:'M12 1C13 9 15 11 23 12 15 13 13 15 12 23 11 15 9 13 1 12 9 11 11 9 12 1Z',
  forge:'M8 6l-6 6 6 6m8-12 6 6-6 6M14 3l-4 18',
  clock:'M3 12a9 9 0 1 0 2-6L2 9M2 4v5h5M12 7v5l4 2',
  pulse:'M1 12h5l3-9 5 18 3-9h6',
  check:'M2 12l6 6L21 5M14 18l8-8',
  vault:'M12 2l9 4v6q0 6-9 10-9-4-9-10V6zM9 12l2 2 4-5',
  nexus:'M9 8l3-3a5 5 0 1 1 7 7l-3 3M15 16l-3 3a5 5 0 1 1-7-7l3-3M8 16l8-8',
  doc:'M4 2h10l6 6v14H4zM14 2v6h6M8 13h8M8 17h5',
  flow:'M3 3h6v6H3zM15 15h6v6h-6zM6 9v6q0 3 3 3h6M15 3h6v6h-6zM9 6h6',
  team:'M15 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M3 21a8 6 0 1 1 16 0M18 5q6 4 0 7m1 3q3 1 3 5',
  lock:'M4 10h16v11H4zM7 10V7a5 5 0 1 1 10 0v3M12 14v3',
  memory:'M2 7l10-5 10 5-10 5z M2 12l10 5 10-5 M2 17l10 5 10-5'
}
const icon = name => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${paths[name]}"/></svg>`
const galaxies = [
  ['Personal','Reading list','Plan the next hiking trip','Books to revisit','Use metric distances.','The trail guide and packing list are ready for review.'],
  ['HelaGen','Launch checklist','Review the release brief','Design handoff','Show estimates in hours.','The launch brief still needs an acceptance review.'],
  ['Adhikari Osusala','Stock review','Check the inventory template','Stock count guide','Show stock by unit.','The stock template is ready. ERPNext is disconnected.'],
  ['AARVAK Development','Release notes','Review the test plan','Regression checklist','Include test evidence with each change.','The test plan includes cancellation and rollback.']
]
const views = {home:'Observatory',chat:'Bernard',inbox:'Inbox',systems:'Systems'}
const panels = {
  'The Foundry':['Engineering','Isolated branch','Review proposed changes','Compare diff','Inspect checks'],
  'TARDIS':['History','History by source','Session created','Draft revised','View receipt'],
  'The Engine Room':['Resources','Gaming Profile','3 workers waiting','Model idle','Graph paused'],
  'The Hall of Trials':['Verification','Evidence by requirement','Isolation · Passed','Restart · Passed','Restore · Untested'],
  'The Zero Room':['Recovery','Restore rehearsal','Choose recovery point','Check key access','Reconcile pending work'],
  'Nexus':['Sharing','Access review','No shared records','Check recipients','Preview permissions'],
  'The Archives':['Knowledge','Source library','Originals · 2 documents','Imported conversations · 0','Index · Current'],
  'Document Forge':['Documents','Draft 02','Source fields · 7 checked','Missing · 1 translation','Export · Waiting for review'],
  'Research Console':['Evidence','Standard Research','2 sources inspected','1 conflicting claim','No monitoring scheduled'],
  'Workflow Manager':['Automation','Staging','Trigger owner · AARVAK','Activepieces CE · Disconnected','No live runs'],
  'Workforce':['Agents','Bernard','Temporary workers · 0','No delegated requests','No additional grants'],
  'The Bastion':['Administration','Local account','Session · This device','Voice · Off','External channels · Disconnected']
}
const symbols = ['forge','clock','pulse','check','vault','nexus','memory','doc','search','flow','team','lock']
const destinations = {...views,galaxy:'Galaxy overview',memory:'Memory Manager',tasks:'Tasks',...Object.fromEntries(Object.keys(panels).map((v,i)=>['panel'+i,v]))}
let scope = 0
const decisions = new Map()
const range = (n, f) => Array.from({length:n},(_,i)=>f(i)).join('')
// A fixed star field keeps the composition stable between view changes.
$('.stars').innerHTML = `<svg viewBox="0 0 1600 960" preserveAspectRatio="xMidYMid slice">
  ${range(186,i=>`<circle cx="${(37*i*i+167*i+43)%1600}" cy="${(149*i+19)%960}" r="${i%13===0?1.6:0.45+i%5/8}" opacity="${0.25+i%8/11}"/>`)}
</svg>`
const motionPreference = matchMedia('(prefers-reduced-motion: reduce)')
let paused = false
function syncMotion(){
  const hidden = document.body.classList.contains('plain')
  $('#motion').disabled = motionPreference.matches || hidden
  $('#motion').textContent = motionPreference.matches?'Reduced motion':hidden?'Motion off':paused?'Resume motion':'Pause motion'
  document.body.classList.toggle('still',paused || hidden || motionPreference.matches || document.hidden)
}
motionPreference.addEventListener('change',syncMotion)
document.addEventListener('visibilitychange',syncMotion)
$('#motion').onclick = ()=>{paused=!paused;syncMotion()}
syncMotion()
const link = (id,label,style='')=>`<a class="btn ${style}" href="#${id}">${label} ${icon('open')}</a>`
function landing(local,g){
  return `<section class="hero">
  <div class="copy">
  <div class="eyebrow"><i></i> ${local?'GALAXY &nbsp; / &nbsp; 0'+(scope+1):'THE OBSERVATORY'}</div>
  <h1>${local?g[0]:'Welcome<br><em>back, sir.</em>'}</h1>
  <p>${local?g[5]:'Four Galaxies in your Space. Where shall we begin?'}</p>
  <div class="actions">${link('chat','Ask Bernard','primary')}${link(local?'memory':'inbox',local?'Memory Manager':'Open Inbox')}</div></div>
  <div class="orbit" aria-hidden="true"><b></b><b></b><b></b></div>
  <a class="marker" href="#${local?'tasks':'galaxy'}"><small>${local?'NEXT TASK':'ACTIVE GALAXY'}</small>${local?g[2]:g[0]} ${icon('open')}</a>
  </section>
  <section class="deck"><div class="label"><h2>${local?'Workspace':'Galaxies'}</h2><span>${local?g[0]:'04 / SPACE'}</span></div>
  <div class="tiles">${local?['tasks','chat','memory','inbox'].map((id,i)=>`<a href="#${id}"><small>0${i+1} / ${destinations[id]}</small><h3>${[g[2],g[1],g[3],'Review a draft'][i]}</h3>${icon('open')}</a>`).join(''):
  galaxies.map(([name],i)=>`<a class="tile t${i}" href="#galaxy" data-scope="${i}"><small>0${i+1} / ${i===scope?'ACTIVE':'GALAXY'}</small>${icon('open')}<span class="landscape" aria-hidden="true"></span><h3>${name}</h3></a>`).join('')}</div></section>`
}
function dashboard(id){
  if(id==='panel0')return `<article><small>Review / demo branch</small><h2>Improve the report layout</h2>
    <details><summary>Compare draft · 1 changed line</summary><pre>− Report\n+ Report · Local time</pre></details>
    ${link('panel3','Inspect checks')}</article>`
  if(id==='panel1')return `<article><small>Today / Asia/Colombo</small><h2>Draft history</h2>
    <details><summary>10:42 · Revision 2</summary><p>Heading updated. Local draft only. Delivery has no receipt.</p></details>
    <details><summary>10:36 · Revision 1</summary><p>Original draft created by Bernard for review.</p></details></article>`
  if(id==='panel2')return `<article><small>Sample host / Gaming Profile</small><h2>Resource use</h2>
    ${[['CPU',18],['RAM',46],['VRAM',32]].map(([key,n])=>`<label>${key} · ${n}%<progress value="${n}" max="100"></progress></label>`).join('')}
    <p>Graph paused · 3 workers waiting</p></article>`
  if(id==='panel3')return `<article><small>Independent checks / sample build</small><h2>Verification results</h2>
    ${[['Isolation','Passed','Foreign records were denied.'],['Restart','Passed','The draft reopened in the selected Galaxy.'],['Restore','Untested','An independent recovery target is required.']].map(([name,state,detail])=>`<details><summary>${name} · ${state}</summary><p>${detail}</p></details>`).join('')}</article>`
}
function work(id,g){
  const heading = `<div class="crumb"><a href="#galaxy">${g[0]}</a> / ${destinations[id]}</div>`
  if(id==='systems')return heading+`<h1>Systems</h1><div class="systems">${Object.entries(panels).map(([title,[kind]],i)=>`<a href="#panel${i}"><small>${String(i+1).padStart(2,"0")} / ${kind}</small><span class="sigil">${icon(symbols[i])}</span><h2>${title}</h2>${icon('open')}</a>`).join('')}</div>`
  if(id==='chat')return heading+`<div class="split"><aside><div class="landscape" aria-hidden="true"></div><small>CONVERSATION</small><h2>${g[1]}</h2>${link('memory','Memory Manager')}${link('tasks','Tasks')}</aside>
    <article class="chat"><h2>${icon('star')} Bernard</h2><p class="bubble">Where did we leave off?</p>
    <small>BERNARD &nbsp; / &nbsp; LOCAL</small><p>${g[5]} Your next task is “${g[2]}”.</p>${link('tasks','View task')}
    <div class="composer">Message Bernard…<small>Read-only preview</small></div></article></div>`
  if(id==='inbox')return heading+`<h1>The Dispatch</h1><article><small>REQUEST &nbsp; / &nbsp; SAMPLE ONLY</small><h2>${g[1]}</h2><p>Save a new draft of “${g[3]}” to The Archives in ${g[0]}?</p><p>Revision 2 · Local only · Expires at 17:00 in this example</p>
    ${decisions.has(scope)?`<p role="status">Preview · ${decisions.get(scope)}. Nothing was saved.</p><button data-reset>Reset example</button>`:`<div class="actions">${['Approve draft','Request changes','Reject'].map(a=>`<button data-decision="${a}">${a}</button>`).join('')}</div>`}</article>`
  const board = dashboard(id)
  if(board)return heading+`<h1>${destinations[id]}</h1>${board}<div class="actions">${link('systems','Back to systems')}${link('chat','Ask Bernard')}</div>`
  const [kind,title,...rows] = id==='tasks'?['In review',g[2],g[1],'Source · '+g[3],'Awaiting owner review']:id==='memory'?['Explicit memory',g[4],'Source · '+g[3],'Version 2 · Owner correction','Version 1 · Superseded']:panels[destinations[id]]
  return heading+`<h1>${destinations[id]}</h1><article><small>${kind}</small><h2>${title}</h2>${rows.map(r=>`<p class="row">${r}</p>`).join('')}</article><div class="actions">${link(id.startsWith('panel')?'systems':'galaxy','Back to '+(id.startsWith('panel')?'systems':g[0]))}${link('chat','Ask Bernard')}</div>`
}
function render(){
  const route = location.hash.slice(1)
  const id = Object.hasOwn(destinations, route)?route:'home', g = galaxies[scope]
  $('nav').innerHTML = Object.entries(views).map(([key,label])=>`<a href="#${key}" ${key===id?'aria-current="page"':''}>${icon(key)}${label}</a>`).join('')
  document.body.dataset.view = id
  document.body.classList.remove('t0','t1','t2','t3')
  document.body.classList.add('t'+scope)
  $('#switch').innerHTML = '<span class="landscape" aria-hidden="true"></span>'+g[0]+icon('down')
  document.title = destinations[id]+' · AARVAK preview'
  main.className = ['home','galaxy'].includes(id)?'overview':'work'
  main.innerHTML = main.className==='overview'?landing(id==='galaxy',g):work(id,g)
  main.focus({preventScroll:true})
  scrollTo(0,0)
}
function choose(galaxy){
  const input = $('dialog input')
  $('dialog h2').textContent = galaxy?'Switch Galaxy':'Find a view'
  input.hidden = galaxy
  input.value = ''
  const options = $('dialog section')
  options.innerHTML = galaxy?galaxies.map(([name],i)=>`<a href="#galaxy" data-scope="${i}">${name}</a>`).join(''):Object.entries(destinations).map(([key,name])=>`<a href="#${key}">${name}</a>`).join('')
  input.oninput = ()=>{for(const a of options.children)a.hidden=!a.textContent.toLowerCase().includes(input.value.trim().toLowerCase())}
  dialog.showModal()
  ;(galaxy?options.firstElementChild:input).focus()
}
$('#search').innerHTML = icon('search')
$('#search').onclick = ()=>choose(false)
$('#switch').onclick = ()=>choose(true)
$('#close').onclick = ()=>dialog.close()
$('#art').onclick = e=>{e.target.textContent = document.body.classList.toggle('plain')?'Show artwork':'Hide artwork';syncMotion()}
document.addEventListener('keydown',e=>{
  if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){e.preventDefault();if(!dialog.open)choose(false)}
})
document.addEventListener('click',e=>{
  const a = e.target.closest('a')
  if(a){
    if(dialog.open)dialog.close()
    if(a.dataset.scope!==undefined)scope=Number(a.dataset.scope)
    if(a.hash===location.hash)render()
  }
  const decision = e.target.dataset.decision
  if(decision||e.target.hasAttribute('data-reset')){
    if(decision)decisions.set(scope,decision)
    else decisions.delete(scope)
    render()
    $('article button').focus()
  }
})
addEventListener('hashchange',render)
render()
