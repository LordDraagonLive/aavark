//! The broker owns the manifest, locked dependencies, crate layout and tests.
use super::*;
use std::{env, path::PathBuf, process::Stdio};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
};

pub const SCHEDULER: &str = "experiments/p4-probe/src/delegation.rs";
pub const REPORT: &str = "experiments/p4-probe/src/report.rs";
pub const DEPENDENCY_SOURCE: &str = "experiments/p3-connectors/src/lib.rs";
const PREFIX: &str = "experiments/p4-probe/";
macro_rules! source {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../experiments/p4-probe/", $name)),
        )
    };
}
macro_rules! dependency_source {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../experiments/p3-connectors/", $name)),
        )
    };
}
pub const SOURCES: [(&str, &str); 7] = [
    source!("Cargo.toml"),
    source!("Cargo.lock"),
    source!("src/data.rs"),
    source!("src/delegation.rs"),
    source!("src/main.rs"),
    source!("src/report.rs"),
    source!("src/timing.rs"),
];
pub const DEPENDENCY_SOURCES: [(&str, &str); 7] = [
    dependency_source!("Cargo.toml"),
    dependency_source!("Cargo.lock"),
    dependency_source!("src/lib.rs"),
    dependency_source!("src/dispatch.rs"),
    dependency_source!("src/source.rs"),
    dependency_source!("src/tests.rs"),
    dependency_source!("src/bin/ce_gate.rs"),
];

pub fn inputs(entries: &[(String, String)]) -> Result<Value> {
    if entries.iter().any(|(path, _)| path == DEPENDENCY_SOURCE) {
        if entries.len() != 1 || entries[0].0 != DEPENDENCY_SOURCE {
            return Err("dependency file scope".into());
        }
        let candidate = entries[0].1.replace("\r\n", "\n");
        if candidate.len() > 131072 {
            return Err("size".into());
        }
        let mut files = json!({});
        for (name, source) in DEPENDENCY_SOURCES {
            files[name] = json!(if name == "src/lib.rs" {
                candidate.as_str()
            } else {
                source
            });
        }
        return Ok(json!({"kind":"dependency","files":files}));
    }

    let mut files = json!({});
    for (name, source) in SOURCES {
        let mut text = source.replace("\r\n", "\n");
        if let Some((path, body)) = entries
            .iter()
            .find(|(path, _)| path.strip_prefix(PREFIX) == Some(name))
        {
            if path != SCHEDULER && path != REPORT {
                return Err("fixed file".into());
            }
            let candidate = body.replace("\r\n", "\n");
            let tail = text
                .split_once("\npub fn exercise(")
                .ok_or("test boundary")?
                .1;
            if candidate.split_once("\npub fn exercise(").map(|p| p.1) != Some(tail)
                || candidate.len() > 131072
            {
                return Err("fixed tests".into());
            }
            text = candidate
        }
        if name == "src/delegation.rs" {
            text.push_str(
                r#"
#[test]
fn deny_over_capacity() {
    let grant=Grant(Galaxy::Garden,1);
    let mut scheduler=Scheduler{active:Some(grant),jobs:Vec::new()};
    for _ in 0..4 {
        let id=scheduler.submit(grant,None).unwrap();
        scheduler.jobs[id].state=State::Running;
    }
    let next=scheduler.submit(grant,None).unwrap();
    assert!(!scheduler.dispatch(next));
    assert_eq!(scheduler.jobs[next].state,State::Waiting);
}
"#,
            );
        }
        files[name] = json!(text);
    }
    Ok(files)
}

pub async fn check(entries: &[(String, String)]) -> Result<Value> {
    run_isolated(inputs(entries)?, include_str!("../crate_runner.py")).await
}

pub async fn check_trial_fixture(source: &str) -> Result<Value> {
    if source.len() > 131072 {
        return Err("trial fixture source size".into());
    }
    let files = json!({
        "kind":"trial_fixture",
        "files":{
            "Cargo.toml":include_str!("../trial-fixture/Cargo.toml"),
            "Cargo.lock":include_str!("../trial-fixture/Cargo.lock"),
            "src/lib.rs":source,
            "tests/acceptance.rs":include_str!("../trial-fixture/tests/acceptance.rs")
        }
    });
    run_isolated(files, include_str!("../crate_runner.py")).await
}

async fn run_isolated(files: Value, runner: &'static str) -> Result<Value> {
    let input = serde_json::to_vec(&files)?;
    if input.len() > 1048576 {
        return Err("size".into());
    }
    let user = PathBuf::from(env::var_os("USERPROFILE").ok_or("profile")?);
    let local = user.join("AppData/Local");
    let python = local.join("Programs/Python/Python312/python.exe");
    let system = PathBuf::from(env::var_os("SystemRoot").ok_or("system")?);
    let mut cmd = Command::new(&python);
    cmd.env_clear()
        .env("USERPROFILE", &user)
        .env("LOCALAPPDATA", &local)
        .env("APPDATA", user.join("AppData/Roaming"))
        .env("SystemRoot", &system)
        .env("PATH", system.join("System32"))
        .current_dir(system.join("System32"))
        .creation_flags(0x08000000)
        .args(["-I", "-S", "-B", "-c", runner, "--check"])
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for key in ["TEMP", "TMP"] {
        cmd.env(key, env::var_os(key).ok_or("temp")?);
    }
    #[cfg(test)]
    cmd.stderr(Stdio::inherit());
    let mut child = cmd.spawn()?;
    timeout(Duration::from_secs(180), async {
        child.stdin.take().ok_or("input")?.write_all(&input).await?;
        let mut bytes = Vec::new();
        child
            .stdout
            .take()
            .ok_or("output")?
            .take(4097)
            .read_to_end(&mut bytes)
            .await?;
        if !child.wait().await?.success() || bytes.len() > 4096 {
            return Err("isolated Cargo failed".into());
        }
        Ok(serde_json::from_slice(&bytes)?)
    })
    .await?
}

#[test]
fn deny_test_replacement() {
    assert!(inputs(&[(SCHEDULER.into(), "fn main() {}".into())]).is_err());
    assert!(inputs(&[(REPORT.into(), "pub fn exercise() {}".into())]).is_err());
    assert!(inputs(&[("experiments/p4-probe/Cargo.toml".into(), "".into())]).is_err());
    assert_eq!(inputs(&[]).unwrap().as_object().unwrap().len(), 7);
}

#[test]
fn dependency_snapshot_keeps_its_lock_and_tests_fixed() {
    let original = DEPENDENCY_SOURCES
        .iter()
        .find(|(name, _)| *name == "src/lib.rs")
        .unwrap()
        .1;
    let candidate = original.replace("!s.is_empty()", "s.is_empty()");
    let input = inputs(&[(DEPENDENCY_SOURCE.into(), candidate.clone())]).unwrap();
    assert_eq!(input["kind"], "dependency");
    assert_eq!(input["files"].as_object().unwrap().len(), 7);
    assert_eq!(
        input["files"]["src/lib.rs"],
        candidate.replace("\r\n", "\n")
    );
    assert_eq!(
        input["files"]["Cargo.lock"],
        DEPENDENCY_SOURCES
            .iter()
            .find(|(name, _)| *name == "Cargo.lock")
            .unwrap()
            .1
    );
    assert!(
        inputs(&[
            (DEPENDENCY_SOURCE.into(), candidate.clone()),
            (SCHEDULER.into(), "change".into())
        ])
        .is_err()
    );
    assert!(
        inputs(&[
            (DEPENDENCY_SOURCE.into(), candidate),
            ("experiments/p3-connectors/Cargo.lock".into(), "".into())
        ])
        .is_err()
    );
}

#[cfg(test)]
pub(super) async fn check_trial(files: Value) -> Result<Value> {
    // No editable manifests, test bodies, or arbitrary model programs. Fixtures exist
    // only in the test binary and disposable AppContainer. Never print raw replies.
    const RUNNER: &str = concat!(
        "__name__='trial'\n",
        include_str!("../crate_runner.py"),
        r#"
data=json.load(sys.stdin)
if "src/lib.rs" in data:
    code,out,packages=check_dependency(data)
    assert packages==21
else:
    code,out=check(data)
names=("regression","sweep","preservation")
status={name:re.findall(r"^test "+name+r" \.\.\. (ok|FAILED)\r?$",out,re.M) for name in names}
if not all(len(s)==1 for s in status.values()):
    raise RuntimeError("incomplete fixture")
passed=all(s==["ok"] for s in status.values())
assert (code==0)==passed
print(json.dumps(dict(ok=passed,failed=[k for k,v in status.items() if v==["FAILED"]])))
"#
    );

    run_isolated(files, RUNNER).await
}
