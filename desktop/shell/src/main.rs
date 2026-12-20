#![windows_subsystem = "windows"]
mod auth;
mod windows;
use serde_json::{Value, json};
use std::{
    env,
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder, ipc::Channel};
use winreg::{RegKey, RegValue, enums::REG_BINARY};
use zeroize::Zeroizing;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
type Response<T> = std::result::Result<T, ()>;
fn ensure(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err("access denied".into())
    }
}
fn has_git_metadata(root: &Path) -> bool {
    fs::symlink_metadata(root.join(".git"))
        .is_ok_and(|metadata| metadata.file_type().is_dir() || metadata.file_type().is_file())
}
fn fresh<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| "random")?;
    Ok(bytes)
}
fn binary(key: &RegKey, name: &str, bytes: &[u8]) -> Result<()> {
    Ok(key.set_raw_value(
        name,
        &RegValue {
            bytes: bytes.to_vec(),
            vtype: REG_BINARY,
        },
    )?)
}
struct Link {
    owner: [u8; 32],
    token: [u8; 32],
    child: Child,
    stream: Channel<Value>,
}
impl Link {
    fn valid(&self) -> bool {
        account()
            .ok()
            .flatten()
            .is_some_and(|a| a.id == self.owner && a.session() == Some(self.token))
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        for _ in 0..50 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
    }
}
type Links = Arc<Mutex<Option<Link>>>;
struct Desktop {
    root: PathBuf,
    link: Links,
    _lock: File,
}

#[cfg(not(test))]
use auth::load as account;
#[cfg(test)]
use tests::account;

#[tauri::command]
fn status() -> Response<&'static str> {
    Ok(match account().map_err(|_| ())? {
        None => "setup",
        Some(a) if a.session().is_some() => "chat",
        _ => "login",
    })
}
#[tauri::command]
async fn authenticate(name: String, password: String, setup: bool) -> Response<()> {
    let password = Zeroizing::new(password);
    tauri::async_runtime::spawn_blocking(move || {
        if setup {
            #[cfg(not(test))]
            return auth::enrol(&name, &password).map_err(|_| ());
            #[cfg(test)]
            return Err(());
        }
        account()
            .map_err(|_| ())?
            .ok_or(())?
            .sign_in(&name, &password)
            .map_err(|_| ())
    })
    .await
    .map_err(|_| ())?
}
#[tauri::command]
async fn logout(state: State<'_, Desktop>) -> Response<()> {
    let link = state.link.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = link.lock().map_err(|_| ())?;
        let auth = account().map_err(|_| ())?.ok_or(())?;
        let result = auth.logout();
        guard.take();
        result.map_err(|_| ())
    })
    .await
    .map_err(|_| ())?
}

fn open(state: &Desktop, stream: Channel<Value>) -> Result<()> {
    let mut slot = state.link.lock().map_err(|_| "lock")?;
    ensure(slot.is_none())?;
    let user = account()?.ok_or("owner")?;
    let token = user.session().ok_or("login")?;
    let hello = user.handshake(&state.root, token)?;
    let local = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("profile")?);
    let executable = env::current_exe()?;
    let packaged = executable
        .ancestors()
        .nth(3)
        .ok_or("location")?
        .join("desktop");
    let desktop = if executable.parent().and_then(Path::file_name) == Some("bastion".as_ref()) {
        packaged.as_path()
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("desktop")?
    };
    let mut cmd = Command::new(desktop.join("target/debug/aarvak-chat.exe"));
    cmd.env_clear()
        .current_dir(desktop)
        .creation_flags(0x08000000);
    for key in [
        "SystemRoot",
        "COMSPEC",
        "USERPROFILE",
        "APPDATA",
        "TEMP",
        "TMP",
    ] {
        cmd.env(key, env::var_os(key).ok_or("environment")?);
    }
    cmd.env(
        "PATH",
        PathBuf::from(env::var_os("SystemRoot").ok_or("windows")?).join("System32"),
    )
    .env("LOCALAPPDATA", &local)
    .env("AARVAK_PG", local.join("Aarvak-P0-04/pgsql/bin"))
    .env(
        "AARVAK_NODE",
        local.join("Programs/Aarvak-Node/node-v26.15.0-win-x64/node.exe"),
    )
    .env("AARVAK_ROOT", &state.root)
    .env("AARVAK_DESKTOP", desktop)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    // An installed slot is immutable. Foundry stays bound to the launcher's
    // development checkout, separate from the selected release.
    let managed = local.join("Aarvak/Releases");
    if executable.starts_with(managed.join("releases")) {
        let root = PathBuf::from(fs::read_to_string(managed.join("checkout.path"))?);
        if root.is_absolute()
            && has_git_metadata(&root)
            && root.join("desktop/shell/tauri.conf.json").is_file()
            && root.join("AGENTS.md").is_file()
        {
            cmd.env("AARVAK_DEVELOPMENT_CHECKOUT", root);
        }
    }
    #[cfg(test)]
    if let Some(checkout) = env::var_os("AARVAK_TEST_CHECKOUT") {
        cmd.env("AARVAK_DEVELOPMENT_CHECKOUT", checkout);
    }
    #[cfg(test)]
    if env::var_os("AARVAK_REPAIR_HISTORY_TRIAL").is_some() {
        cmd.env("AARVAK_TEST_SEED_REPAIR_HISTORY", "1");
    }
    let mut child = cmd.spawn()?;
    let output = child.stdout.take().ok_or("pipe")?;
    writeln!(child.stdin.as_mut().ok_or("pipe")?, "{}", hello.as_str())?;
    let pid = child.id();
    *slot = Some(Link {
        owner: user.id,
        token,
        child,
        stream,
    });
    let links = state.link.clone();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(output);
        loop {
            let mut line = Vec::new();
            let read = reader.by_ref().take(8_388_608).read_until(b'\n', &mut line);
            let Ok(mut guard) = links.lock() else { break };
            let Some(current) = guard.as_ref() else { break };
            if current.child.id() != pid || current.token != token {
                break;
            }
            if !current.valid() {
                let _ = current.stream.send(json!({"op":"locked"}));
                guard.take();
                break;
            }
            if read.is_err() || line.last() != Some(&b'\n') {
                let _ = current.stream.send(json!({"op":"error"}));
                guard.take();
                break;
            }
            let frame = serde_json::from_slice(&line).unwrap_or(json!({"op":"error"}));
            if current.stream.send(frame).is_err() {
                guard.take();
                break;
            }
        }
    });
    Ok(())
}

#[tauri::command]
fn connect(state: State<'_, Desktop>, stream: Channel<Value>) -> Response<()> {
    open(&state, stream).map_err(|_| ())
}
#[tauri::command]
fn chat(state: State<'_, Desktop>, frame: Value) -> Response<()> {
    let mut guard = state.link.lock().map_err(|_| ())?;
    let link = guard.as_mut().ok_or(())?;
    if !matches!(
        frame["op"].as_str(),
        Some("select" | "models" | "choose" | "send" | "older" | "cancel" | "library")
    ) || !link.valid()
    {
        return Err(());
    }
    let line = frame.to_string();
    if line.len() > 1_000_000 || (frame["op"] != "library" && line.len() > 32000) {
        return Err(());
    }
    writeln!(link.child.stdin.as_mut().ok_or(())?, "{line}").map_err(|_| ())
}
fn launch(root: PathBuf) -> Result<()> {
    fs::create_dir_all(&root)?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join("desktop.lock"))?;
    file.try_lock().map_err(|_| "already open")?;
    let link: Links = Arc::default();
    let monitor = Arc::downgrade(&link);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let Some(links) = monitor.upgrade() else {
                break;
            };
            if let Ok(mut guard) = links.lock() {
                if let Some(live) = guard.as_ref() {
                    if !live.valid() {
                        let _ = live.stream.send(json!({"op":"locked"}));
                        guard.take();
                    }
                }
            }
        }
    });
    let view = root.join("TauriView");
    let app = tauri::Builder::default();
    #[cfg(test)]
    let app = app.any_thread();
    #[cfg(test)]
    let app = app.invoke_handler(tauri::generate_handler![
        status,
        authenticate,
        connect,
        chat,
        logout,
        tests::finished
    ]);
    #[cfg(not(test))]
    let app = app.invoke_handler(tauri::generate_handler![
        status,
        authenticate,
        connect,
        chat,
        logout
    ]);
    app.manage(Desktop {
        root,
        link,
        _lock: file,
    })
    .setup(move |app| {
        let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
            .title("AARVAK")
            .inner_size(1024., 700.)
            .min_inner_size(730., 520.)
            .center()
            .data_directory(view)
            .incognito(true)
            .disable_drag_drop_handler()
            .devtools(false)
            .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
            .on_navigation(|url| {
                matches!(url.scheme(), "http" | "https")
                    && url.host_str() == Some("tauri.localhost")
                    && matches!(url.path(), "/" | "/index.html")
            });
        #[cfg(test)]
        let builder = builder.visible(false).initialization_script(format!(
            "window.fixture={:?};{}",
            tests::PASSWORD.get().unwrap(),
            tests::driver()
        ));
        builder.build()?;
        Ok(())
    })
    .on_window_event(|window, event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            if let Ok(mut slot) = window.state::<Desktop>().link.lock() {
                slot.take();
            }
        }
    })
    .build(tauri::generate_context!())?
    .run_return(|_, _| {});
    Ok(())
}

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() == 3 && args[1] == "--enrol" {
        std::process::exit(if auth::commit(&args[2]).is_ok() { 0 } else { 1 })
    }
    if args.len() != 1 || windows::admin() {
        windows::message("Open AARVAK normally with your Windows account.");
        return;
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        if launch(PathBuf::from(local).join("Aarvak/Chat")).is_ok() {
            return;
        }
    }
    windows::message(
        "Could not open AARVAK. Close any other instance and check your Windows profile.",
    );
}

#[cfg(test)]
mod tests;
