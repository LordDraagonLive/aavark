mod inference;
mod library;
mod storage;
use serde_json::{Value, json};
use std::io::{BufRead, Read, Write};
use tokio::time::{Duration, timeout};
use zeroize::Zeroizing;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const GALAXIES: [&str; 4] = ["personal", "helagen", "osusala", "development"];
const MODEL: &str = "huihui_ai/qwen3.5-abliterated:9b";
fn emit(v: Value) -> Result<()> {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{v}")?;
    out.flush()?;
    Ok(())
}
async fn run() -> Result<()> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Value>(8);
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        loop {
            let mut buf = Zeroizing::new(Vec::new());
            if input
                .by_ref()
                .take(1_048_576)
                .read_until(b'\n', &mut buf)
                .is_err()
                || buf.last() != Some(&b'\n')
            {
                break;
            }
            let Ok(v) = serde_json::from_slice(&buf) else {
                break;
            };
            if tx.blocking_send(v).is_err() {
                break;
            }
        }
    });
    let mut hello = rx.recv().await.ok_or("auth")?;
    let owner = hello["owner"].as_str().ok_or("auth")?.to_owned();
    let Value::String(raw) = hello["keys"].take() else {
        return Err("auth".into());
    };
    let raw = Zeroizing::new(raw);
    if raw.len() != 192 || !raw.is_ascii() {
        return Err("auth".into());
    }
    let keys = Zeroizing::new(
        (0..192)
            .step_by(2)
            .map(|i| u8::from_str_radix(&raw[i..i + 2], 16))
            .collect::<std::result::Result<Vec<_>, _>>()?,
    );
    drop(raw);
    let db = storage::Database::connect(owner, keys).await?;
    let mut galaxy = String::new();
    let mut epoch = 0u64;
    while let Some(c) = rx.recv().await {
        let g = c["galaxy"].as_str().unwrap_or("");
        let op = c["op"].as_str().unwrap_or("");
        let mut before = i64::MAX;
        if op == "select" && GALAXIES.contains(&g) {
            galaxy = g.to_owned();
            epoch += 1;
        } else if g.is_empty() || g != galaxy || c["epoch"] != epoch {
            emit(json!({"op":"denied"}))?;
            continue;
        } else if op == "library" {
            let result = match db.library(g, &c).await {
                Ok(value) => value,
                Err(_) => json!({"error":"Could not complete the request. Refresh and try again."}),
            };
            emit(
                json!({"op":"library","galaxy":g,"epoch":epoch,"request":c["request"],"result":result}),
            )?;
            continue;
        } else if op == "older" {
            before = c["before"].as_i64().ok_or("page")?;
        } else if op == "send" {
            let id = c["id"].as_str().unwrap_or("");
            let text = c["text"].as_str().unwrap_or("");
            if id.len() != 32
                || !id.bytes().all(|x| x.is_ascii_hexdigit())
                || text.trim().is_empty()
                || text.len() > 4096
                || text.contains('\0')
            {
                emit(json!({"op":"denied"}))?;
                continue;
            }
            if db.begin(g, id, text).await? {
                emit(json!({"op":"pending","id":id}))?;
                let history = db.history(g, i64::MAX).await?;
                let job = timeout(
                    Duration::from_secs(180),
                    inference::reply(g, id, text, history),
                );
                tokio::pin!(job);
                let (state, answer) = loop {
                    tokio::select! {
                        biased;
                        next=rx.recv()=>match next {
                            None=>break ("interrupted",None),
                            Some(x) if x["op"]=="cancel" && x["id"]==id && x["epoch"]==epoch && x["galaxy"]==g=>break ("cancelled",None),
                            _=>emit(json!({"op":"busy"}))?
                        },
                        output=&mut job=>break match output{
                            Ok(Ok(s))=>("complete",Some(s)),
                            _=>("failed",None)
                        }
                    }
                };
                db.finish(g, id, state, answer.as_deref()).await?;
                if state == "interrupted" {
                    break;
                }
            }
        } else {
            emit(json!({"op":"denied"}))?;
            continue;
        }
        emit(
            json!({"op":"history","galaxy":g,"epoch":epoch,"older":before!=i64::MAX,"rows":db.history(g,before).await?}),
        )?;
    }
    db.pool.close().await;
    Ok(())
}
#[tokio::main(worker_threads = 2)]
async fn main() {
    if run().await.is_err() {
        let _ = emit(json!({"op":"error"}));
    }
}

#[cfg(test)]
mod phase2;
