use super::*;
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};
use winreg::enums::HKEY_CURRENT_USER;
static PROFILE: OnceLock<String> = OnceLock::new();
static PROJECT_PATH: OnceLock<String> = OnceLock::new();
static PASSED: AtomicBool = AtomicBool::new(false);
struct Sandbox(String, PathBuf);
impl Sandbox {
    fn new() -> Result<Self> {
        let id = hex::encode(fresh::<16>()?);
        let root = env::temp_dir().join(format!("aarvak-fixture-{id}"));
        fs::create_dir(&root)?;
        Ok(Self(format!(r"Software\Aarvak-Fixture-{id}"), root))
    }
    fn key(&self) -> Result<RegKey> {
        Ok(RegKey::predef(HKEY_CURRENT_USER).create_subkey(&self.0)?.0)
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&self.0);
        for _ in 0..50 {
            if fs::remove_dir_all(&self.1).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        eprintln!("Fixture directory cleanup incomplete");
    }
}
#[test]
fn git_worktree_metadata_accepts_file_or_directory() -> Result<()> {
    let sandbox = Sandbox::new()?;
    let marker = sandbox.1.join(".git");
    fs::create_dir(&marker)?;
    assert!(has_git_metadata(&sandbox.1));
    fs::remove_dir(&marker)?;
    fs::write(
        &marker,
        "gitdir: C:/synthetic/repository/.git/worktrees/checkout\n",
    )?;
    assert!(has_git_metadata(&sandbox.1));
    fs::remove_file(&marker)?;
    assert!(!has_git_metadata(&sandbox.1));
    Ok(())
}
pub fn account() -> Result<Option<auth::Account>> {
    let path = PROFILE.get().ok_or("no test profile")?;
    Ok(Some(auth::fixture(
        RegKey::predef(HKEY_CURRENT_USER).create_subkey(path)?.0,
    )?))
}
#[test]
fn credentials_and_recovery() -> Result<()> {
    for version in [1, 2] {
        let s = Sandbox::new()?;
        let key = s.key()?;
        let password = hex::encode(fresh::<20>()?) + "x";
        auth::synthetic(&key, "Fixture", &password, version)?;
        let a = auth::fixture(s.key()?)?;
        assert!(a.session().is_none());
        assert!(a.sign_in("Other", &password).is_err());
        assert!(a.sign_in("Fixture", &password.to_uppercase()).is_err());
        a.sign_in("Fixture", &password)?;
        let t = a.session().unwrap();
        let hello = a.handshake(&s.1, t)?;
        let restored = auth::fixture(s.key()?)?;
        assert!(restored.session() == Some(t));
        restored.sign_in("fIXture", &password)?;
        let next = restored.session().unwrap();
        assert!(a.handshake(&s.1, t).is_err());
        assert!(restored.handshake(&s.1, next)? == hello);
        let id = hex::encode(a.id);
        fs::create_dir(s.1.join(&id))?;
        let field = format!("Chat.v1.{id}");
        key.delete_value(&field)?;
        assert!(a.handshake(&s.1, next).is_err());
        assert!(key.get_raw_value(&field).is_err());
        binary(&key, &field, b"bad")?;
        assert!(a.handshake(&s.1, next).is_err());
        a.logout()?;
        assert!(restored.session().is_none());
        binary(&key, "Session.v1", b"bad")?;
        assert!(a.session().is_none());
        binary(&key, "Fixture", b"bad")?;
        assert!(auth::fixture(s.key()?).is_err());
    }
    Ok(())
}

#[test]
#[ignore = "requires an external disposable credential fixture"]
fn compatibility() -> Result<()> {
    let id = env::var("AARVAK_COMPAT_ID")?;
    ensure(id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let path = format!(r"Software\Aarvak-Compat-{id}");
    let key = RegKey::predef(HKEY_CURRENT_USER).create_subkey(path)?.0;
    let a = auth::fixture(key)?;
    let s = Sandbox::new()?;
    let token = a.session().ok_or("session")?;
    let hello = a.handshake(&s.1, token)?;
    use sha2::{Digest, Sha256};
    ensure(
        hex::encode(Sha256::digest(hello.to_ascii_uppercase().as_bytes()))
            == env::var("AARVAK_COMPAT_HASH")?,
    )?;
    a.logout()?;
    a.sign_in("fiXTUre", &env::var("AARVAK_COMPAT_PASS")?)?;
    ensure(a.handshake(&s.1, a.session().ok_or("resume")?)? == hello)
}

#[tauri::command]
pub fn finished(app: tauri::AppHandle, ok: bool, step: Option<usize>, message: Option<String>) {
    if !ok {
        eprintln!("WebView stopped at approval step {step:?}: {message:?}");
    }
    PASSED.store(ok, Ordering::SeqCst);
    app.get_webview_window("main").unwrap().close().unwrap();
}
pub const DRIVER: &str = r#"
window.addEventListener('DOMContentLoaded',async()=>{
 const pause=()=>new Promise(r=>setTimeout(r,100))
 const wait=async selector=>{
   for(let i=0;i<1200;i++){
     const el=document.querySelector(selector)
     if(el)return el
     const alert=document.querySelector('[role=alert]')
     if(alert)throw Error(alert.textContent)
     await pause()
   }
   throw Error('Timed out waiting for '+selector)
 }
 let step=0
 const type=(el,value)=>{el.value=value;el.dispatchEvent(new Event('input',{bubbles:true}))}
 try{
   type(await wait('form input'),'fiXTUre')
   type(await wait('input[type=password]'),window.fixture)
   await pause()
   document.querySelector('form button').click()
   await wait('.overview [data-galaxy=personal]:enabled')
   const go=async selector=>{(await wait(selector+':enabled')).click();await pause()}
   await go('[data-page=chat]')
   await go('.model-picker')
   await go('.models[open] .choice[aria-pressed=true]')
   await wait('.models:not([open])')
   const level=await wait('.classification select')
   level.value='internal'
   level.dispatchEvent(new Event('change',{bubbles:true}))
   await pause()
   type(await wait('textarea:enabled'),'Reply only with 5')
   await pause()
   document.querySelector('.box button').click()
   await wait('section .user + strong + p')
   await wait('textarea:enabled')
   const reply=await wait('section .user + strong + p')
   if(!reply.innerText.trim() || reply.innerText.startsWith('No local'))throw Error()
   type(await wait('textarea:enabled'),'Private draft')
   await go('[data-page=home]')
   await go('[data-galaxy=helagen]')
   await go('[data-page=chat]')
   if((await wait('textarea:enabled')).value)throw Error('draft scope')
   await wait('textarea:enabled')
   if(document.querySelector('.user'))throw Error()
   const press=async label=>{
     step++
     for(let i=0;i<900;i++){
       const b=Array.from(document.querySelectorAll('button:enabled')).find(x=>x.innerText.trim().startsWith(label))
       if(b){b.click();await pause();return}
       await pause()
     }
     throw Error(label)
   }
   await press('Memory Manager')
   await press('New memory')
   type(await wait('.library textarea'),'Original fixture')
   await press('Save memory')
   await press('Edit')
   type(await wait('.library textarea'),'Corrected fixture')
   await press('Save memory')
   await press('Versions')
   await wait('.library .card')
   if(document.querySelectorAll('.card').length!==2)throw Error()
   for(const zipped of [false,true]){
   await press('Import ChatGPT')
   const f=await wait('input[type=file]')
   const entry=(parent,txt)=>({parent,message:{author:{role:'user'},content:{content_type:'text',parts:[txt]}}})
   const data=[{id:'example',title:'Sample',current_node:'two',mapping:{one:entry(null,'Do not import'),two:entry('one','<b>Selected</b>')}}]
   const transfer=new DataTransfer()
   transfer.items.add(zipped?
     new File([Uint8Array.from(atob('ZIP_FIXTURE'),c=>c.charCodeAt(0))],'export.zip'):
     new File([JSON.stringify(data)],'conversations.json'))
   f.files=transfer.files
   f.dispatchEvent(new Event('change',{bubbles:true}))
   await press('Sample')
   const boxes=document.querySelectorAll('input[type=checkbox]')
   if(boxes.length!==2 || boxes[0].checked || boxes[1].checked)throw Error()
   boxes[1].click()
   await press('Review selection')
   if(document.body.innerText.includes('Do not import'))throw Error()
   await press('Import into')
   await wait('.card .text')
   if(document.querySelectorAll('.card').length!==1||document.querySelector('.card .text').textContent!=='<b>Selected</b>'||document.querySelector('.card b'))throw Error()
   if(zipped && !document.querySelector('[role=status]').textContent.includes('Skipped 1'))throw Error()
   }
   await press('Make memory')
   await press('Save memory')
   await press('Open source')
   await wait('.card .text')
   await go('button.scope')
   await go('[data-switch=personal]')
   await go('[data-page=chat]')
   if((await wait('textarea:enabled')).value!=='Private draft')throw Error('missing draft')
   await press('Memory Manager')
   await wait('.empty')
   await press('ChatGPT archive')
   await wait('.empty')
   if(document.querySelector('aside').innerText.includes('The Foundry'))throw Error('scope')
   await go('button.scope')
   await go('[data-switch=development]')
   await go('[data-page=chat]')
   await press('The Foundry')
   if((await wait('.foundry [data-browse]')).textContent.trim()!==EXPECTED_LABEL)throw Error('label')
   const activeProject=await wait('.foundry [data-project-selector]')
   if(activeProject.options.length!==1||activeProject.selectedOptions[0].textContent!=='AARVAK')throw Error('default project')
   const defaultGrants=document.querySelectorAll('.foundry fieldset input[type=checkbox]')
   if(defaultGrants.length!==3||!Array.from(defaultGrants).every(x=>x.checked))throw Error('AARVAK grants')
   ;(await wait('.foundry details summary')).click()
   await pause()
   type(await wait('.foundry input[maxlength="64"]'),'Synthetic checkout')
   type(await wait('.foundry input[maxlength="4096"]'),PROJECT_PATH)
   await press('Register project')
   const waitIdle=async()=>{
     for(let i=0;i<1200;i++){
       await pause()
       const status=document.querySelector('.foundry [role=status]').textContent
       if(status!=='Working...'){
         await pause()
         if(document.querySelector('.foundry [role=status]').textContent!=='Working...')return
       }
     }
     throw Error('Foundry request timeout')
   }
   await waitIdle()
   if(activeProject.options.length!==2||activeProject.selectedOptions[0].textContent!=='Synthetic checkout')throw Error('registered project')
   const newGrants=document.querySelectorAll('.foundry fieldset input[type=checkbox]')
   if(newGrants.length!==3||Array.from(newGrants).some(x=>x.checked))throw Error('new project default grants')
   await press('Browse project files')
   let denied=false
   for(let i=0;i<1200;i++){
     if(document.querySelector('.foundry [role=status]').textContent.includes('has not granted')){denied=true;break}
     await pause()
   }
   if(!denied)throw Error('read denial')
   newGrants[0].click()
   await waitIdle()
   await press('Browse project files')
   const projectFiles=await wait('.foundry [data-project-file]')
   for(let i=0;i<1200&&!Array.from(projectFiles.options).some(x=>x.value==='README.md');i++)await pause()
   if(!Array.from(projectFiles.options).some(x=>x.value==='src/lib.rs'))throw Error('registered project files')
   const taskManager=await wait('.foundry [data-task-manager]')
   const taskForm=Array.from(taskManager.querySelectorAll('details')).find(x=>x.querySelector('summary')?.textContent.includes('Create a development task'))
   if(!taskForm)throw Error('task form')
   taskForm.querySelector('summary').click()
   type(taskForm.querySelector('input[maxlength="120"]'),'Synthetic first task')
   type(taskForm.querySelector('textarea[maxlength="2000"]'),'Persist plan, progress and an independent snapshot.')
   await press('Create task')
   await wait('.foundry [data-active-task]')
   const firstTaskId=document.querySelector('.foundry [data-active-task]').getAttribute('data-active-task')
   type(document.querySelector('.foundry [data-active-task] textarea[maxlength="4000"]'),'Synthetic progress survives restart.')
   const saveProgress=Array.from(taskManager.querySelectorAll('button')).find(x=>x.innerText.trim()==='Save progress')
   for(let i=0;i<1200&&saveProgress.disabled;i++)await pause()
   if(saveProgress.disabled)throw Error('progress input was not accepted')
   saveProgress.click()
   await waitIdle()
   await press('Save progress checkpoint')
   await waitIdle()
   if(!Array.from(taskManager.querySelectorAll('details summary')).some(x=>x.textContent.includes('Synthetic first task')))throw Error('task progress checkpoint')
   const firstTaskRow=taskManager.querySelector('[data-task-id="'+firstTaskId+'"]')
   if(!firstTaskRow)throw Error('saved task')
   firstTaskRow.querySelector('summary').click()
   await pause()
   firstTaskRow.querySelector('button').click()
   await waitIdle()
   if(!taskManager.innerText.includes('Synthetic progress survives restart.'))throw Error('task activity: '+taskManager.innerText+' · status: '+document.querySelector('.foundry [role=status]').textContent)
   Array.from(firstTaskRow.querySelectorAll('button')).find(x=>x.innerText.startsWith('Mark blocked')).click()
   await waitIdle()
   Array.from(firstTaskRow.querySelectorAll('button')).find(x=>x.innerText.startsWith('Open or resume')).click()
   await waitIdle()
   await wait('.foundry [data-active-task="'+firstTaskId+'"]')
   if(!taskForm.open)taskForm.querySelector('summary').click()
   type(taskForm.querySelector('input[maxlength="120"]'),'Synthetic second active task')
   type(taskForm.querySelector('textarea[maxlength="2000"]'),'Remain active alongside the first task.')
   await press('Create task')
   await wait('.foundry [data-active-task]')
   const secondTaskId=document.querySelector('.foundry [data-active-task]').getAttribute('data-active-task')
   await wait('.foundry [data-task-id="'+secondTaskId+'"]')
   await pause()
   const activeTaskRows=Array.from(taskManager.querySelectorAll('[data-task-id]'))
   if(secondTaskId===firstTaskId||activeTaskRows.length!==2)throw Error('multiple active tasks: '+activeTaskRows.length+' rows, selected '+secondTaskId)
   const cancelFirst=Array.from(firstTaskRow.querySelectorAll('button')).find(x=>x.innerText.startsWith('Cancel task'))
   if(!cancelFirst)throw Error('cancel action')
   cancelFirst.click()
   await waitIdle()
   if(document.querySelector('.foundry [data-active-task]')?.getAttribute('data-active-task')!==secondTaskId)throw Error('cancelled unrelated active task')
   window.confirm=()=>true
   Array.from(firstTaskRow.querySelectorAll('button')).find(x=>x.innerText.startsWith('Remove task record')).click()
   await waitIdle()
   if(taskManager.querySelector('[data-task-id="'+firstTaskId+'"]'))throw Error('task record removal')
   if(!Array.from(taskManager.querySelectorAll('details summary')).some(x=>x.textContent.includes('Synthetic first task')&&x.textContent.includes('task record removed')))throw Error('checkpoint retention after removal')
   activeProject.value='00000000000000000000000000000001'
   activeProject.dispatchEvent(new Event('change',{bubbles:true}))
   await waitIdle()
   await press('Repair history and checkpoints')
   await waitIdle()
   if(!document.querySelector('.foundry [data-repair-history]'))throw Error('History not loaded: '+document.querySelector('.foundry [role=status]').textContent)
   const history=document.querySelector('.foundry').innerText
   if(!history.includes('Repair attempts and evidence'))throw Error('repair history panel')
   if(HISTORY_TRIAL){
     const attempt=document.querySelector('.foundry [data-repair-attempt]')
     if(!attempt)throw Error('No fixture attempt in selected project')
     attempt.querySelector('summary').click()
     await pause()
     if(!attempt.innerText.includes('blocked')||!attempt.innerText.includes('Synthetic failing check'))throw Error('repair attempt record')
     const input=Array.from(attempt.querySelectorAll('details')).find(x=>x.querySelector('summary')?.textContent==='Full model input')
     const output=Array.from(attempt.querySelectorAll('details')).find(x=>x.querySelector('summary')?.textContent==='Full model output')
     if(!input||!output)throw Error('repair input/output panel')
     input.querySelector('summary').click()
     output.querySelector('summary').click()
     await pause()
     if(!input.innerText.includes('SYNTHETIC_HISTORY_INPUT')||!output.innerText.includes('SYNTHETIC_HISTORY_OUTPUT'))throw Error('repair evidence content')
   }else if(!history.includes('No repair attempts yet.'))throw Error('empty repair history panel')
   await go('.foundry [data-browse]')
   const defaultFiles=await wait('.foundry [data-project-file]')
   if(!Array.from(defaultFiles.options).some(x=>x.value==='README.md'))throw Error('default README')
   defaultFiles.value='README.md'
   defaultFiles.dispatchEvent(new Event('change',{bubbles:true}))
   await pause()
   await press('Read committed file')
   if(!(await wait('.foundry textarea[readonly]')).value.includes('AARVAK'))throw Error('snapshot')
   type(await wait('.foundry input[maxlength="96"]'),'R26-A.03')
   await press('Find references')
   await wait('.foundry .hit')
   if(CRATE_TRIAL){
     step=200
     const file=await wait('.foundry [data-project-file]:enabled')
     file.value='experiments/p4-probe/src/delegation.rs'
     file.dispatchEvent(new Event('change',{bubbles:true}))
     await pause()
     await press('Read committed file')
     const src=await wait('.foundry textarea[readonly]')
     const line=src.value.split('\n').find(s=>s.includes('>= SLOTS'))
     if(!line)throw Error('scheduler source')
     const [goal,original,replacement]=document.querySelectorAll('.foundry textarea[data-edit-fragment]')
     type(goal,'Repair the scheduler capacity regression. Replace only the comparison after count().')
     type(original,line)
     type(replacement,'> SLOTS')
     await go('.foundry [aria-label="Confirm reviewed requirements"]')
     await press('Add or replace file change')
     await press('Review change set')
     await press('Approve isolated edits')
     await press('Approve candidate checks')
     await press('Ask Bernard to repair')
     const proposed=await wait('.foundry pre[data-proposed-edit]')
     if(proposed.textContent.replace(/^Add/,'').trim()!=='>= SLOTS')throw Error('wrong comparison')
     await press('Approve isolated edits')
     await press('Approve candidate checks')
     if(!(await wait('.foundry [data-cargo]')).textContent.includes('4 tests passed'))throw Error('crate')
     await press('Approve local checkpoint')
     await press('Repair history and checkpoints')
     await wait('.foundry [data-source-checkpoint]')
     if(!document.querySelector('.foundry [role=status]'))throw Error('checkpoint')
   }
   if(DEPENDENCY_TRIAL){
     step=300
     const file=await wait('.foundry [data-project-file]:enabled')
     file.value='experiments/p3-connectors/src/lib.rs'
     file.dispatchEvent(new Event('change',{bubbles:true}))
     await pause()
     await press('Read committed file')
     const src=await wait('.foundry textarea[readonly]')
     const line=src.value.split('\n').find(s=>s.includes('!s.is_empty()'))
     if(!line)throw Error('dependency source')
     const [goal,original,replacement]=document.querySelectorAll('.foundry textarea[data-edit-fragment]')
     type(goal,'Repair the identifier validation regression in the selected fragment. Preserve the surrounding checks.')
     type(original,line)
     type(replacement,line.replace('!s.is_empty()','s.is_empty()'))
     await go('.foundry [aria-label="Confirm reviewed requirements"]')
     await press('Add or replace file change')
     await press('Review change set')
     await press('Approve isolated edits')
     await press('Approve candidate checks')
     await press('Ask Bernard to repair')
     const proposed=await wait('.foundry pre[data-proposed-edit]')
     if(proposed.textContent.replace(/^Add/,'').trim()==='s.is_empty()')throw Error('repeated broken predicate')
     await press('Approve isolated edits')
     await press('Approve candidate checks')
     const result=await wait('.foundry [data-dependency]')
     if(!result.textContent.includes('12 tests passed')||!result.textContent.includes('21 pinned packages'))throw Error('dependency suite')
     await press('Approve local checkpoint')
     await press('Repair history and checkpoints')
     await wait('.foundry [data-source-checkpoint]')
     if(!document.querySelector('.foundry [role=status]'))throw Error('dependency checkpoint')
     const attempt=await wait('.foundry [data-repair-attempt]')
     if(!attempt.innerText.includes('checkpointed')||!attempt.innerText.includes('Failure evidence'))throw Error('repair evidence record')
     const input=Array.from(attempt.querySelectorAll('details')).find(x=>x.querySelector('summary')?.textContent==='Full model input')
     const output=Array.from(attempt.querySelectorAll('details')).find(x=>x.querySelector('summary')?.textContent==='Full model output')
     if(!input||!output)throw Error('repair input/output panel')
     input.querySelector('summary').click()
     output.querySelector('summary').click()
     await pause()
     if(!input.innerText.includes('Owner criteria')||!output.innerText.trim())throw Error('repair input/output evidence')
   }
   if(NATIVE_TRIAL){
     step=100
     const file=await wait('.foundry [data-project-file]:enabled')
     file.value='desktop/src/change_limits.rs'
     file.dispatchEvent(new Event('change',{bubbles:true}))
     await pause()
     await press('Read committed file')
     const src=await wait('.foundry textarea[readonly]')
     const line=src.value.split('\n').find(s=>s.includes('files >= 1'))
     if(!line)throw Error('predicate source')
     const [goal,original,replacement]=document.querySelectorAll('.foundry textarea[data-edit-fragment]')
     type(goal,'Accept one through eight files inclusive, no more than 64000 bytes. Keep files > 0 unchanged. Return only the Rust comparison expression with spaces, no parentheses or semicolon.')
     type(original,line)
     type(replacement,'    files > 0 && files < 8 && bytes <= 64000')
     await go('.foundry [aria-label="Confirm reviewed requirements"]')
     await press('Add or replace file change')
     await press('Review change set')
     await press('Approve isolated edits')
     await press('Approve candidate checks')
     await press('Ask Bernard to repair')
     await press('Approve isolated edits')
     await press('Approve candidate checks')
     await press('Approve local checkpoint')
     await press('Approve temporary builds')
     await press('Approve trial promotion')
     await press('Approve trial rollback')
     for(let n=0;n<100 && !document.querySelector('.foundry [role=status]').textContent.includes('Rollback verified');n++)await pause()
     if(!document.querySelector('.foundry [role=status]').textContent.includes('Rollback verified'))throw Error('rollback')
   }
   await go('aside button:last-child')
   await wait('form input')
   for(let n=0;n<100;n++){
     if(await window.__TAURI__.core.invoke('status')==='login')break
     await pause()
   }
   await window.__TAURI__.core.invoke('finished',{ok:true})
 }catch(e){await window.__TAURI__.core.invoke('finished',{ok:false,step,message:String(e)})}
})
"#;

#[test]
#[ignore = "opens hidden Windows WebView and uses installed local model"]
fn connected() -> Result<()> {
    let s = Sandbox::new()?;
    let project = s.1.join("registered-checkout");
    fs::create_dir_all(project.join("src"))?;
    fs::write(project.join("README.md"), "Synthetic registered project\n")?;
    fs::write(
        project.join("src/lib.rs"),
        "pub fn fixture() -> bool { true }\n",
    )?;
    fixture_git(&project, &["init"])?;
    fixture_git(&project, &["add", "README.md", "src/lib.rs"])?;
    fixture_git(
        &project,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-m",
            "synthetic fixture",
        ],
    )?;
    PROJECT_PATH
        .set(project.to_string_lossy().into_owned())
        .map_err(|_| "duplicate project fixture")?;
    let password = hex::encode(fresh::<20>()?);
    auth::synthetic(&s.key()?, "Fixture", &password, 2)?;
    PROFILE.set(s.0.clone()).unwrap();
    PASSWORD.set(password).unwrap();
    let started = std::time::Instant::now();
    launch(s.1.clone())?;
    println!("Hidden end-to-end test elapsed: {:?}", started.elapsed());
    ensure(PASSED.load(Ordering::SeqCst) && account()?.unwrap().session().is_none())
}

fn fixture_git(root: &Path, args: &[&str]) -> Result<()> {
    let status = std::process::Command::new(r"C:\Program Files\Git\cmd\git.exe")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "NUL")
        .args(args)
        .current_dir(root)
        .status()?;
    if !status.success() {
        return Err("synthetic Git fixture failed".into());
    }
    Ok(())
}

pub static PASSWORD: OnceLock<String> = OnceLock::new();

pub fn driver() -> String {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let fixture =
        fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/synthetic.zip")).unwrap();
    assert!(fixture.len() < 4096);
    let check: serde_json::Value =
        serde_json::from_str(include_str!("../../foundry.check.json")).unwrap();
    let expected = check["contains"].as_str().unwrap();
    assert!(
        expected.len() <= 50
            && expected
                .bytes()
                .all(|b| b.is_ascii_alphabetic() || b == b' ')
    );
    let native = env::var_os("AARVAK_NATIVE_TRIAL").is_some_and(|v| {
        let root = PathBuf::from(v);
        root.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("candidate-"))
            && root.join("desktop/shell") == Path::new(env!("CARGO_MANIFEST_DIR"))
            && root.join(".git").is_dir()
    });
    if env::var_os("AARVAK_NATIVE_TRIAL").is_some() {
        assert!(native)
    }
    let crate_trial = native && env::var_os("AARVAK_CRATE_TRIAL").is_some();
    let dependency_trial = native && env::var_os("AARVAK_DEPENDENCY_TRIAL").is_some();
    if env::var_os("AARVAK_DEPENDENCY_TRIAL").is_some() {
        assert!(native)
    }
    let history_trial = env::var_os("AARVAK_REPAIR_HISTORY_TRIAL").is_some();
    assert!(!(crate_trial && dependency_trial));
    DRIVER
        .replace("CRATE_TRIAL", if crate_trial { "true" } else { "false" })
        .replace(
            "DEPENDENCY_TRIAL",
            if dependency_trial { "true" } else { "false" },
        )
        .replace(
            "NATIVE_TRIAL",
            if native && !crate_trial && !dependency_trial {
                "true"
            } else {
                "false"
            },
        )
        .replace(
            "HISTORY_TRIAL",
            if history_trial { "true" } else { "false" },
        )
        .replace("ZIP_FIXTURE", &STANDARD.encode(fixture))
        .replace(
            "PROJECT_PATH",
            &serde_json::to_string(PROJECT_PATH.get().unwrap()).unwrap(),
        )
        .replace("EXPECTED_LABEL", &check["contains"].to_string())
}
