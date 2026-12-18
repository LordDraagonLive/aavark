use super::*;
use std::{env, path::PathBuf, process::Stdio};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
};
const DIGEST: &str = "92a443adb124f5e805bbdee23fdb38fcd22a7bf00a1016b53f764e741369c600";

pub async fn reply(g: &str, id: &str, text: &str, history: Vec<Value>) -> Result<String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut tags = client
        .get("http://127.0.0.1:11434/api/tags")
        .send()
        .await?
        .error_for_status()?;
    let mut data = Vec::new();
    while let Some(chunk) = tags.chunk().await? {
        if data.len() + chunk.len() > 1048576 {
            return Err("tags".into());
        }
        data.extend_from_slice(&chunk);
    }
    if !serde_json::from_slice::<Value>(&data)?["models"]
        .as_array()
        .ok_or("tags")?
        .iter()
        .any(|m| m["name"] == MODEL && m["digest"] == DIGEST)
    {
        return Err("model".into());
    }
    let dir = PathBuf::from(env::var("AARVAK_DESKTOP")?);
    let mut child = Command::new(env::var("AARVAK_NODE")?)
        .current_dir(dir.join("target"))
        .env_clear()
        .env("SystemRoot", env::var("SystemRoot")?)
        .args(["--permission", "--max-old-space-size=128"])
        .arg(format!(
            "--allow-fs-read={}",
            dir.join("node_modules").display()
        ))
        .arg(format!(
            "--allow-fs-read={}",
            dir.join("package.json").display()
        ))
        .arg(dir.join("target/adapter.mjs"))
        .creation_flags(0x08000000)
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut input = child.stdin.take().ok_or("pipe")?;
    let mut output = BufReader::new(child.stdout.take().ok_or("pipe")?.take(262144)).lines();
    input
        .write_all(format!("{}\n", json!(text)).as_bytes())
        .await?;
    if output.next_line().await?.as_deref() != Some("ready") {
        return Err("pi".into());
    }
    let mut messages = vec![
        json!({"role":"system","content":format!("You are Bernard, AARVAK's local assistant. Address the owner as sir. You are in Galaxy {g}. You can see only recent conversation context from this Galaxy. The owner can use Memory Manager > Import ChatGPT to review a local ZIP or conversations JSON and select messages. Make memory creates a draft. Use in chat copies a saved memory into the composer. You cannot access ChatGPT, browse saved items, create areas or take actions yourself. Never claim to have done so or invent protocols. Do not ask for whole chat exports or secrets. Suggest a short redacted summary for the current discussion when relevant. Be concise.")}),
    ];
    let mut pairs = Vec::new();
    let mut size = text.len();
    for turn in history
        .iter()
        .rev()
        .filter(|x| x["state"] == "complete")
        .take(8)
    {
        size += turn["text"].as_str().unwrap().len() + turn["reply"].as_str().unwrap().len();
        if size > 4200 {
            break;
        }
        pairs.push(turn);
    }
    for turn in pairs.into_iter().rev() {
        messages.push(json!({"role":"user","content":turn["text"]}));
        messages.push(json!({"role":"assistant","content":turn["reply"]}));
    }
    messages.push(json!({"role":"user","content":text}));
    let mut response=client.post("http://127.0.0.1:11434/api/chat")
        .json(&json!({"model":MODEL,"messages":messages,"stream":true,"think":false,"keep_alive":0,
            "options":{"num_thread":4,"num_gpu":0,"temperature":0,"num_ctx":2048,"num_predict":384}}))
        .send().await?.error_for_status()?;
    let mut buf = Vec::new();
    let mut answer = String::new();
    while let Some(chunk) = response.chunk().await? {
        if buf.len() + chunk.len() > 131072 {
            return Err("frame".into());
        }
        buf.extend_from_slice(&chunk);
        while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
            let v: Value = serde_json::from_slice(&buf[..pos])?;
            buf.drain(..=pos);
            let delta = v["message"]["content"].as_str().ok_or("message")?;
            if answer.len() + delta.len() > 32768 {
                return Err("limit".into());
            }
            if !delta.is_empty() {
                input
                    .write_all(format!("{}\n", json!(delta)).as_bytes())
                    .await?;
                let part: String = serde_json::from_str(&output.next_line().await?.ok_or("eof")?)?;
                if part != delta {
                    return Err("delta".into());
                }
                answer.push_str(&part);
                emit(json!({"op":"delta","id":id,"text":part}))?;
            }
            if v["done"] == true && !answer.trim().is_empty() {
                input.write_all(b"done\n").await?;
                if output.next_line().await?.as_deref() == Some("stop")
                    && child.wait().await?.success()
                {
                    return Ok(answer);
                }
                return Err("stop".into());
            }
        }
    }
    Err("incomplete".into())
}
