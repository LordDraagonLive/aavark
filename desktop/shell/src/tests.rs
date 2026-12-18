use super::*;
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};
use winreg::enums::HKEY_CURRENT_USER;
static PROFILE: OnceLock<String> = OnceLock::new();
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
pub fn finished(app: tauri::AppHandle, ok: bool) {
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
     if(document.querySelector('[role=alert]'))throw Error()
     await pause()
   }
   throw Error()
 }
 const type=(el,value)=>{el.value=value;el.dispatchEvent(new Event('input',{bubbles:true}))}
 try{
   type(await wait('form input'),'fiXTUre')
   type(await wait('input[type=password]'),window.fixture)
   await pause()
   document.querySelector('form button').click()
   await wait('.overview [data-galaxy=personal]:enabled')
   const go=async selector=>{(await wait(selector+':enabled')).click();await pause()}
   await go('[data-page=chat]')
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
     for(let i=0;i<100;i++){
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
   await go('aside button:last-child')
   await wait('form input')
   for(let n=0;n<100;n++){
     if(await window.__TAURI__.core.invoke('status')==='login')break
     await pause()
   }
   await window.__TAURI__.core.invoke('finished',{ok:true})
 }catch{await window.__TAURI__.core.invoke('finished',{ok:false})}
})
"#;

#[test]
#[ignore = "opens hidden Windows WebView and uses installed local model"]
fn connected() -> Result<()> {
    let s = Sandbox::new()?;
    let password = hex::encode(fresh::<20>()?);
    auth::synthetic(&s.key()?, "Fixture", &password, 2)?;
    PROFILE.set(s.0.clone()).unwrap();
    PASSWORD.set(password).unwrap();
    let started = std::time::Instant::now();
    launch(s.1.clone())?;
    println!("Hidden end-to-end test elapsed: {:?}", started.elapsed());
    ensure(PASSED.load(Ordering::SeqCst) && account()?.unwrap().session().is_none())
}
pub static PASSWORD: OnceLock<String> = OnceLock::new();

pub fn driver() -> String {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let fixture =
        fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/synthetic.zip")).unwrap();
    assert!(fixture.len() < 4096);
    DRIVER.replace("ZIP_FIXTURE", &STANDARD.encode(fixture))
}
