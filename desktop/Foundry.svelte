<script>
  import {onMount} from 'svelte'
  export let request,blocked,selected
  let trial=null
  let files=[],file='',head='',source='',excerpt,from='',to='',preview,applied,status='',goal='',confirmed=false
  let query='',results,refs=[],edits=[],records=[],attempts=[],response='',report,showHistory=false
  const defaultProjectId='00000000000000000000000000000001'
  let projects=[],projectId=defaultProjectId,projectName='',projectPath='',projectLoading=true
  let tasks=[],taskCheckpoints=[],taskEvents=[],taskTitle='',taskPlan='',taskProgress=''
  let newTaskTitle='',newTaskPlan=''
  let activeTaskId='',viewingTaskId='',tasksBefore=null,taskCheckpointsBefore=null,taskEventsBefore=null
  let taskLoading=true,showTaskCheckpoints=false
  $: selectedProject=projects.find(project=>project.id===projectId)
  $: activeTask=tasks.find(task=>task.id===activeTaskId)
  function invalidate(){trial=null;preview=null;applied=null;report=null;status='';response=''}
  function clearProject(){
    invalidate()
    files=[];file='';head='';source='';edits=[];refs=[];goal='';confirmed=false
    from='';to='';results=null;records=[];attempts=[];showHistory=false
  }
  function changeFile(){invalidate();source='';from='';to=''}
  function addEdit(){
    edits=[...edits.filter(x=>x.file!==file),{file,from,to}]
    invalidate()
  }
  function mark(){
    from=source.slice(excerpt.selectionStart,excerpt.selectionEnd)
    to=''
    invalidate()
  }
  function clear(){
    invalidate()
    head='';source='';edits=[];refs=[];goal='';confirmed=false;from='';to='';results=null
  }
  function updateTask(task){
    const index=tasks.findIndex(row=>row.id===task.id)
    if(index<0){tasks=[task,...tasks];return}
    tasks=tasks.map((row,i)=>i===index?task:row)
  }
  function viewTaskEvents(taskId){
    viewingTaskId=taskId
    taskEvents=[];taskEventsBefore=null
    run('taskEvents',{taskId})
  }
  function hideTaskEvents(taskId){
    if(viewingTaskId===taskId){
      viewingTaskId=''
      taskEvents=[];taskEventsBefore=null
    }
  }
  async function loadProjectTasks(){
    taskLoading=true
    tasks=[];taskCheckpoints=[];taskEvents=[]
    tasksBefore=null;taskCheckpointsBefore=null;taskEventsBefore=null
    try{
      await run('tasks')
      await run('taskCheckpoints')
    }finally{taskLoading=false}
  }
  async function run(action,args={}){
    if(blocked)return
    status=['repair','suggest'].includes(action)?'Bernard is drafting locally...':action==='check'?'Running approved checks...':'Working...'
    try{
      const foundryActions=['files','search','read','suggest','repair','preview','apply','check','checkpoint','restore','baseline','abandonRepair','history','stageTrial','promoteTrial','rollbackTrial']
      const taskContext=foundryActions.includes(action)&&activeTaskId?{taskId:activeTaskId}:{}
      const r=await request({kind:'foundry',action,projectId,...taskContext,...args})
      if(r.error){
        if(action==='resumeTask'&&r.task){
          updateTask(r.task)
          viewingTaskId=r.task.id
          if(r.task.id===activeTaskId){
            activeTaskId=''
            clearProject()
          }
        }
        status=r.error+(action==='apply'&&r.directory?' Preserved worktree: '+r.directory:'');return
      }
      status=''
      if(action==='projects'){
        projects=r.projects
        if(!projects.some(project=>project.id===projectId))projectId=defaultProjectId
      }
      if(action==='tasks'){
        const rows=args.before?[...tasks,...r.tasks]:r.tasks
        tasks=Array.from(new Map(rows.map(task=>[task.id,task])).values())
        tasksBefore=r.nextBefore
      }
      if(action==='createTask'){
        updateTask(r.task)
        activeTaskId='';viewingTaskId=r.task.id
        taskTitle=r.task.title;taskPlan=r.task.plan;taskProgress=r.task.progress
        newTaskTitle='';newTaskPlan=''
        goal=r.task.plan;confirmed=false
        taskEvents=[]
        clear()
        goal=r.task.plan
      }
      if(action==='updateTaskPlan'||action==='saveTaskProgress'){
        updateTask(r.task)
        if(r.task.id===activeTaskId){
          taskTitle=r.task.title;taskPlan=r.task.plan;taskProgress=r.task.progress
          clear()
          goal=r.task.plan
          hideTaskEvents(r.task.id)
        }
      }
      if(action==='taskEvents'){
        viewingTaskId=args.taskId
        taskEvents=args.before?[...taskEvents,...r.events]:r.events
        taskEventsBefore=r.nextBefore
      }
      if(action==='resumeTask'){
        updateTask(r.task)
        clearProject()
        activeTaskId=r.task.id;viewingTaskId=r.task.id
        taskTitle=r.task.title;taskPlan=r.task.plan;taskProgress=r.task.progress
        goal=r.task.plan;confirmed=false
        taskEvents=r.events;taskEventsBefore=r.eventsBefore
      }
      if(action==='startTask'){
        updateTask(r.task)
        activeTaskId=r.task.id;viewingTaskId=r.task.id
        taskTitle=r.task.title;taskPlan=r.task.plan;taskProgress=r.task.progress
        goal=r.task.plan;confirmed=false;clear()
      }
      if(action==='setTaskStatus'){
        updateTask(r.task)
        hideTaskEvents(r.task.id)
        if(r.task.id===activeTaskId&&r.task.status!=='active'){
          activeTaskId=''
          clearProject()
        }
      }
      if(action==='saveTaskCheckpoint'){
        taskCheckpoints=[r.checkpoint,...taskCheckpoints]
        showTaskCheckpoints=true
      }
      if(action==='taskCheckpoints'){
        taskCheckpoints=args.before?[...taskCheckpoints,...r.checkpoints]:r.checkpoints
        taskCheckpointsBefore=r.nextBefore
      }
      if(action==='removeTask'){
        tasks=tasks.filter(task=>task.id!==r.removed)
        if(activeTaskId===r.removed){activeTaskId='';clearProject()}
        if(viewingTaskId===r.removed){viewingTaskId='';taskEvents=[]}
        taskCheckpoints=taskCheckpoints.map(checkpoint=>checkpoint.taskId===r.removed?{...checkpoint,taskPresent:false}:checkpoint)
        showTaskCheckpoints=true
      }
      if(action==='registerProject'){
        projects=[...projects,r.project]
        projectId=r.project.id
        projectName='';projectPath=''
        clearProject()
        activeTaskId=''
        viewingTaskId=''
        taskTitle='';taskPlan='';taskProgress=''
        newTaskTitle='';newTaskPlan=''
        await loadProjectTasks()
      }
      if(action==='setProjectPermissions'){
        projects=projects.map(project=>project.id===r.project.id?r.project:project)
        clearProject()
        status='Project permissions changed. Pending edits and check approvals were cleared.'
      }
      if(action==='files'){files=r.files;if(!file)file=files[0]}
      if(action==='history'){records=r.records;attempts=r.attempts;showHistory=true}
      if(action==='abandonRepair'){
        attempts=attempts.map(row=>row.id===r.abandoned?{...row,status:'abandoned',abandonReason:'owner'}:row)
        if(preview?.repairAttemptId===r.abandoned)preview={...preview,repairAttemptId:null}
        if(applied?.review.repairAttemptId===r.abandoned)
          applied={...applied,review:{...applied.review,repairAttemptId:null}}
        status='Repair attempt marked abandoned.'
      }
      if(action==='search'||action==='read'){
        if(head && r.head!==head){clear();status='The project commit changed. Read the latest version before continuing.';return}
        head=r.head
      }
      if(action==='search')results=r
      if(action==='read'){changeFile();source=r.source}
      if(action==='suggest'){
        invalidate()
        if(r.proposal.trim().startsWith('QUESTION')){status=r.proposal;return}
        to=r.proposal;response='Draft from '+r.model+'. Review for prose, formatting and correctness.'
      }
      if(action==='repair'){
        if(r.question){status=r.question;applied.repair=null;return}
        edits=r.edits;applied=null;report=null;preview=r
        const updated=edits.find(e=>e.file===file)
        if(updated){from=updated.from;to=updated.to}
        status='Bernard proposed a repair. Review every replacement before approving a new worktree.'
      }
      if(['stageTrial','promoteTrial','rollbackTrial'].includes(action)){
        trial=r;applied.stage=null
        status=r.active===1?'Candidate selected in this rehearsal only.':r.token?'Trial ready. Original slot selected.':'Rollback verified in the trial.'
      }
      if(action==='preview'||action==='restore'||action==='baseline'){
        if(action==='restore'||action==='baseline'){
          clear();showHistory=false;head=r.head;goal=r.goal;edits=r.baseline?[]:r.edits;confirmed=true
        }
        applied=null;preview=r
      }
      if(action==='apply'){applied=r;preview=null;status='Isolated files created. Your original checkout is unchanged.'}
      if(action==='check'){
        applied.check=null;report=r.report;applied.repair=r.repair
        if(r.passed){applied.checkpoint=r.checkpoint;status='Git whitespace check passed.'}
        else status='Check failed in '+report.file+(report.line?' at line '+report.line:'')+' · '+report.reason
      }
      if(action==='checkpoint'){applied.checkpoint=null;applied.stage=r.stage;status='Encrypted checkpoint saved. Open history to review or restore.'}
      if(r.warning)status=r.warning
    }catch(e){status=e.message;preview=null}
  }
  async function chooseProject(){
    clearProject()
    activeTaskId='';viewingTaskId='';taskTitle='';taskPlan='';taskProgress=''
    newTaskTitle='';newTaskPlan=''
    await loadProjectTasks()
  }
  function setPermission(capability,event){
    const permissions={...selectedProject.permissions,[capability]:event.currentTarget.checked}
    run('setProjectPermissions',{projectId,permissions})
  }
  onMount(async()=>{
    await run('projects')
    await loadProjectTasks()
    projectLoading=false
  })
</script>
<main class="foundry">
  <small>AARVAK Development / Local only</small>
  <h1>The Foundry</h1>
  <p>Review a goal, inspect the committed project and test a separate candidate. Changes never update the running application.</p>
  <h2>Development projects</h2>
  <button disabled={blocked||projectLoading} onclick={()=>run('projects')}>Refresh projects</button>
  <label>Active project
    <select aria-label="Active project" data-project-selector disabled={blocked||projectLoading||!projects.length} bind:value={projectId} onchange={chooseProject}>
      {#each projects as project}<option value={project.id}>{project.name}</option>{/each}
    </select>
  </label>
  {#if selectedProject}
    <fieldset>
      <legend>Capabilities for {selectedProject.name}</legend>
      <p>Grants only permit requests. Each edit, check and checkpoint still needs separate approval.</p>
      <label><input type="checkbox" checked={selectedProject.permissions.read} disabled={blocked||projectLoading} onchange={event=>setPermission('read',event)}/> Read committed files</label>
      <label><input type="checkbox" checked={selectedProject.permissions.propose} disabled={blocked||projectLoading} onchange={event=>setPermission('propose',event)}/> Propose isolated changes</label>
      <label><input type="checkbox" checked={selectedProject.permissions.check} disabled={blocked||projectLoading} onchange={event=>setPermission('check',event)}/> Request sandboxed checks</label>
    </fieldset>
  {/if}
  <details>
    <summary>Register a local Git checkout</summary>
    <p>Registration does not fetch or connect to remotes. New projects start with all capabilities off.</p>
    <label>Project name<input disabled={blocked||projectLoading} maxlength="64" bind:value={projectName}/></label>
    <label>Absolute local repository root<input disabled={blocked||projectLoading} maxlength="4096" bind:value={projectPath}/></label>
    <button disabled={blocked||projectLoading||!projectName.trim()||!projectPath.trim()} onclick={()=>run('registerProject',{name:projectName,path:projectPath})}>Register project</button>
  </details>
  <section class="task-manager" data-task-manager>
    <h2>Persistent development tasks</h2>
    <p>Task plans and progress are saved for this project. Resume reports the saved run and inspects its worktree without running checks or restoring approvals.</p>
    <button disabled={blocked||projectLoading||taskLoading} onclick={loadProjectTasks}>Refresh task history</button>
    {#if taskLoading}<p>Loading task history...</p>{:else}
      <details>
        <summary>Create a development task</summary>
        <label>Task title<input disabled={blocked} maxlength="120" bind:value={newTaskTitle}/></label>
        <label>Plan and acceptance criteria<textarea disabled={blocked} rows="4" maxlength="2000" bind:value={newTaskPlan}></textarea></label>
        <button disabled={blocked||!newTaskTitle.trim()||!newTaskPlan.trim()} onclick={()=>run('createTask',{title:newTaskTitle,plan:newTaskPlan})}>Create task</button>
      </details>
      {#if activeTask}
        <section data-active-task={activeTask.id}>
          <h3>Selected task: {activeTask.title}</h3>
          <p>Base revision: <code>{activeTask.baseHead}</code></p>
          <label>Task title<input disabled={blocked} maxlength="120" bind:value={taskTitle}/></label>
          <label>Plan and acceptance criteria<textarea disabled={blocked} rows="4" maxlength="2000" bind:value={taskPlan}></textarea></label>
          <button disabled={blocked||!taskTitle.trim()||!taskPlan.trim()} onclick={()=>run('updateTaskPlan',{taskId:activeTask.id,title:taskTitle,plan:taskPlan})}>Save task plan</button>
          <label>Progress note<textarea disabled={blocked} rows="3" maxlength="4000" bind:value={taskProgress}></textarea></label>
          <button disabled={blocked||!taskProgress.trim()} onclick={()=>run('saveTaskProgress',{taskId:activeTask.id,note:taskProgress})}>Save progress</button>
          <button disabled={blocked} onclick={()=>run('saveTaskCheckpoint',{taskId:activeTask.id})}>Save progress checkpoint</button>
          <p>Progress checkpoints contain only the saved plan and progress; they do not save or restore source files, worktrees, approvals or Foundry checkpoints.</p>
        </section>
      {/if}
      <h3>Tasks for {selectedProject?.name||'this project'}</h3>
      {#each tasks as task (task.id)}
        <details data-task-id={task.id}>
          <summary>{task.status} · {task.title} · {task.updatedAt}</summary>
          <p>{task.plan}</p>
          {#if task.status==='idle'}<p role="status">Idle: Bernard will not work on this task until you click Start Bernard.</p>{/if}
          {#if task.status==='active'}<p role="status">Active: Bernard was started explicitly for this task.</p>{/if}
          <p>Base revision: <code>{task.baseHead}</code>{#if task.currentHead}<br/>Current revision: <code>{task.currentHead}</code>{/if}</p>
          {#if task.progress}<h4>Saved progress</h4><pre>{task.progress}</pre>{/if}
          {#if task.recovery}
            <section data-run-recovery>
              <h4>Recoverable run {task.recovery.runId}</h4>
              <p>Phase: {task.recovery.phase} · pending step: {task.recovery.pendingStep||'none'} · approval restored: no</p>
              <p>Worktree state: {task.recovery.worktreeState}</p>
              {#if task.recovery.worktree}<p>Preserved worktree: <code>{task.recovery.worktree}</code></p>{/if}
              {#if task.recovery.baseHead}<p>Run base: <code>{task.recovery.baseHead}</code> · project HEAD: <code>{task.recovery.currentHead}</code></p>{/if}
              {#if task.recovery.reason}<p role="status">{task.recovery.reason}</p>{/if}
              {#if task.recovery.permissionGranted===false}<p>Required project permission is unavailable. No action was performed.</p>{/if}
              {#if task.recovery.requiresFreshReview}<p>Fresh review is required before continuing. Existing edits remain untouched.</p>{/if}
              {#if task.recovery.acceptedCriteria}<h5>Accepted criteria</h5><pre>{task.recovery.acceptedCriteria}</pre>{/if}
              {#if task.recovery.sourceReferences?.length}
                <h5>Bound source references</h5>
                {#each task.recovery.sourceReferences as reference}<pre>{reference.path}:{reference.line}<br/>{reference.text}</pre>{/each}
              {/if}
              {#if task.recovery.reviewedEdits?.length}
                <h5>Reviewed edits</h5>
                {#each task.recovery.reviewedEdits as edit}<pre>{edit.file}:{edit.line}<br/>Before: {edit.from}<br/>After: {edit.to}</pre>{/each}
              {/if}
              {#if task.recovery.actualDiff}
                <h5>Actual worktree diff</h5><pre>{task.recovery.actualDiff}</pre>
              {/if}
            </section>
          {/if}
          <button disabled={blocked} onclick={()=>viewTaskEvents(task.id)}>View task history</button>
          {#if task.status==='idle'}
            <button disabled={blocked} onclick={()=>run('startTask',{taskId:task.id})}>Start Bernard</button>
          {/if}
          {#if ['active','blocked'].includes(task.status)}
            <button disabled={blocked} onclick={()=>run('resumeTask',{taskId:task.id})}>Open or resume</button>
          {/if}
          {#if task.status==='active'}
            <button disabled={blocked} onclick={()=>run('setTaskStatus',{taskId:task.id,status:'blocked'})}>Mark blocked</button>
          {/if}
          {#if ['active','blocked','stale'].includes(task.status)}
            <button disabled={blocked} onclick={()=>run('setTaskStatus',{taskId:task.id,status:'completed'})}>Mark complete</button>
            <button disabled={blocked} onclick={()=>run('setTaskStatus',{taskId:task.id,status:'cancelled'})}>Cancel task</button>
          {/if}
          <button disabled={blocked} onclick={()=>{if(window.confirm('Remove this task, its activity and recovery record? Saved progress checkpoints remain. Existing worktrees stay on disk; record their paths before removing the task.'))run('removeTask',{taskId:task.id})}}>Remove task record</button>
        </details>
      {:else}<p>No development tasks have been saved for this project.</p>{/each}
      {#if tasksBefore}<button disabled={blocked} onclick={()=>run('tasks',{before:tasksBefore})}>Load older tasks</button>{/if}
      {#if viewingTaskId}
        <h3>Task activity</h3>
        {#each taskEvents as event (event.id)}
          <details>
            <summary>{event.kind} · {event.createdAt}</summary>
            <p>{event.text}</p>
            {#if event.directory}<p>Preserved worktree: <code>{event.directory}</code></p>{/if}
            {#if event.report}<pre>{JSON.stringify(event.report,null,2)}</pre>{/if}
            {#if event.checkpointId}<p>Foundry source checkpoint: {event.checkpointId}</p>{/if}
          </details>
        {:else}<p>No activity recorded for this task.</p>{/each}
        {#if taskEventsBefore}<button disabled={blocked} onclick={()=>run('taskEvents',{taskId:viewingTaskId,before:taskEventsBefore})}>Load older activity</button>{/if}
      {/if}
      <details bind:open={showTaskCheckpoints}>
        <summary>Saved task progress checkpoints (loaded {taskCheckpoints.length})</summary>
        <p>These are plan-and-progress snapshots only. Removing a task record does not remove its snapshots.</p>
        {#each taskCheckpoints as checkpoint (checkpoint.id)}
          <details>
            <summary>{checkpoint.title} · {checkpoint.createdAt}{checkpoint.taskPresent?'':' · task record removed'}</summary>
            <p>Task ID: {checkpoint.taskId}</p>
            <h4>Plan</h4><pre>{checkpoint.plan}</pre>
            <h4>Progress</h4><pre>{checkpoint.progress||'No progress note saved.'}</pre>
          </details>
        {:else}<p>No task progress checkpoints have been saved.</p>{/each}
        {#if taskCheckpointsBefore}<button disabled={blocked} onclick={()=>run('taskCheckpoints',{before:taskCheckpointsBefore})}>Load older task checkpoints</button>{/if}
      </details>
    {/if}
  </section>
  <p role="status">{status}</p>
  <button data-browse disabled={blocked||projectLoading} onclick={()=>run('files')}>Browse project files</button>
  <button disabled={blocked||projectLoading} onclick={()=>run('history')}>Repair history and checkpoints</button>
  <button disabled={blocked||projectLoading} onclick={clear}>Clear change draft</button>
  {#if showHistory}
    <h2>Recent checkpoints</h2>
    {#each records as row}
      <details data-source-checkpoint><summary>{row.goal} / {row.head.slice(0,10)}</summary>
        <p>{row.directory}</p>
        {#each row.edits as edit}<pre>{edit.file} · {edit.line}<br/>{edit.to}</pre>{/each}
        <button disabled={blocked} onclick={()=>run('restore',{id:row.id})}>Review in a new worktree</button>
        <button disabled={blocked} onclick={()=>run('baseline',{id:row.id})}>Review original baseline</button>
      </details>
    {:else}<p>No checkpoints for this owner yet.</p>{/each}
    <h2 data-repair-history>Repair attempts and evidence</h2>
    <p>Encrypted Development history; newest 24 attempts are retained. Full model inputs and outputs are shown for review.</p>
    {#each attempts as row}
      <details data-repair-attempt={row.id}>
        <summary>{row.status} · {row.file} · {row.createdAt}</summary>
        <p>Goal: {row.goal}</p>
        <p>Base commit: {row.head} · Model: {row.model}</p>
        <p>Failed replacement at line {row.line}</p>
        <pre>{row.failedReplacement}</pre>
        <h3>Failure evidence</h3>
        <pre>{JSON.stringify(row.diagnostic,null,2)}</pre>
        {#if row.checkReport}
          <h3>Candidate check result</h3>
          <pre>{JSON.stringify(row.checkReport,null,2)}</pre>
        {/if}
        <details><summary>Full model input</summary><pre>{row.input}</pre></details>
        <details><summary>Full model output</summary><pre>{row.output}</pre></details>
        {#if row.candidate}<h3>Proposed replacement</h3><pre>{row.candidate}</pre>{/if}
        {#if row.references?.length}
          <h3>Selected references</h3>
          {#each row.references as reference}<pre>{reference.path}:{reference.line}<br/>{reference.text}</pre>{/each}
        {/if}
        {#if row.checkpointId}
          <p>Checkpoint: {row.checkpointId}</p>
          <button disabled={blocked} onclick={()=>run('restore',{id:row.checkpointId})}>Review checkpoint</button>
        {/if}
        {#if ['requesting','proposed','approved','check_passed'].includes(row.status)}
          <button disabled={blocked} onclick={()=>run('abandonRepair',{id:row.id})}>Mark attempt abandoned</button>
        {/if}
      </details>
    {:else}<p>No repair attempts yet.</p>{/each}
  {/if}
  {#if files.length && !applied}
    <h2>Project knowledge</h2>
    <label>Search source, decisions, roadmap and requirements<input disabled={blocked} bind:value={query} maxlength="96"/></label>
    <button disabled={blocked||query.trim().length<2} onclick={()=>run('search',{query})}>Find references</button>
    {#if results}
      <details open><summary>{results.hits.length} results at {results.head.slice(0,10)} · up to four lines per file</summary>
        {#if results.missing.length}<p>Unavailable: {results.missing.join(', ')}</p>{/if}
        {#each results.hits as hit}
          <button class="hit" disabled={blocked||refs.length>=4} onclick={()=>{refs=[...refs,hit];invalidate()}}>{hit.file} · {hit.line} — {hit.text}</button>
        {/each}
      </details>
    {/if}
    {#each refs as ref,i}
      <p>{ref.file} · {ref.line} — {ref.text} <button disabled={blocked} onclick={()=>{refs=refs.filter((_,j)=>i!==j);invalidate()}}>Remove reference</button></p>
    {/each}
    <label>Goal and acceptance criteria<textarea data-edit-fragment rows="3" disabled={blocked} maxlength="2000" bind:value={goal} oninput={()=>{confirmed=false;invalidate()}}></textarea></label>
    <label><input type="checkbox" aria-label="Confirm reviewed requirements" disabled={blocked} bind:checked={confirmed} onchange={invalidate}/> I reviewed the requirements and resolved open decisions for this task.</label>
    <select aria-label="Project file" data-project-file disabled={blocked} bind:value={file} onchange={changeFile}>
      {#each files as path}<option value={path}>{path}</option>{/each}
    </select>
    <button disabled={blocked} onclick={()=>run('read',{file})}>Read committed file</button>
    {#if source}
      <p>{file} at {head.slice(0,10)}. Highlight an excerpt that occurs once.</p>
      <textarea aria-label="Committed source" readonly bind:this={excerpt} value={source} rows="10"></textarea>
      <button disabled={blocked} onclick={mark}>Use highlighted text</button>
      <label>Original text<textarea data-edit-fragment rows="3" disabled={blocked} bind:value={from} oninput={invalidate}></textarea></label>
      <p>Only the goal, references, file name and excerpt go to {selected?.name} locally. Internal material only. Exclude secrets.</p>
      <button disabled={blocked||!selected||!from.trim()||!goal.trim()||!confirmed} onclick={()=>run('suggest',{file,head,from,goal,confirmed,refs,classification:'internal',model:selected})}>Ask Bernard for replacement</button>
      <p>{response}</p>
      <label>Replacement text<textarea data-edit-fragment rows="5" disabled={blocked} bind:value={to} oninput={invalidate}></textarea></label>
      <button disabled={blocked||!from.trim()||from===to} onclick={addEdit}>Add or replace file change</button>
    {/if}
    {#each edits as edit,i}
      <p>{edit.file} <button disabled={blocked} onclick={()=>{edits=edits.filter((_,j)=>i!==j);invalidate()}}>Remove edit</button></p>
    {/each}
    <button disabled={blocked||!goal.trim()||!confirmed||!edits.length||edits.length>8||(activeTaskId&&!refs.length)} onclick={()=>run('preview',{head,goal,confirmed,refs,edits})}>Review change set ({edits.length}/8)</button>
  {/if}
  {#if preview}
    <h2>Review {preview.head.slice(0,10)}</h2>
    <section data-pending-step="edit-approval" aria-live="polite">
      <strong>Pending step: edit approval</strong>
      <p>Waiting reason: the reviewed diff stays unapplied until you approve this exact change set.</p>
    </section>
    <p>{preview.goal}</p>
    <h3>Base revision</h3><code>{preview.head}</code>
    {#if preview.references?.length}
      <h3>Reviewed references</h3>
      {#each preview.references as reference}<p>{reference.path}:{reference.line} · {reference.text}</p>{/each}
    {/if}
    <h3>Exact proposed diff</h3>
    <pre data-reviewed-diff>{preview.diff}</pre>
    <p>Diff receipt: <code>{preview.diffDigest}</code></p>
    {#if preview.diagnostic}<p>Repair by {preview.model} for {preview.diagnostic.file} &middot; {preview.diagnostic.reason}</p>{/if}
    {#if preview.baseline}<p>Recreate the original files in a new worktree. Existing worktrees and the installed release remain untouched.</p>{/if}
    {#each preview.edits as edit}
      <h3>{edit.file} · line {edit.line}</h3>
      <pre class="before">Remove<br/>{edit.from}</pre>
      <pre data-proposed-edit>Add<br/>{edit.to}</pre>
    {/each}
    {#if preview.repairAttemptId}
      <button disabled={blocked} onclick={()=>run('abandonRepair',{id:preview.repairAttemptId})}>Mark repair attempt abandoned</button>
    {/if}
    <button disabled={blocked} onclick={()=>run('apply',{token:preview.token})}>Approve isolated edits</button>
    <button disabled={blocked} onclick={()=>preview=null}>Cancel</button>
  {/if}
  {#if applied}
    <p>Candidate worktree <code>{applied.directory}</code>. Record its location before leaving.</p>
    <h3>Reviewed criteria</h3><p>{applied.review.goal}</p>
    <p>Base revision: <code>{applied.review.head}</code></p>
    {#if applied.review.references?.length}
      <h3>Reviewed references</h3>
      {#each applied.review.references as reference}<p>{reference.path}:{reference.line} · {reference.text}</p>{/each}
    {/if}
    <h3>Exact approved diff</h3>
    <pre data-reviewed-diff>{applied.review.diff}</pre>
    <p>Diff receipt: <code>{applied.review.diffDigest}</code></p>
    <p>Checks cover Git whitespace, changed Svelte components, JavaScript syntax and the optional Foundry text assertion. The change_limits.rs predicate runs fixed boundary tests. The Phase 4 scheduler and report modules run a complete offline Cargo build and test suite inside Windows AppContainer. Other Rust files get whitespace checks only.</p>
    {#if applied.review.edits.some(e=>e.file.startsWith('desktop/trial-fixture/'))}
      <p>The disposable trial runs fixed Cargo acceptance tests in Windows AppContainer and compiles the changed Svelte component in Node permission mode. The verifiers do not contact providers or execute the installed application.</p>
    {/if}
    {#if applied.review.edits.some(e=>e.file.startsWith('experiments/p4-probe/'))}
      <p>Approving runs the edited synthetic crate in a temporary profile. The manifest, lockfile, test sections and unedited modules come from the reviewed build. Keep secrets out.</p>
    {/if}
    {#if applied.review.edits.some(e=>e.file==='experiments/p3-connectors/src/lib.rs')}
      <p>Approving runs the fixed Phase 3 crate with its pinned offline dependencies and tests inside Windows AppContainer. Its sources, lockfile and vendored inputs are read-only to the worker. This does not allow arbitrary crates or dependencies.</p>
    {/if}
    {#if applied.check}
      <section data-pending-step="check-approval" aria-live="polite">
        <strong>Pending step: independent check approval</strong>
        <p>Waiting reason: no verifier runs until you separately approve checks for this worktree and reviewed diff.</p>
      </section>
      <button disabled={blocked} onclick={()=>run('check',{token:applied.check})}>Approve candidate checks</button>
    {/if}
    {#if report?.ok && !report.verifiers}<p>{report.compiled} compiled or parsed &middot; {report.asserted} text assertions &middot; {report.native||0} native boundary cases</p>
      {#if report.crateTests}<p data-cargo>Offline Cargo build passed. {report.crateTests} tests passed in AppContainer.</p>{/if}
      {#if report.dependencyTests}<p data-dependency>Offline dependency-backed Cargo build passed. {report.dependencyTests} tests passed across {report.dependencyPackages} pinned packages in AppContainer.</p>{/if}
    {/if}
    {#if report}
      <h3>Verification receipt</h3>
      <p>Base revision: <code>{report.baseRevision}</code><br/>Exact diff digest: <code>{report.diffDigest}</code></p>
      {#each report.verifiers||[] as verifier}
        <details data-verifier={verifier.name}>
          <summary>{verifier.state} · {verifier.name}</summary>
          <p>Command: <code>{verifier.command}</code></p>
          <p>{verifier.output}</p>
          {#if verifier.tests}<p>{verifier.tests} Rust tests passed.</p>{/if}
          {#if verifier.compiled}<p>{verifier.compiled} Svelte component(s) compiled; {verifier.warnings} warnings.</p>{/if}
        </details>
      {/each}
      <h3>Failures</h3>
      {#each report.failures||[] as failure}
        <p data-verifier-failure>{failure.verifier}: {failure.reason}</p>
      {:else}<p>No verifier failures.</p>{/each}
      {#if report.baselineFailures?.length}
        <h3>Initial baseline failures</h3>
        {#each report.baselineFailures as failure}
          <p data-baseline-failure>{failure.check}: {failure.result} · {failure.evidence}</p>
        {/each}
      {/if}
      <h3>Skipped checks</h3>
      {#each report.skipped||[] as skipped}
        <p data-skipped-check>{skipped.name}: {skipped.reason}</p>
      {:else}<p>No checks were skipped.</p>{/each}
    {/if}
    {#if applied.repair}
      <p>Send the goal, original excerpt, selected references and up to three failed replacements with diagnostics to {selected?.name} locally. Review the result before applying it.</p>
      <button disabled={blocked||!selected} onclick={()=>run('repair',{token:applied.repair,refs,model:selected,classification:'internal'})}>Ask Bernard to repair</button>
    {/if}
    {#if applied.review.repairAttemptId && !applied.checkpoint}
      <button disabled={blocked} onclick={()=>run('abandonRepair',{id:applied.review.repairAttemptId})}>Mark repair attempt abandoned</button>
    {/if}
    {#if applied.checkpoint && !applied.review.baseline}<button disabled={blocked} onclick={()=>run('checkpoint',{token:applied.checkpoint})}>Approve local checkpoint</button>{/if}
    {#if applied.stage||trial}
      <h2>Native release rehearsal</h2>
      <p>Two temporary test programs only. Your installed AARVAK release and its data stay untouched.</p>
      {#if applied.stage}<button disabled={blocked} onclick={()=>run('stageTrial',{token:applied.stage})}>Approve temporary builds</button>{/if}
      {#if trial}
        <p>Selected slot &middot; {trial.active===1?'Candidate':'Original'}</p>
        <p>Original &middot; <code>{trial.digests[0]}</code><br/>Candidate &middot; <code>{trial.digests[1]}</code></p>
        {#if trial.token}
          <button disabled={blocked} onclick={()=>run(trial.active===1?'rollbackTrial':'promoteTrial',{token:trial.token})}>{trial.active===1?'Approve trial rollback':'Approve trial promotion'}</button>
        {/if}
      {/if}
    {/if}
    <button disabled={blocked} onclick={()=>{trial=null;applied=null;preview=null;report=null}}>Return to changes</button>
  {/if}
</main>
