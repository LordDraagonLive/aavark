use crate::{Result, foundry, projects, storage::Database};
use serde_json::{Value, json};
use std::path::Path;

const MAX_TASK_TITLE: usize = 120;
const MAX_TASK_PLAN: usize = 2000;
const MAX_TASK_PROGRESS: usize = 4000;
const MAX_REVISION: usize = 64;

pub async fn list(db: &Database, project_id: &str, before: Option<i64>) -> Result<Value> {
    db.foundry_tasks("development", project_id, before).await
}

pub async fn create(
    db: &Database,
    project_id: &str,
    repo: &Path,
    title: &str,
    plan: &str,
) -> Result<Value> {
    let title = title.trim();
    let plan = plan.trim();
    if !valid_text(title, MAX_TASK_TITLE, false) || !valid_text(plan, MAX_TASK_PLAN, false) {
        return Err("invalid task title or plan".into());
    }
    let head = foundry::git(repo, &["rev-parse", "HEAD"])
        .await?
        .trim()
        .to_owned();
    if !valid_revision(&head) {
        return Err("invalid project revision".into());
    }
    let id = foundry::nonce();
    let event_id = foundry::nonce();
    let task = json!({
        "title":title,
        "plan":plan,
        "progress":"",
        "status":"idle",
        "baseHead":head
    });
    let event =
        json!({"kind":"created","text":"Task created from the current committed revision."});
    db.create_foundry_task("development", project_id, &id, &task, &event_id, &event)
        .await?;
    Ok(json!({"task":db.foundry_task("development", project_id, &id).await?.ok_or("task")?}))
}

/// Explicitly starts Bernard for an idle task. Creating or reopening a task
/// never starts execution implicitly.
pub async fn start(db: &Database, project_id: &str, task_id: &str) -> Result<Value> {
    let mut task = db
        .foundry_task("development", project_id, task_id)
        .await?
        .ok_or("task not found")?;
    if task["status"] != "idle" {
        return Err("only idle tasks can be started".into());
    }
    task["status"] = json!("active");
    let event_id = foundry::nonce();
    let event = json!({"kind":"started","text":"Bernard started explicitly by the owner."});
    db.update_foundry_task_with_event("development", project_id, task_id, &task, &event_id, &event)
        .await?;
    Ok(json!({"task":db.foundry_task("development", project_id, task_id).await?.ok_or("task")?}))
}

pub async fn progress(db: &Database, project_id: &str, task_id: &str, note: &str) -> Result<Value> {
    let note = note.trim();
    if !valid_text(note, MAX_TASK_PROGRESS, false) {
        return Err("invalid task progress note".into());
    }
    let mut task = db
        .foundry_task("development", project_id, task_id)
        .await?
        .ok_or("task not found")?;
    if !matches!(task["status"].as_str(), Some("active" | "blocked")) {
        return Err("task is not active".into());
    }
    task["progress"] = json!(note);
    let event_id = foundry::nonce();
    let event = json!({"kind":"progress","text":note});
    db.update_foundry_task_with_event("development", project_id, task_id, &task, &event_id, &event)
        .await?;
    Ok(json!({"task":db.foundry_task("development", project_id, task_id).await?.ok_or("task")?}))
}

pub async fn edit_plan(
    db: &Database,
    project_id: &str,
    task_id: &str,
    title: &str,
    plan: &str,
) -> Result<Value> {
    let title = title.trim();
    let plan = plan.trim();
    if !valid_text(title, MAX_TASK_TITLE, false) || !valid_text(plan, MAX_TASK_PLAN, false) {
        return Err("invalid task title or plan".into());
    }
    let mut task = db
        .foundry_task("development", project_id, task_id)
        .await?
        .ok_or("task not found")?;
    if !matches!(task["status"].as_str(), Some("active" | "blocked")) {
        return Err("task is not active".into());
    }
    task["title"] = json!(title);
    task["plan"] = json!(plan);
    let event_id = foundry::nonce();
    let event = json!({"kind":"plan_updated","text":"Task title and plan updated by the owner."});
    db.update_foundry_task_with_event("development", project_id, task_id, &task, &event_id, &event)
        .await?;
    Ok(json!({"task":db.foundry_task("development", project_id, task_id).await?.ok_or("task")?}))
}

pub async fn save_checkpoint(db: &Database, project_id: &str, task_id: &str) -> Result<Value> {
    let task = db
        .foundry_task("development", project_id, task_id)
        .await?
        .ok_or("task not found")?;
    let id = foundry::nonce();
    let checkpoint = json!({
        "title":task["title"],
        "plan":task["plan"],
        "progress":task["progress"]
    });
    db.record_foundry_task_checkpoint("development", project_id, task_id, &id, &checkpoint)
        .await?;
    let saved = db
        .foundry_task_checkpoints("development", project_id, Some(task_id), None)
        .await?;
    let checkpoint = saved["checkpoints"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == id))
        .cloned()
        .ok_or("task checkpoint")?;
    Ok(json!({"checkpoint":checkpoint}))
}

pub async fn checkpoints(
    db: &Database,
    project_id: &str,
    task_id: Option<&str>,
    before: Option<i64>,
) -> Result<Value> {
    db.foundry_task_checkpoints("development", project_id, task_id, before)
        .await
}

pub async fn events(
    db: &Database,
    project_id: &str,
    task_id: &str,
    before: Option<i64>,
) -> Result<Value> {
    db.foundry_task_events("development", project_id, task_id, before)
        .await
}

pub async fn resume(
    db: &Database,
    project_id: &str,
    task_id: &str,
    repo: &Path,
    worktree_root: &Path,
    permissions: &Value,
) -> Result<Value> {
    let mut task = db
        .foundry_task("development", project_id, task_id)
        .await?
        .ok_or("task not found")?;
    let recovery = match db
        .foundry_task_run("development", project_id, task_id)
        .await?
    {
        Some(run) => {
            Some(foundry::inspect_task_run(repo, worktree_root, &task, &run, permissions).await?)
        }
        None => None,
    };
    if !projects::granted(permissions, "read") {
        if let Some(recovery) = recovery {
            task["recovery"] = recovery;
        }
        return Ok(json!({
            "error":"Project read permission is revoked. The task was not resumed and its worktree was not inspected.",
            "task":task
        }));
    }
    if let Some(recovery) = recovery.as_ref()
        && recovery["permissionGranted"] == false
    {
        task["recovery"] = recovery.clone();
        return Ok(json!({
            "error":"The current grant required by this run is revoked. No approval was restored.",
            "task":task
        }));
    }
    let head = foundry::git(repo, &["rev-parse", "HEAD"])
        .await?
        .trim()
        .to_owned();
    if !valid_revision(&head) {
        return Err("invalid project revision".into());
    }
    if head != task["baseHead"] {
        if task["status"] != "stale" {
            task["status"] = json!("stale");
            task["currentHead"] = json!(head);
            let event_id = foundry::nonce();
            let event = json!({
                "kind":"stale",
                "text":"Project HEAD changed. Resume is blocked; create a new task for the new revision."
            });
            db.update_foundry_task_with_event(
                "development",
                project_id,
                task_id,
                &task,
                &event_id,
                &event,
            )
            .await?;
        }
        let mut task = db
            .foundry_task("development", project_id, task_id)
            .await?
            .ok_or("task not found")?;
        if let Some(recovery) = recovery {
            task["recovery"] = recovery;
        }
        return Ok(json!({
            "error":"The project revision changed. This task is stale; create a new task for the current revision.",
            "task":task
        }));
    }
    if !matches!(task["status"].as_str(), Some("active" | "blocked")) {
        return Err("only active or blocked tasks can be resumed".into());
    }
    task["status"] = json!("active");
    let event_id = foundry::nonce();
    let event = json!({
        "kind":"resumed",
        "text":"Saved plan and progress reopened. No worktree, proposal, or approval was restored."
    });
    db.update_foundry_task_with_event("development", project_id, task_id, &task, &event_id, &event)
        .await?;
    let task = db
        .foundry_task("development", project_id, task_id)
        .await?
        .ok_or("task not found")?;
    let mut task = task;
    if let Some(recovery) = recovery {
        task["recovery"] = recovery;
    }
    let events = db
        .foundry_task_events("development", project_id, task_id, None)
        .await?;
    Ok(json!({"task":task,"events":events["events"],"eventsBefore":events["nextBefore"]}))
}

pub async fn set_status(
    db: &Database,
    project_id: &str,
    task_id: &str,
    status: &str,
) -> Result<Value> {
    if !matches!(status, "blocked" | "cancelled" | "completed") {
        return Err("invalid task status".into());
    }
    let mut task = db
        .foundry_task("development", project_id, task_id)
        .await?
        .ok_or("task not found")?;
    let previous = task["status"].as_str().ok_or("task status")?.to_owned();
    if !can_transition(&previous, status) {
        return Err("task status transition denied".into());
    }
    task["status"] = json!(status);
    let event_id = foundry::nonce();
    let event =
        json!({"kind":"status","text":format!("Task status changed from {previous} to {status}.")});
    db.update_foundry_task_with_event("development", project_id, task_id, &task, &event_id, &event)
        .await?;
    Ok(json!({"task":db.foundry_task("development", project_id, task_id).await?.ok_or("task")?}))
}

pub(super) fn can_transition(previous: &str, next: &str) -> bool {
    match previous {
        "active" => matches!(next, "blocked" | "cancelled" | "completed"),
        "blocked" => matches!(next, "cancelled" | "completed"),
        "stale" => matches!(next, "cancelled" | "completed"),
        _ => false,
    }
}

pub async fn remove(db: &Database, project_id: &str, task_id: &str) -> Result<Value> {
    db.remove_foundry_task("development", project_id, task_id)
        .await?;
    Ok(json!({"removed":task_id,"checkpointsRetained":true,"worktreesRetained":true}))
}

pub fn valid_revision(revision: &str) -> bool {
    (40..=MAX_REVISION).contains(&revision.len())
        && revision.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn valid_text(text: &str, max_len: usize, allow_empty: bool) -> bool {
    (!text.is_empty() || allow_empty)
        && text.len() <= max_len
        && !text
            .chars()
            .any(|character| character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_revisions_and_text_are_bounded() {
        assert!(valid_revision(&"a".repeat(40)));
        assert!(valid_revision(&"a".repeat(64)));
        assert!(!valid_revision(&"a".repeat(39)));
        assert!(!valid_revision(&"g".repeat(40)));
        assert!(valid_text("A task", MAX_TASK_TITLE, false));
        assert!(!valid_text("", MAX_TASK_TITLE, false));
        assert!(!valid_text(
            &"x".repeat(MAX_TASK_TITLE + 1),
            MAX_TASK_TITLE,
            false
        ));
        assert!(!valid_text("secret\u{7}", MAX_TASK_PROGRESS, false));
    }

    #[test]
    fn task_status_transitions_are_bounded() {
        assert!(!can_transition("idle", "completed"));
        assert!(can_transition("active", "blocked"));
        assert!(can_transition("active", "cancelled"));
        assert!(can_transition("active", "completed"));
        assert!(can_transition("blocked", "cancelled"));
        assert!(can_transition("blocked", "completed"));
        assert!(can_transition("stale", "cancelled"));
        assert!(can_transition("stale", "completed"));
        assert!(!can_transition("blocked", "active"));
        assert!(!can_transition("stale", "active"));
        assert!(!can_transition("cancelled", "active"));
        assert!(!can_transition("completed", "active"));
        assert!(!can_transition("active", "active"));
    }
}
