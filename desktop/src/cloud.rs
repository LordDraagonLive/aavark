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
    if !matches!(provider, "github-copilot" | "openai-codex" | "freellmapi")
        || (provider == "freellmapi" && name != models::ROUTER_MODEL)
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
    if pin.provider() == Some("freellmapi") {
        return router_reply(id, text, pin).await;
    }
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

async fn router_reply(id: &str, text: &str, pin: &models::Pin) -> Result<String> {
    let key = models::router_key()?;
    router_send(
        id,
        text,
        pin,
        key.trim(),
        "http://127.0.0.1:3001/v1/chat/completions",
    )
    .await
}

async fn router_send(
    id: &str,
    text: &str,
    pin: &models::Pin,
    key: &str,
    endpoint: &str,
) -> Result<String> {
    let system = payload(pin, text)["system"].clone();
    let mut response = models::client()?
        .post(endpoint)
        .bearer_auth(key.trim())
        .json(
            &json!({"model": models::ROUTER_MODEL, "stream": false, "max_tokens": 1024,
            "messages":[{"role":"system","content":system},{"role":"user","content":text}]}),
        )
        .timeout(std::time::Duration::from_secs(120))
        .send()
        .await?;
    if !response.status().is_success() {
        let message = if response.status().as_u16() == 429 {
            "FreeLLMAPI reported a usage limit. Check the active chain or try later."
        } else {
            "FreeLLMAPI could not complete the request with its configured routes."
        };
        emit(json!({"op":"cloud_error","id":id,"message":message}))?;
        return Err("router request".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if bytes.len() + chunk.len() > 131072 {
            return Err("router response limit".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let value: Value = serde_json::from_slice(&bytes)?;
    let choice = &value["choices"][0];
    let answer = choice["message"]["content"]
        .as_str()
        .ok_or("router response")?;
    if choice["finish_reason"] != "stop"
        || choice["message"]["role"] != "assistant"
        || answer.trim().is_empty()
        || answer.len() > 32768
    {
        return Err("router completion".into());
    }
    emit(json!({"op":"delta","id":id,"text":answer}))?;
    Ok(answer.to_owned())
}

#[tokio::test]
async fn router_http_success_and_exhaustion() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    for limited in [false, true] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!(
            "http://{}/v1/chat/completions",
            listener.local_addr().unwrap()
        );
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&socket);
            let mut headers = String::new();
            while !headers.ends_with("\r\n\r\n") {
                assert!(reader.read_line(&mut headers).unwrap() > 0);
            }
            let headers = headers.to_lowercase();
            assert!(headers.starts_with("post /v1/chat/completions "));
            assert!(headers.contains("authorization: bearer fixture"));
            let len = headers
                .lines()
                .find_map(|l| l.strip_prefix("content-length: "))
                .unwrap()
                .parse()
                .unwrap();
            let mut body = vec![0; len];
            reader.read_exact(&mut body).unwrap();
            let sent: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(sent["model"], models::ROUTER_MODEL);
            assert_eq!(sent["messages"].as_array().unwrap().len(), 2);
            assert_eq!(
                sent["messages"][1],
                json!({"role":"user","content":"synthetic"})
            );
            let body = r#"{"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"ok"}}]}"#;
            let status = if limited {
                "429 Too Many Requests"
            } else {
                "200 OK"
            };
            write!(socket, "HTTP/1.1 {status}\r\nX-Routed-Via: groq/demo\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        });
        let pin = models::Pin {
            name: models::ROUTER_MODEL.into(),
            digest: "pi:freellmapi".into(),
        };
        let result = router_send("test", "synthetic", &pin, "fixture", &endpoint).await;
        server.join().unwrap();
        if limited {
            assert!(result.is_err());
        } else {
            assert_eq!(result.unwrap(), "ok");
        }
    }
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
