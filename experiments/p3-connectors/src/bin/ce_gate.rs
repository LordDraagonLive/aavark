//! Disposable gate. The local harness owns both the synthetic grant and journal directory.
//! One process per request, no inherited CE credentials, no network access.
use aarvak_connector_probe::source::{Binding, Grants, Source};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Event {
    galaxy: String,
    workflow: String,
    occurrence: String,
    argument: String,
    trigger_owner: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Registration {
    project: String,
    flow: String,
    version: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    project: String,
    flow: String,
    version: String,
    run: String,
    input: String,
    output: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    event: Event,
    registration: Registration,
    revoke: bool,
    evidence: Option<Evidence>,
}
fn valid(v: &str) -> bool {
    (1..=80).contains(&v.len())
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
// A hard link atomically publishes a complete, immutable record without overwriting a winner.
fn publish(path: &Path, bytes: &[u8]) -> Result<bool> {
    let tmp = path.with_extension(format!("stage-{}", std::process::id()));
    let mut f = File::options().create_new(true).write(true).open(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    let result = fs::hard_link(&tmp, path);
    fs::remove_file(tmp)?;
    match result {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e.into()),
    }
}
fn gate() -> Result<&'static str> {
    let mut bytes = Vec::new();
    std::io::stdin().take(8193).read_to_end(&mut bytes)?;
    if bytes.len() > 8192 {
        return Ok("invalid");
    }
    let Probe {
        event,
        registration: r,
        revoke,
        evidence,
    } = serde_json::from_slice(&bytes)?;
    if ![
        &r.project,
        &r.flow,
        &r.version,
        &event.occurrence,
        &event.argument,
    ]
    .into_iter()
    .all(|s| valid(s))
    {
        return Ok("invalid");
    }
    let binding = Binding {
        principal: "fixture",
        source: Source::Workflow,
        galaxy: "development",
        connection: &r.project,
        resource: &r.flow,
    };
    let mut grants = Grants::default();
    grants.grant(binding).map_err(|_| "grant")?;
    let Ok(ticket) = grants.plan(Binding {
        galaxy: &event.galaxy,
        resource: &event.workflow,
        ..binding
    }) else {
        return Ok("denied");
    };
    if revoke {
        grants.revoke(binding)
    }
    if event.trigger_owner != "aarvak" || grants.check(ticket).is_err() {
        return Ok("denied");
    }
    let root = env::current_dir()?;
    if !root
        .file_name()
        .and_then(|x| x.to_str())
        .is_some_and(|s| s.starts_with("aarvak-ce-"))
    {
        return Ok("invalid");
    }
    let scope = serde_json::to_vec(&(
        binding.principal,
        binding.galaxy,
        &r.project,
        &r.flow,
        &event.occurrence,
    ))?;
    let key = format!("{:x}", Sha256::digest(scope));
    let intent = root.join(format!("{key}.intent"));
    let receipt = root.join(format!("{key}.receipt"));
    let record = serde_json::to_vec(&(&r.project, &r.version, &event))?;
    if evidence.is_none() && publish(&intent, &record)? {
        return Ok(if grants.check(ticket).is_ok() {
            "dispatch"
        } else {
            "denied"
        });
    }
    if fs::read(&intent)? != record {
        return Ok("conflict");
    }
    if let Some(proof) = evidence {
        if proof.project != r.project
            || proof.flow != r.flow
            || proof.version != r.version
            || !valid(&proof.run)
            || proof.input != event.occurrence
            || proof.output != event.occurrence
        {
            return Ok("unverified");
        }
        publish(&receipt, proof.run.as_bytes())?;
        if fs::read(&receipt)? != proof.run.as_bytes() {
            return Ok("conflict");
        }
    }
    Ok(if receipt.try_exists()? {
        "verified"
    } else {
        "reconcile"
    })
}
fn main() {
    println!("{}", gate().unwrap_or("blocked"))
}
