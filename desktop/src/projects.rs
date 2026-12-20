use crate::{
    Result, foundry,
    storage::{self, Database},
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const MAX_PROJECTS: usize = 32;

pub async fn list(db: &Database, galaxy: &str) -> Result<Value> {
    let projects = db.projects(galaxy).await?;
    if let Some(project) = projects
        .iter()
        .find(|row| row["id"] == storage::DEFAULT_PROJECT_ID)
    {
        if project["name"] != "AARVAK" || project["builtin"] != true {
            return Err("invalid default project".into());
        }
    } else {
        db.record_project(
            galaxy,
            storage::DEFAULT_PROJECT_ID,
            &json!({
                "name":"AARVAK",
                "builtin":true,
                "permissions":{"read":true,"propose":true,"check":true}
            }),
        )
        .await?;
    }
    Ok(json!({"projects":db.projects(galaxy).await?}))
}

pub async fn register(
    db: &Database,
    galaxy: &str,
    name: &str,
    selected_path: &str,
) -> Result<Value> {
    let name = name.trim();
    if galaxy != "development"
        || name.is_empty()
        || name.len() > 64
        || name.chars().any(char::is_control)
        || selected_path.is_empty()
        || selected_path.len() > 4096
        || selected_path.chars().any(char::is_control)
    {
        return Err("invalid project name or local path".into());
    }
    let root = local_git_root(Path::new(selected_path)).await?;
    let root_text = root
        .into_os_string()
        .into_string()
        .map_err(|_| "project path encoding")?;
    let projects = list(db, galaxy).await?["projects"]
        .as_array()
        .cloned()
        .ok_or("project list")?;
    if projects.len() >= MAX_PROJECTS {
        return Err("project limit".into());
    }
    let normalized = root_text.to_lowercase();
    if projects.iter().any(|project| {
        project["path"]
            .as_str()
            .is_some_and(|path| path.to_lowercase() == normalized)
    }) {
        return Err("project already registered".into());
    }
    let id = foundry::nonce();
    let project = json!({
        "name":name,
        "path":root_text,
        "builtin":false,
        "permissions":{"read":false,"propose":false,"check":false}
    });
    db.record_project(galaxy, &id, &project).await?;
    Ok(json!({"project":db.project(galaxy, &id).await?.ok_or("project")?}))
}

pub async fn set_permissions(
    db: &Database,
    galaxy: &str,
    project_id: &str,
    permissions: &Value,
) -> Result<Value> {
    if galaxy != "development"
        || !valid_id(project_id)
        || !["read", "propose", "check"]
            .iter()
            .all(|key| permissions[*key].is_boolean())
    {
        return Err("invalid project permissions".into());
    }
    let mut project = db
        .project(galaxy, project_id)
        .await?
        .ok_or("project not found")?;
    project["permissions"] = json!({
        "read":permissions["read"],
        "propose":permissions["propose"],
        "check":permissions["check"]
    });
    db.update_project(galaxy, project_id, &project).await?;
    Ok(json!({"project":db.project(galaxy, project_id).await?.ok_or("project")?}))
}

pub async fn resolve(
    db: &Database,
    galaxy: &str,
    project_id: &str,
    default_root: &Path,
) -> Result<(PathBuf, Value)> {
    let project = db
        .project(galaxy, project_id)
        .await?
        .ok_or("project not registered")?;
    let root = if project_id == storage::DEFAULT_PROJECT_ID {
        local_git_root(default_root).await?
    } else {
        local_git_root(Path::new(project["path"].as_str().ok_or("project path")?)).await?
    };
    Ok((root, project))
}

pub fn required_permission(action: &str) -> Option<&'static str> {
    match action {
        "files" | "search" | "read" | "history" | "abandonRepair" => Some("read"),
        "suggest" | "repair" | "preview" | "apply" | "restore" | "baseline" => Some("propose"),
        "check" | "checkpoint" | "stageTrial" | "promoteTrial" | "rollbackTrial" => Some("check"),
        _ => None,
    }
}

pub fn granted(project: &Value, capability: &str) -> bool {
    project["permissions"][capability] == true
}

pub fn allows(project: &Value, action: &str) -> bool {
    required_permission(action).is_some_and(|capability| granted(project, capability))
}

async fn local_git_root(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute() {
        return Err("project path must be absolute".into());
    }
    let selected = path.canonicalize()?;
    if !selected.is_dir() {
        return Err("project path must be a directory".into());
    }
    let top = foundry::git(&selected, &["rev-parse", "--show-toplevel"]).await?;
    let root = PathBuf::from(top.trim()).canonicalize()?;
    if !same_path(&root, &selected) {
        return Err("select the repository root".into());
    }
    let in_worktree = foundry::git(&root, &["rev-parse", "--is-inside-work-tree"]).await?;
    if in_worktree.trim() != "true" {
        return Err("not a local Git worktree".into());
    }
    Ok(root)
}

fn same_path(left: &Path, right: &Path) -> bool {
    left.as_os_str()
        .to_string_lossy()
        .eq_ignore_ascii_case(&right.as_os_str().to_string_lossy())
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn project_actions_require_the_matching_capability() {
        assert_eq!(required_permission("files"), Some("read"));
        assert_eq!(required_permission("history"), Some("read"));
        assert_eq!(required_permission("suggest"), Some("propose"));
        assert_eq!(required_permission("apply"), Some("propose"));
        assert_eq!(required_permission("check"), Some("check"));
        assert_eq!(required_permission("checkpoint"), Some("check"));
        assert_eq!(required_permission("unknown"), None);

        let project = json!({"permissions":{"read":true,"propose":false,"check":true}});
        assert!(granted(&project, "read"));
        assert!(!granted(&project, "propose"));
        assert!(granted(&project, "check"));
        assert!(allows(&project, "files"));
        assert!(!allows(&project, "preview"));
        assert!(allows(&project, "check"));
        assert!(!allows(&project, "unknown"));
    }

    #[tokio::test]
    async fn project_path_must_be_the_local_git_root() -> Result<()> {
        let root = std::env::temp_dir().join(format!("aarvak-project-{}", foundry::nonce()));
        fs::create_dir_all(root.join("nested"))?;
        let result = async {
            foundry::git(&root, &["init"]).await?;
            assert_eq!(local_git_root(&root).await?, root.canonicalize()?);
            assert!(local_git_root(&root.join("nested")).await.is_err());
            assert!(local_git_root(Path::new("relative")).await.is_err());
            Ok(())
        }
        .await;
        fs::remove_dir_all(&root)?;
        result
    }
}
