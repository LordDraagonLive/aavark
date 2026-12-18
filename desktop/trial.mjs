// In-memory demonstration only. No application records or Tauri commands.
const titles = {garden:'Garden · Planting calendar',studio:'Studio · Poster preview'}
const records = Object.entries(titles).flatMap(([scope,title])=>[
  {scope,id:'task',type:'Task',label:title,detail:'Review the revised heading',next:'change'},
  {scope,id:'change',type:'Change',label:'Revision 2',detail:'Draft → '+title,next:'check'},
  {scope,id:'check',type:'Check',label:'Heading preserved',detail:'R-DEMO.01 · Compare the draft title with the requested text',next:'receipt'},
  {scope,id:'receipt',type:'Receipt',label:'Preview verified',detail:'Reopened the local preview. No publication.'}
])

export function trial(scope){
  if(!Object.hasOwn(titles,scope))throw Error('Unknown scope')
  let granted=true
  function read(target,id){
    if(!granted || target!==scope)return null
    const row=records.find(r=>r.scope===target && r.id===id)
    return row?{...row}:null
  }
  return {
    read,
    revoke(){granted=false},
    report(target){
      const nodes=['task','change','check','receipt'].map(id=>read(target,id))
      if(nodes.some(n=>!n))return null
      return {
        nodes,
        checks:[
          {label:nodes[2].label,state:nodes[1].detail==='Draft → '+nodes[0].label?'Passed':'Failed'},
          {label:'Foreign source denied',state:read(scope==='garden'?'studio':'garden','task')===null?'Passed':'Failed'},
          {label:'Release to production',state:'Skipped'}
        ]
      }
    }
  }
}
