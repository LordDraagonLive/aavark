mod change_limits;
mod cloud;
mod crate_check;
mod foundry;
mod inference;
mod library;
mod models;
mod native;
mod projects;
mod storage;
mod tasks;
mod trial_fixture;
mod voice;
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
fn local_send(c: &Value, pin: &models::Pin) -> bool {
    pin.provider().is_none()
        && c["route"] == "ollama"
        && c["model"] == pin.value()
        && matches!(
            c["classification"].as_str(),
            Some("public" | "internal" | "confidential")
        )
}
#[test]
fn deny_cloud_and_restricted() {
    let pin = models::Pin::default();
    let mut c = json!({"model":pin.value(),"route":"ollama","classification":"public"});
    assert!(local_send(&c, &pin));
    for route in ["openai", "openai-codex", "github-copilot", "unknown"] {
        c["route"] = json!(route);
        assert!(!local_send(&c, &pin));
    }
    c["route"] = json!("ollama");
    for level in ["restricted", "", "unknown"] {
        c["classification"] = json!(level);
        assert!(!local_send(&c, &pin));
    }
}
async fn run() -> Result<()> {
    if std::env::var("AARVAK_AUTOSTART_VOICESTUDIO").as_deref() == Ok("1") {
        voice::ensure_voice_studio().await?;
    }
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
    #[cfg(debug_assertions)]
    if std::env::var_os("AARVAK_TEST_SEED_REPAIR_HISTORY").is_some() {
        db.record_repair_attempt_in_project(
            "development",
            storage::DEFAULT_PROJECT_ID,
            &"a".repeat(32),
            &json!({
                "session":"prior-synthetic-session",
                "status":"blocked",
                "goal":"Synthetic repair-history rendering fixture",
                "head":"b".repeat(40),
                "file":"src/lib.rs",
                "line":3,
                "original":"fn valid() -> bool { true }",
                "failedReplacement":"fn valid() -> bool { false }",
                "diagnostic":{"reason":"Synthetic failing check"},
                "failures":[{"replacement":"fn valid() -> bool { false }","result":"Synthetic failure"}],
                "references":[{"path":"README.md","line":1,"text":"Synthetic source evidence"}],
                "model":"local fixture",
                "input":"SYNTHETIC_HISTORY_INPUT",
                "output":"SYNTHETIC_HISTORY_OUTPUT",
                "candidate":null,
                "checkReport":{"reason":"Synthetic test failure"}
            }),
        )
        .await?;
    }
    let mut galaxy = String::new();
    let mut pin = models::Pin::default();
    let mut workshop = foundry::Foundry::default();
    let mut epoch = 0u64;
    while let Some(c) = rx.recv().await {
        let g = c["galaxy"].as_str().unwrap_or("");
        let op = c["op"].as_str().unwrap_or("");
        let mut before = i64::MAX;
        if op == "select" && GALAXIES.contains(&g) {
            galaxy = g.to_owned();
            workshop = foundry::Foundry::default();
            epoch += 1;
            pin = db.selection(g).await?;
        } else if g.is_empty() || g != galaxy || c["epoch"] != epoch {
            emit(json!({"op":"denied"}))?;
            continue;
        } else if matches!(op, "models" | "choose") {
            let client = models::client()?;
            let mut catalog = models::catalog().unwrap_or_else(|| json!({}));
            let (list, router_status) = tokio::join!(
                models::inventory(&client),
                models::router_status(&client, &mut catalog, op == "choose" && c["model"]["digest"] == "pi:freellmapi")
            );
            let mut error = list
                .is_err()
                .then_some("Cannot reach Ollama. Start it and refresh.");
            let items = list.unwrap_or_default();
            if let Some(item) = cloud::choice(&c["model"], &catalog).filter(|_| op == "choose") {
                if db.choose(g, &item).await.is_ok() {
                    pin = item;
                    error = None;
                } else {
                    error = Some("Could not save this cloud model.");
                }
            } else if op == "choose" && error.is_none() {
                if let Some(item) = items.iter().find(|p| p.value() == c["model"]) {
                    if models::verify(&client, item).await.is_ok()
                        && db.choose(g, item).await.is_ok()
                    {
                        pin = item.clone();
                    } else {
                        error = Some(
                            "Could not verify or save this chat model. Your selection is unchanged.",
                        )
                    }
                } else {
                    error = Some("Model changed or missing. Refresh and choose again.")
                }
            }
            emit(
                json!({"op":"models","router_status":router_status,"catalog":catalog,"galaxy":g,"epoch":epoch,"items":items.iter().map(models::Pin::value).collect::<Vec<_>>(),"selected":pin.value(),"saved":op=="choose" && error.is_none(),"error":error}),
            )?;
            continue;
        } else if op == "library" {
            // A missing task or checkout must fail this request, never the session.
            let task: Result<Value> = async {
                if c["kind"] != "foundry" {
                    return db.library(g, &c).await;
                }
                let root = std::path::PathBuf::from(std::env::var("AARVAK_ROOT")?).join(&db.owner);
                let desktop =
                    std::path::PathBuf::from(std::env::var_os("AARVAK_DESKTOP").ok_or("desktop")?);
                let checkout =
                    std::env::var_os("AARVAK_DEVELOPMENT_CHECKOUT").map(std::path::PathBuf::from);
                let default_repo = checkout
                    .as_deref()
                    .or_else(|| desktop.parent())
                    .ok_or("repo")?;
                match c["action"].as_str() {
                    Some("projects") => projects::list(&db, g).await,
                    Some("registerProject") => {
                        workshop = foundry::Foundry::default();
                        projects::register(
                            &db,
                            g,
                            c["name"].as_str().unwrap_or(""),
                            c["path"].as_str().unwrap_or(""),
                        )
                        .await
                    }
                    Some("setProjectPermissions") => {
                        workshop = foundry::Foundry::default();
                        projects::set_permissions(
                            &db,
                            g,
                            c["projectId"].as_str().unwrap_or(""),
                            &c["permissions"],
                        )
                        .await
                    }
                    Some(
                        action @ ("tasks" | "createTask" | "updateTaskPlan" | "taskEvents"
                        | "saveTaskProgress" | "saveTaskCheckpoint" | "taskCheckpoints"
                        | "resumeTask" | "startTask" | "setTaskStatus" | "removeTask"),
                    ) => {
                        let project_id = c["projectId"]
                            .as_str()
                            .unwrap_or(storage::DEFAULT_PROJECT_ID);
                        let (repo, project) =
                            projects::resolve(&db, g, project_id, default_repo).await?;
                        let task_id = c["taskId"].as_str().unwrap_or("");
                        match action {
                            "tasks" => tasks::list(&db, project_id, c["before"].as_i64()).await,
                            "createTask" => {
                                workshop = foundry::Foundry::default();
                                tasks::create(
                                    &db,
                                    project_id,
                                    &repo,
                                    c["title"].as_str().unwrap_or(""),
                                    c["plan"].as_str().unwrap_or(""),
                                )
                                .await
                            }
                            "updateTaskPlan" => {
                                let result = tasks::edit_plan(
                                    &db,
                                    project_id,
                                    task_id,
                                    c["title"].as_str().unwrap_or(""),
                                    c["plan"].as_str().unwrap_or(""),
                                )
                                .await;
                                if result.is_ok() {
                                    workshop = foundry::Foundry::default();
                                }
                                result
                            }
                            "taskEvents" => {
                                tasks::events(&db, project_id, task_id, c["before"].as_i64()).await
                            }
                            "saveTaskProgress" => {
                                let result = tasks::progress(
                                    &db,
                                    project_id,
                                    task_id,
                                    c["note"].as_str().unwrap_or(""),
                                )
                                .await;
                                if result.is_ok() {
                                    workshop = foundry::Foundry::default();
                                }
                                result
                            }
                            "saveTaskCheckpoint" => {
                                tasks::save_checkpoint(&db, project_id, task_id).await
                            }
                            "taskCheckpoints" => {
                                tasks::checkpoints(
                                    &db,
                                    project_id,
                                    c["taskId"].as_str(),
                                    c["before"].as_i64(),
                                )
                                .await
                            }
                            "resumeTask" => {
                                workshop = foundry::Foundry::default();
                                tasks::resume(&db, project_id, task_id, &repo, &root, &project).await
                            }
                            "startTask" => {
                                workshop = foundry::Foundry::default();
                                tasks::start(&db, project_id, task_id).await
                            }
                            "setTaskStatus" => {
                                workshop = foundry::Foundry::default();
                                tasks::set_status(
                                    &db,
                                    project_id,
                                    task_id,
                                    c["status"].as_str().unwrap_or(""),
                                )
                                .await
                            }
                            "removeTask" => {
                                workshop = foundry::Foundry::default();
                                tasks::remove(&db, project_id, task_id).await
                            }
                            _ => Err("task action".into()),
                        }
                    }
                    Some(action) => {
                        let project_id = c["projectId"]
                            .as_str()
                            .unwrap_or(storage::DEFAULT_PROJECT_ID);
                        match projects::resolve(&db, g, project_id, default_repo).await {
                            Ok((repo, project)) => {
                                let task_status = if let Some(task_id) = c["taskId"].as_str() {
                                    Some(
                                        db.foundry_task(g, project_id, task_id)
                                            .await?
                                            .ok_or("task not found")?["status"]
                                            .clone(),
                                    )
                                } else {
                                    None
                                };
                                if task_status
                                    .as_ref()
                                    .is_some_and(|status| status != "active")
                                {
                                    Ok(
                                        json!({"error":"This task is not active. Resume or choose an active task before using Foundry."}),
                                    )
                                } else if !projects::allows(&project, action) {
                                    Ok(
                                        json!({"error":"This project has not granted the requested capability."}),
                                    )
                                } else if pin.provider().is_some()
                                    && matches!(action, "suggest" | "repair")
                                {
                                    Err("Foundry needs local inference".into())
                                } else {
                                    workshop.dispatch(g, &c, &repo, &root, &db, &pin).await
                                }
                            }
                            Err(error) => Err(error),
                        }
                    }
                    None => Err("Foundry action required".into()),
                }
            }
            .await;
            let result = match task {
                Ok(value) => value,
                Err(_) if c["kind"] == "foundry" => {
                    let message = match c["action"].as_str() {
                        Some("suggest" | "repair") => {
                            "Unable to generate a complete proposal. Check Ollama, the selected model, requirements and the 4096-byte local prompt limit."
                        }
                        Some("projects") => "Could not load the Development project registry.",
                        Some("registerProject") => {
                            "Project not registered. Check the name and select an absolute local Git root."
                        }
                        Some("setProjectPermissions") => {
                            "Project permissions were not changed. Review the selected grants and retry."
                        }
                        Some("tasks" | "taskEvents" | "taskCheckpoints") => {
                            "Could not load task history for this registered project."
                        }
                        Some("createTask") => {
                            "Task not created. Check its title, plan and current project revision."
                        }
                        Some("updateTaskPlan") => {
                            "Task plan was not changed. Confirm the task is active and review its title and plan."
                        }
                        Some("saveTaskProgress" | "saveTaskCheckpoint") => {
                            "Task progress was not saved. Confirm the task is active and try again."
                        }
                        Some("resumeTask") => {
                            "Task could not be inspected. Confirm the project checkout is available and the current read grant is active."
                        }
                        Some("setTaskStatus") => {
                            "Task status was not changed. Review the task's current state."
                        }
                        Some("removeTask") => {
                            "Task record was not removed. Confirm it still exists in this project."
                        }
                        Some("files" | "search" | "read") => {
                            "Project read blocked. Confirm the local checkout is available and this project grants read access."
                        }
                        Some("history" | "abandonRepair") => {
                            "Project history unavailable. Confirm this project grants read access."
                        }
                        Some("restore" | "baseline") => {
                            "Could not restore this checkpoint. Confirm the original commit is still current."
                        }
                        Some("check") => {
                            "Check stopped. Verify the snapshot, protected tests, local compiler and sandbox. Review again before retrying."
                        }
                        Some("stageTrial" | "promoteTrial" | "rollbackTrial") => {
                            "Trial blocked. Recheck the source revision, staged artifacts and approval. The installed app is unchanged."
                        }
                        Some("checkpoint") => {
                            "Checkpoint not saved. Review and run the checks again."
                        }
                        Some("preview") => {
                            "Preview blocked. Match the accepted task criteria, select scoped project references and resolve any unfinished run."
                        }
                        _ => {
                            "Request declined. Check the commit, unique original text and file selection."
                        }
                    };
                    json!({"error":message})
                }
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
            let remote = pin.provider().is_some();
            let mut catalog = if remote {
                models::catalog().unwrap_or_else(|| json!({}))
            } else {
                Value::Null
            };
            if pin.provider() == Some("freellmapi") && c["classification"] == "public" {
                models::router_status(&models::client()?, &mut catalog, true).await;
            }
            if !(local_send(&c, &pin) || remote && cloud::allowed(&c, &pin, &catalog))
                || id.len() != 32
                || !id.bytes().all(|x| x.is_ascii_hexdigit())
                || text.trim().is_empty()
                || text.len() > 4096
                || text.contains('\0')
            {
                emit(json!({"op":"denied"}))?;
                continue;
            }
            if db.begin(g, id, text, &pin.attribution()).await? {
                emit(json!({"op":"pending","id":id}))?;
                let job = timeout(Duration::from_secs(180), async {
                    if remote {
                        cloud::reply(id, text, &pin).await
                    } else {
                        let history = db.history(g, i64::MAX).await?;
                        inference::reply(g, id, text, history, &pin).await
                    }
                });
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
            json!({"op":"history","selected":pin.value(),"galaxy":g,"epoch":epoch,"older":before!=i64::MAX,"rows":db.history(g,before).await?}),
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
