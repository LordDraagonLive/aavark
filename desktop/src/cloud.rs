use super::*;
use std::{env, path::PathBuf, process::Stdio};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
};

// Local digests are exactly 64 hex characters. A tagged provider in the existing
// per-owner, per-Galaxy preference cannot collide with an Ollama pin.
impl models::Pin {
    pub fn provider(&self) -> Option<&str> {
        self.digest.strip_prefix("pi:")
    }
    pub fn attribution(&self) -> String {
        match self.provider() {
            Some(provider) => format!("{provider} / {}", self.name),
            None => self.name.clone(),
        }
    }
}

pub fn choice(value: &Value, catalog: &Value) -> Option<models::Pin> {
    let name = value["name"].as_str()?;
    let digest = value["digest"].as_str()?;
    let provider = digest.strip_prefix("pi:")?;
    if !matches!(provider, "github-copilot" | "openai-codex")
        || !catalog[provider].as_array()?.iter().any(|v| v == name)
    {
        return None;
    }
    let pin = models::Pin {
        name: name.into(),
        digest: digest.into(),
    };
    (pin.value() == *value).then_some(pin)
}

pub fn allowed(c: &Value, pin: &models::Pin, catalog: &Value) -> bool {
    pin.provider()
        .is_some_and(|provider| c["route"] == provider)
        && c["classification"] == "public"
        && choice(&c["model"], catalog).as_ref() == Some(pin)
}

fn payload(pin: &models::Pin, text: &str) -> Value {
    json!({"provider":pin.provider(),"model":pin.name,"text":text,
        "system":"You are Bernard, the assistant in AARVAK. Address the owner as sir. Only the current message is available. You cannot execute tools or change permissions. Never request credentials."})
}

pub async fn reply(id: &str, text: &str, pin: &models::Pin) -> Result<String> {
    let dir = PathBuf::from(env::var_os("AARVAK_DESKTOP").ok_or("desktop")?);
    let home = PathBuf::from(env::var_os("USERPROFILE").ok_or("profile")?);
    let script = dir.join("cloud.mjs");
    let mut cmd = Command::new(env::var_os("AARVAK_NODE").ok_or("node")?);
    cmd.env_clear()
        .env("SystemRoot", env::var_os("SystemRoot").ok_or("system")?)
        .env("USERPROFILE", &home)
        .creation_flags(0x08000000)
        .current_dir(&dir)
        .args(["--permission", "--allow-net"]);
    for path in [
        dir.join("node_modules"),
        dir.join("package.json"),
        home.join(".pi/agent/auth.json"),
        script.clone(),
    ] {
        cmd.arg(format!("--allow-fs-read={}", path.display()));
    }
    let mut child = cmd
        .arg(script)
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let input = serde_json::to_vec(&payload(pin, text))?;
    let mut stdin = child.stdin.take().ok_or("stdin")?;
    stdin.write_all(&input).await?;
    drop(stdin);
    let mut lines = BufReader::new(child.stdout.take().ok_or("stdout")?.take(524288)).lines();
    let mut answer = String::new();
    while let Some(line) = lines.next_line().await? {
        let v: Value = serde_json::from_str(&line)?;
        if let Some(code) = v["error"].as_str() {
            let reason = match code {
                "invalid_completion" => {
                    "The provider did not confirm completion for the selected model."
                }
                "connection_failed" => {
                    "The connection failed before the provider returned a response."
                }
                "stream_failed" => "The provider response stream failed or could not be read.",
                "empty_response" => "The provider completed the request without returning text.",
                "rate_limited" => {
                    "The provider reported a rate or usage limit. Check your plan before trying again."
                }
                "request_rejected" => {
                    "The provider rejected this request. Check the selected model and Pi version."
                }
                "service_error" => {
                    "The provider reported a server error. No automatic retry was made."
                }
                "auth_required" => match pin.provider() {
                    Some("github-copilot") => {
                        "Sign in to GitHub Copilot again in Pi. The standard GitHub login is missing or access could not be renewed."
                    }
                    _ => "Refresh your OpenAI Codex subscription login in Pi, then retry.",
                },
                "model_unavailable" => {
                    "This model is unavailable to the current Pi Copilot account. Select another model or refresh the login."
                }
                "access_denied" => {
                    "The provider denied this request. Check model permissions for the selected Pi account."
                }
                "unknown_model" => {
                    "This model is absent from the installed Pi SDK. Choose another model."
                }
                _ => "Provider request failed. No fallback or automatic retry was attempted.",
            };
            emit(json!({"op":"cloud_error","id":id,"message":reason}))?;
            return Err("cloud request".into());
        }
        if v["done"] == true {
            if answer.trim().is_empty() || !child.wait().await?.success() {
                return Err("completion".into());
            }
            return Ok(answer);
        }
        let delta = v["delta"].as_str().ok_or("provider")?;
        if answer.len() + delta.len() > 32768 {
            return Err("response limit".into());
        }
        answer.push_str(delta);
        emit(json!({"op":"delta","id":id,"text":delta}))?;
    }
    Err("interrupted".into())
}

#[test]
fn only_current_public_turn_on_pinned_route() {
    for provider in ["openai", "openai-codex", "github-copilot"] {
        let catalog = json!({(provider):["sample"]});
        let pin = models::Pin {
            name: "sample".into(),
            digest: format!("pi:{provider}"),
        };
        let mut c = json!({"route":provider,"classification":"public","model":pin.value(),"history":["private marker"],"text":"hello"});
        if provider == "openai" {
            assert!(!allowed(&c, &pin, &catalog));
            continue;
        }
        assert!(allowed(&c, &pin, &catalog));
        assert!(!local_send(&c, &pin));
        assert!(!allowed(&c, &pin, &json!({})));
        assert!(
            !payload(&pin, "hello")
                .to_string()
                .contains("private marker")
        );
        for level in ["internal", "confidential", "restricted", ""] {
            c["classification"] = json!(level);
            assert!(!allowed(&c, &pin, &catalog));
        }
        c["classification"] = json!("public");
        c["route"] = json!("ollama");
        assert!(!allowed(&c, &pin, &catalog));
        assert!(!local_send(&c, &pin));
        c["route"] = json!(provider);
        c["model"]["name"] = json!("other");
        assert!(!allowed(&c, &pin, &catalog));
    }
}
