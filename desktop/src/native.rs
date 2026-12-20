//! Compile only a bounded predicate in a fixed harness. Never execute project source.
use super::*;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Stdio,
};
use tokio::process::Command;
pub const FILE: &str = "desktop/src/change_limits.rs";
const PREFIX: &str = "pub fn fits(files: usize, bytes: usize) -> bool {";
const HARNESS: &str = r#"
fn main(){
    for files in 0..=10 {
        for bytes in [0,1,63999,64000,64001,usize::MAX] {
            let actual=fits(files,bytes);
            let expected=(1..=8).contains(&files) && bytes<=64000;
            if actual!=expected{
                println!("files={files}, bytes={bytes}, expected={expected}, actual={actual}");
                std::process::exit(12);
            }
        }
    }
    println!("PASS 66");
}
"#;

fn predicate(source: &str) -> Option<String> {
    let body = source
        .trim()
        .strip_prefix(PREFIX)?
        .strip_suffix('}')?
        .trim();
    let words: Vec<_> = body.split_ascii_whitespace().collect();
    if !matches!(words.len(), 3 | 7 | 11 | 15 | 19) {
        return None;
    }
    for (i, word) in words.iter().enumerate() {
        let valid = match i % 4 {
            0 => matches!(*word, "files" | "bytes"),
            1 => matches!(*word, ">" | ">=" | "<" | "<=" | "==" | "!="),
            2 => word.parse::<usize>().is_ok_and(|n| n.to_string() == *word),
            _ => matches!(*word, "&&" | "||"),
        };
        if !valid {
            return None;
        }
    }
    Some(words.join(" "))
}
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn child(bin: &Path, cwd: &Path) -> Result<Command> {
    let system = env::var_os("SystemRoot").ok_or("system")?;
    let mut cmd = Command::new(bin);
    cmd.env_clear()
        .env("SystemRoot", &system)
        .env("WINDIR", &system)
        .env("PATH", PathBuf::from(system).join("System32"))
        .env("TEMP", cwd)
        .env("TMP", cwd)
        .current_dir(cwd)
        .creation_flags(0x08000000)
        .kill_on_drop(true)
        .stdin(Stdio::null());
    Ok(cmd)
}
pub async fn check(root: &Path, source: &str) -> Result<Value> {
    compile(root, source, None).await
}
async fn compile(root: &Path, source: &str, export: Option<&Path>) -> Result<Value> {
    let Some(body) = predicate(source) else {
        return Ok(
            json!({"ok":false,"file":FILE,"line":2,"reason":"Only simple comparisons of files or bytes with integers, separated by spaces and joined with && or ||, can run."}),
        );
    };
    let rustc = PathBuf::from(env::var_os("USERPROFILE").ok_or("profile")?)
        .join(".rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/rustc.exe");
    let dir = root.join(format!("probe-{}", foundry::nonce()));
    fs::create_dir(&dir)?;
    let _cleanup = Scratch(dir.clone());
    let input = format!("{PREFIX}\n{body}\n}}\n{HARNESS}");
    fs::write(dir.join("probe.rs"), input)?;
    let msvc = Path::new(
        "C:/Program Files (x86)/Microsoft Visual Studio/18/BuildTools/VC/Tools/MSVC/14.52.37025",
    );
    let sdk = Path::new("C:/Program Files (x86)/Windows Kits/10/Lib/10.0.26100.0");
    let libs = env::join_paths([
        msvc.join("lib/x64"),
        sdk.join("ucrt/x64"),
        sdk.join("um/x64"),
    ])?;
    let build = timeout(
        Duration::from_secs(45),
        child(&rustc, &dir)?
            .env("LIB", libs)
            .arg(format!(
                "-Clinker={}",
                msvc.join("bin/Hostx64/x64/link.exe").display()
            ))
            .args([
                "--edition=2024",
                "-C",
                "debuginfo=0",
                "probe.rs",
                "-o",
                "probe.exe",
            ])
            .output(),
    )
    .await??;
    if !build.status.success() {
        #[cfg(test)]
        eprintln!(
            "Rust compiler: {}",
            String::from_utf8_lossy(&build.stderr)
                .chars()
                .take(450)
                .collect::<String>()
        );
        return Err("native compiler unavailable".into());
    }
    let run = timeout(
        Duration::from_secs(5),
        child(&dir.join("probe.exe"), &dir)?.output(),
    )
    .await??;
    let report = std::str::from_utf8(&run.stdout)?.trim();
    match run.status.code() {
        Some(0) if report == "PASS 66" => {
            if let Some(path) = export {
                let binary = fs::read(dir.join("probe.exe"))?;
                let mut output = fs::File::create_new(path)?;
                output.write_all(&binary)?;
                output.sync_all()?;
                fs::File::create_new(path.with_extension("rs"))?.write_all(source.as_bytes())?;
            }
            Ok(json!({"ok":true,"native":66}))
        }
        Some(12) if report.starts_with("files=") && report.len() < 160 => {
            Ok(json!({"ok":false,"file":FILE,"line":2,"reason":report}))
        }
        _ => Err("probe failed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_code() {
        let source = include_str!("change_limits.rs");
        assert!(predicate(source).is_some());
        for text in [
            "std::process::exit(0)",
            "files > 0;",
            "true",
            "bytes > 1 /* x */",
            "files >= 1 || include!(\"x\")",
            "files >= 1 } fn main() {",
        ] {
            assert!(predicate(&format!("{PREFIX}{text}}}")).is_none())
        }
    }
    #[tokio::test]
    async fn changed_candidate_cannot_promote_or_block_recovery() -> Result<()> {
        let path = env::temp_dir().join(format!("aarvak-fixture-{}", foundry::nonce()));
        fs::create_dir(&path)?;
        let _sandbox = Scratch(path.clone());
        let root = path.join("b".repeat(64));
        fs::create_dir(&root)?;
        for promote in [false, true] {
            let mut trial = Trial::stage(&root, include_str!("change_limits.rs")).await?;
            let approval = json!({"action":"promoteTrial","token":trial.token});
            if promote {
                trial.switch(&approval)?;
            }
            fs::write(trial.space.0.join("slot1.exe"), b"tampered")?;
            assert!(trial.switch(&approval).is_err());
            if promote {
                let undo = json!({"action":"rollbackTrial","token":trial.token});
                trial.switch(&undo)?;
            }
            assert_eq!(fs::read_to_string(trial.space.0.join("active"))?, "0");
        }
        Ok(())
    }
    #[tokio::test]
    async fn boundary() -> Result<()> {
        let root = env::temp_dir();
        let source = include_str!("change_limits.rs");
        assert_eq!(check(&root, source).await?["native"], 66);
        let result = check(&root, &source.replace("files <= 8", "files < 8")).await?;
        assert_eq!(result["ok"], false);
        assert!(result["reason"].as_str().unwrap().starts_with("files=8,"));
        Ok(())
    }
}

// Session-scoped release rehearsal only. This pointer has no live consumer.
pub struct Trial {
    space: Scratch,
    slots: [String; 2],
    active: usize,
    token: Option<String>,
}

fn digest(base: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut state = Sha256::new();
    for ext in ["exe", "rs"] {
        let path = base.with_extension(ext);
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_file() || meta.len() > 8388608 {
            return Err("artifact".into());
        }
        let bytes = fs::read(&path)?;
        state.update((bytes.len() as u64).to_le_bytes());
        state.update(bytes);
    }
    Ok(format!("{:x}", state.finalize()))
}

impl Trial {
    pub async fn stage(root: &Path, source: &str) -> Result<Self> {
        let path = root.join(format!("trial-{}", foundry::nonce()));
        fs::create_dir(&path)?;
        let space = Scratch(path);
        let mut slots = [String::new(), String::new()];
        for (index, text) in [include_str!("change_limits.rs"), source]
            .into_iter()
            .enumerate()
        {
            let target = space.0.join(format!("slot{index}.exe"));
            // Keep linker intermediates out of nested slot paths (MSVC LNK1181).
            if compile(root, text, Some(&target)).await?["ok"] != true {
                return Err("test failed".into());
            }
            slots[index] = digest(&target)?;
        }
        fs::write(space.0.join("active"), "0")?;
        Ok(Self {
            space,
            slots,
            active: 0,
            token: Some(foundry::nonce()),
        })
    }
    pub fn view(&self) -> Value {
        json!({"active":self.active,"token":self.token,"digests":self.slots})
    }
    pub fn switch(&mut self, c: &Value) -> Result<Value> {
        let token = self.token.as_ref().ok_or("expired")?;
        let expected = if self.active == 0 {
            "promoteTrial"
        } else {
            "rollbackTrial"
        };
        let active = self.space.0.join("active");
        if c["token"] != token.as_str()
            || c["action"] != expected
            || fs::read_to_string(&active)? != self.active.to_string()
        {
            return Err("stale".into());
        }
        self.token = None;
        // A damaged candidate must never prevent returning to an intact original.
        for i in 0..(2 - self.active) {
            if digest(&self.space.0.join(format!("slot{i}.exe")))? != self.slots[i] {
                return Err("artifact changed".into());
            }
        }
        let next = 1 - self.active;
        let path = self.space.0.join("next");
        let mut f = fs::File::create_new(&path)?;
        f.write_all(next.to_string().as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(path, &active)?;
        if fs::read_to_string(active)? != next.to_string() {
            return Err("readback".into());
        }
        self.active = next;
        if next == 1 {
            self.token = Some(foundry::nonce())
        }
        Ok(self.view())
    }
}
