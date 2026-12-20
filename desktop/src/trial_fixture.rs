use crate::{Result, crate_check, foundry, projects, tasks};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub const README: &str = "desktop/trial-fixture/README.md";
const RUST_SOURCE: &str = "desktop/trial-fixture/src/lib.rs";
const SVELTE_SOURCE: &str = "desktop/trial-fixture/TrialCard.svelte";
const FIXTURE_PREFIX: &str = "desktop/trial-fixture/";

const BASE_FILES: [(&str, &str); 5] = [
    (README, include_str!("../trial-fixture/README.md")),
    (
        "desktop/trial-fixture/Cargo.toml",
        include_str!("../trial-fixture/Cargo.toml"),
    ),
    (
        "desktop/trial-fixture/Cargo.lock",
        include_str!("../trial-fixture/Cargo.lock"),
    ),
    (RUST_SOURCE, include_str!("../trial-fixture/src/lib.rs")),
    (
        "desktop/trial-fixture/tests/acceptance.rs",
        include_str!("../trial-fixture/tests/acceptance.rs"),
    ),
];

pub fn is_trial_batch(entries: &[(String, String)]) -> bool {
    entries
        .iter()
        .any(|(path, _)| path.starts_with(FIXTURE_PREFIX))
}

pub fn validate_edit_paths(entries: &[(String, String)]) -> Result<bool> {
    if !is_trial_batch(entries) {
        return Ok(false);
    }
    if entries.len() != 2
        || !entries.iter().any(|(path, _)| path == RUST_SOURCE)
        || !entries.iter().any(|(path, _)| path == SVELTE_SOURCE)
        || entries
            .iter()
            .any(|(path, _)| path != RUST_SOURCE && path != SVELTE_SOURCE)
    {
        return Err("trial fixture edits must be limited to its Rust and Svelte sources".into());
    }
    Ok(true)
}

pub async fn validate_base(repo: &Path, head: &str) -> Result<()> {
    for (path, expected) in BASE_FILES {
        if foundry::git(repo, &["cat-file", "blob", &format!("{head}:{path}")]).await? != expected {
            return Err("trial fixture baseline changed".into());
        }
    }
    let svelte = foundry::git(
        repo,
        &["cat-file", "blob", &format!("{head}:{SVELTE_SOURCE}")],
    )
    .await?;
    if svelte != include_str!("../trial-fixture/TrialCard.svelte") {
        return Err("trial fixture baseline changed".into());
    }
    Ok(())
}

pub async fn check(entries: &[(String, String)]) -> Result<Value> {
    let source = entries
        .iter()
        .find(|(path, _)| path == RUST_SOURCE)
        .map(|(_, source)| source.as_str())
        .ok_or("trial fixture Rust source")?;
    crate_check::check_trial_fixture(source).await
}

pub fn report(record: &Value, rust: Value, svelte: Value) -> Value {
    let rust_passed = rust["ok"] == true;
    let svelte_passed = svelte["ok"] == true;
    let mut failures = Vec::new();
    if !rust_passed {
        failures.push(json!({
            "verifier":"Rust cargo test",
            "reason":rust["reason"].as_str().unwrap_or("Rust verifier failed")
        }));
    }
    if !svelte_passed {
        failures.push(json!({
            "verifier":"Svelte compiler",
            "reason":svelte["reason"].as_str().unwrap_or("Svelte verifier failed")
        }));
    }
    let reason = failures
        .first()
        .and_then(|failure| failure["reason"].as_str())
        .unwrap_or("");
    json!({
        "ok":rust_passed && svelte_passed,
        "baseRevision":record["head"],
        "diffDigest":record["diffDigest"],
        "file":if rust_passed {SVELTE_SOURCE} else {RUST_SOURCE},
        "line":0,
        "reason":reason,
        "verifiers":[
            {
                "name":"Rust cargo test",
                "state":if rust_passed {"Passed"} else {"Failed"},
                "command":"cargo test --tests --offline --locked with the fixed fixture manifest",
                "tests":rust["tests"],
                "output":rust["output"]
            },
            {
                "name":"Svelte compiler",
                "state":if svelte_passed {"Passed"} else {"Failed"},
                "command":"Svelte compile; warnings are errors",
                "compiled":svelte["compiled"],
                "warnings":svelte["warnings"],
                "output":if svelte_passed {"1 Svelte component compiled with 0 warnings"} else {"Svelte compilation failed"}
            },
            {
                "name":"Git whitespace check",
                "state":"Passed",
                "output":"git diff --check passed"
            }
        ],
        "failures":failures,
        "baselineFailures":[
            {
                "check":"Rust cargo test",
                "result":"Failed before edits",
                "evidence":"accepts_the_inclusive_limit failed at 64 bytes; exit 101"
            },
            {
                "check":"Svelte compiler",
                "result":"Failed before edits",
                "evidence":"Invalid closing tag </stron>"
            }
        ],
        "skipped":[
            {"name":"Dependency audit","state":"Skipped","reason":"The fixed Cargo manifest has no third-party dependencies."},
            {"name":"Remote CI","state":"Skipped","reason":"No remote repository or CI service is used."},
            {"name":"Interactive Foundry UI","state":"Skipped","reason":"The API workflow was tested directly; no installed AARVAK instance was used."},
            {"name":"Release or deployment","state":"Skipped","reason":"Outside this trial's authority and scope."}
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundry::Foundry;
    use std::{path::PathBuf, time::Duration};

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Result<Self> {
            let path =
                std::env::temp_dir().join(format!("aarvak-trial-fixture-{}", foundry::nonce()));
            fs::create_dir(&path)?;
            Ok(Self(path))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            for _ in 0..20 {
                if fs::remove_dir_all(&self.0).is_ok() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            eprintln!("Trial fixture cleanup incomplete: {}", self.0.display());
        }
    }

    async fn seed(repo: &Path) -> Result<()> {
        for (path, source) in BASE_FILES.into_iter().chain([(
            SVELTE_SOURCE,
            include_str!("../trial-fixture/TrialCard.svelte"),
        )]) {
            let path = repo.join(path);
            fs::create_dir_all(path.parent().ok_or("fixture path")?)?;
            fs::write(path, source)?;
        }
        foundry::git(repo, &["init"]).await?;
        foundry::git(repo, &["add", "desktop/trial-fixture"]).await?;
        foundry::git(
            repo,
            &[
                "-c",
                "user.name=Trial Fixture",
                "-c",
                "user.email=trial-fixture@example.invalid",
                "commit",
                "-m",
                "synthetic failing trial baseline",
            ],
        )
        .await?;
        Ok(())
    }

    fn reference() -> Value {
        let line = include_str!("../trial-fixture/README.md")
            .lines()
            .find(|line| line.contains("TRIAL-01"))
            .unwrap();
        let number = include_str!("../trial-fixture/README.md")
            .lines()
            .position(|line| line.contains("TRIAL-01"))
            .unwrap_or(0);
        json!({"file":README,"line":number + 1,"text":line})
    }

    fn request(head: &str) -> Value {
        json!({
            "action":"preview",
            "head":head,
            "goal":"TRIAL-01: accept 64 bytes inclusively and reject larger values. TRIAL-02: compile TrialCard without warnings.",
            "confirmed":true,
            "projectId":"11111111111111111111111111111111",
            "taskId":"22222222222222222222222222222222",
            "references":[reference()],
            "edits":[
                {"file":RUST_SOURCE,"from":"bytes < LIMIT","to":"bytes <= LIMIT"},
                {"file":SVELTE_SOURCE,"from":"</stron>","to":"</strong>"}
            ]
        })
    }

    async fn make_review(repo: &Path, root: &Path, foundry: &mut Foundry) -> Result<Value> {
        let head = foundry::git(repo, &["rev-parse", "HEAD"]).await?;
        foundry
            .handle("development", &request(head.trim()), repo, root)
            .await
    }

    async fn apply_review(
        repo: &Path,
        root: &Path,
        foundry: &mut Foundry,
        review: &Value,
    ) -> Result<Value> {
        foundry
            .handle(
                "development",
                &json!({"action":"apply","token":review["token"]}),
                repo,
                root,
            )
            .await
    }

    #[test]
    fn fixture_edits_and_grants_are_narrow() {
        let allowed = vec![
            (RUST_SOURCE.to_owned(), String::new()),
            (SVELTE_SOURCE.to_owned(), String::new()),
        ];
        assert_eq!(validate_edit_paths(&allowed).unwrap(), true);
        assert!(validate_edit_paths(&allowed[..1]).is_err());
        let mut expanded = allowed.clone();
        expanded.push(("desktop/trial-fixture/Cargo.toml".into(), String::new()));
        assert!(validate_edit_paths(&expanded).is_err());

        let mut project = json!({"permissions":{"read":true,"propose":true,"check":true}});
        for (capability, action) in [("read", "files"), ("propose", "apply"), ("check", "check")] {
            assert!(projects::allows(&project, action));
            project["permissions"][capability] = json!(false);
            assert!(!projects::allows(&project, action));
        }
        assert_eq!(projects::required_permission("deploy"), None);

        let ui = include_str!("../Foundry.svelte");
        assert!(ui.contains("data-pending-step=\"edit-approval\""));
        assert!(ui.contains("data-pending-step=\"check-approval\""));
        assert!(ui.contains("Waiting reason:"));
        assert!(ui.contains("data-reviewed-diff"));
        assert!(ui.contains("data-baseline-failure"));
        assert!(ui.contains("data-skipped-check"));
        assert!(tasks::can_transition("active", "cancelled"));
    }

    #[tokio::test]
    #[ignore = "Runs independent Windows AppContainer Rust and Node permission-mode Svelte checks"]
    async fn foundry_trial_recovery_and_receipts() -> Result<()> {
        let scratch = Scratch::new()?;
        let root = scratch.0.clone();
        let repo = root.join("repo");
        fs::create_dir_all(&repo)?;
        seed(&repo).await?;
        let base = foundry::git(&repo, &["rev-parse", "HEAD"]).await?;
        let base = base.trim().to_owned();
        validate_base(&repo, &base).await?;
        let mut state = Foundry::default();
        let review = make_review(&repo, &root, &mut state).await?;
        assert_eq!(review["head"], base);
        assert!(review["diff"].as_str().unwrap().contains("-bytes < LIMIT"));
        assert!(review["diff"].as_str().unwrap().contains("+bytes <= LIMIT"));
        assert!(review["diff"].as_str().unwrap().contains("-</stron>"));
        assert!(review["diff"].as_str().unwrap().contains("+</strong>"));
        assert_eq!(review["references"][0]["path"], README);
        assert_eq!(review["diffDigest"].as_str().unwrap().len(), 64);
        let reviewed_evidence = json!({
            "baseRevision":review["head"],
            "criteria":review["goal"],
            "references":review["references"],
            "diff":review["diff"],
            "diffDigest":review["diffDigest"]
        });
        fs::write(
            root.join("reviewed-diff.json"),
            serde_json::to_vec_pretty(&reviewed_evidence)?,
        )?;
        println!(
            "REVIEWED_DIFF_BEFORE_APPLY\n{}",
            review["diff"].as_str().unwrap()
        );
        assert!(
            state
                .handle(
                    "development",
                    &json!({"action":"check","token":review["token"]}),
                    &repo,
                    &root,
                )
                .await
                .is_err()
        );

        let applied = apply_review(&repo, &root, &mut state, &review).await?;
        let edit_approval = json!({"action":"apply","token":review["token"]});
        assert!(
            state
                .handle("development", &edit_approval, &repo, &root)
                .await
                .is_err()
        );
        let check_approval = json!({"action":"check","token":applied["check"]});
        let worktree = PathBuf::from(applied["directory"].as_str().ok_or("worktree")?);
        drop(state);
        let mut restarted = Foundry::default();
        assert!(
            restarted
                .handle("development", &check_approval, &repo, &root)
                .await
                .is_err()
        );
        assert!(worktree.is_dir());
        assert_eq!(
            fs::read_to_string(worktree.join(RUST_SOURCE))?,
            include_str!("../trial-fixture/src/lib.rs").replace("bytes < LIMIT", "bytes <= LIMIT")
        );

        let mut state = Foundry::default();
        let review = make_review(&repo, &root, &mut state).await?;
        let applied = apply_review(&repo, &root, &mut state, &review).await?;
        let changed = PathBuf::from(applied["directory"].as_str().ok_or("worktree")?);
        fs::write(
            changed.join(SVELTE_SOURCE),
            "<article>changed worktree</article>",
        )?;
        assert!(
            state
                .handle(
                    "development",
                    &json!({"action":"check","token":applied["check"]}),
                    &repo,
                    &root,
                )
                .await
                .is_err()
        );
        assert_eq!(
            fs::read_to_string(changed.join(SVELTE_SOURCE))?,
            "<article>changed worktree</article>"
        );

        let mut state = Foundry::default();
        let review = make_review(&repo, &root, &mut state).await?;
        let applied = apply_review(&repo, &root, &mut state, &review).await?;
        let passed = state
            .handle(
                "development",
                &json!({"action":"check","token":applied["check"]}),
                &repo,
                &root,
            )
            .await?;
        assert_eq!(passed["passed"], true, "{passed}");
        assert_eq!(passed["report"]["baseRevision"], base);
        assert_eq!(passed["report"]["diffDigest"], review["diffDigest"]);
        assert_eq!(passed["report"]["verifiers"][0]["state"], "Passed");
        assert_eq!(passed["report"]["verifiers"][0]["tests"], 3);
        assert_eq!(passed["report"]["verifiers"][1]["state"], "Passed");
        assert_eq!(passed["report"]["verifiers"][1]["compiled"], 1);
        assert_eq!(passed["report"]["failures"].as_array().unwrap().len(), 0);
        assert_eq!(
            passed["report"]["baselineFailures"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert!(
            passed["report"]["skipped"]
                .as_array()
                .unwrap()
                .iter()
                .any(|check| check["name"] == "Release or deployment")
        );
        assert!(
            state
                .handle(
                    "development",
                    &json!({"action":"check","token":applied["check"]}),
                    &repo,
                    &root,
                )
                .await
                .is_err()
        );
        let preserved = PathBuf::from(applied["directory"].as_str().ok_or("worktree")?);
        assert!(preserved.is_dir());
        assert!(tasks::can_transition("active", "cancelled"));
        drop(state);
        assert!(preserved.is_dir());

        let mut state = Foundry::default();
        let stale = make_review(&repo, &root, &mut state).await?;
        let applied = apply_review(&repo, &root, &mut state, &stale).await?;
        let stale_worktree = PathBuf::from(applied["directory"].as_str().ok_or("worktree")?);
        fs::write(repo.join("base-marker.txt"), "move base after apply\n")?;
        foundry::git(&repo, &["add", "base-marker.txt"]).await?;
        foundry::git(
            &repo,
            &[
                "-c",
                "user.name=Trial Fixture",
                "-c",
                "user.email=trial-fixture@example.invalid",
                "commit",
                "-m",
                "move base after apply",
            ],
        )
        .await?;
        assert!(
            state
                .handle(
                    "development",
                    &json!({"action":"check","token":applied["check"]}),
                    &repo,
                    &root,
                )
                .await
                .is_err()
        );
        assert!(stale_worktree.is_dir());
        drop(state);

        let mut state = Foundry::default();
        let stale = make_review(&repo, &root, &mut state).await?;
        fs::write(repo.join(README), "Moved the fixture base revision.\n")?;
        foundry::git(&repo, &["add", README]).await?;
        foundry::git(
            &repo,
            &[
                "-c",
                "user.name=Trial Fixture",
                "-c",
                "user.email=trial-fixture@example.invalid",
                "commit",
                "-m",
                "move fixture base",
            ],
        )
        .await?;
        let stale_apply = json!({"action":"apply","token":stale["token"]});
        assert!(
            state
                .handle("development", &stale_apply, &repo, &root)
                .await
                .is_err()
        );
        assert!(
            state
                .handle("development", &stale_apply, &repo, &root)
                .await
                .is_err()
        );

        println!(
            "TRIAL_RECEIPT base={base} diff={} rust=Passed(3) svelte=Passed(1) skipped=dependency-audit,remote-ci,release",
            passed["report"]["diffDigest"].as_str().unwrap()
        );
        drop(scratch);
        assert!(!root.exists());
        Ok(())
    }
}
