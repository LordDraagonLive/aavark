use axum::http::StatusCode;
use sqlx::PgPool;
use std::{env, path::PathBuf, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
    time::{sleep, timeout},
};

static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

pub struct Job {
    pub pool: PgPool,
    pub token: String,
    pub galaxy: String,
    pub thread: String,
    pub revision: i64,
    pub task: String,
    pub argument: String,
}

impl Job {
    pub async fn step(
        &self,
        action: &str,
        proof: Option<&str>,
        after: i64,
    ) -> Result<(String, bool, bool), StatusCode> {
        sqlx::query_as(
            "SELECT result::text,coalesce((result->>'launch')::boolean,false),
             coalesce(result->>'state'='running',false)
            FROM public.work($1,$2,$3,$4,$5,$6,$7,$8,$9) AS result",
        )
        .bind(&self.token)
        .bind(&self.galaxy)
        .bind(&self.thread)
        .bind(self.revision)
        .bind(&self.task)
        .bind(action)
        .bind(&self.argument)
        .bind(proof)
        .bind(after)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
    }

    pub async fn run(self) {
        let result = timeout(Duration::from_secs(15), async {
            let _slot = SLOTS.try_acquire().map_err(|_| ())?;
            let (_, _, active) = self.step("events", None, 0).await.map_err(|_| ())?;
            if !active {
                return Err(());
            }
            self.stream().await
        })
        .await;
        // A cancelled or inaccessible job cannot be turned back into a success.
        let outcome = if matches!(result, Ok(Ok(()))) {
            "complete"
        } else {
            "failed"
        };
        let _ = self.step(outcome, None, 0).await;
    }

    async fn stream(&self) -> Result<(), ()> {
        let work = PathBuf::from(env::var_os("FIXTURE_PI_DIR").ok_or(())?);
        let pi = work.parent().ok_or(())?;
        let mut child = Command::new(env::var_os("FIXTURE_NODE").ok_or(())?)
            .current_dir(&work)
            .env_clear()
            .env("SystemRoot", env::var_os("SystemRoot").ok_or(())?)
            .args(["--permission", "--max-old-space-size=128"])
            .arg(format!(
                "--allow-fs-read={}",
                pi.join("node_modules").display()
            ))
            .arg(format!(
                "--allow-fs-read={}",
                pi.join("package.json").display()
            ))
            .arg(work.join("worker.js"))
            .arg("offline-v1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| ())?;
        let mut output = child.stdout.take().ok_or(())?;
        let mut control = child.stdin.take().ok_or(())?;
        for (action, expected) in [
            ("delta1", b"\"Local \"\n" as &[u8]),
            ("delta2", b"\"reply.\"\n"),
        ] {
            let mut frame = vec![0; expected.len()];
            output.read_exact(&mut frame).await.map_err(|_| ())?;
            if frame != expected {
                return Err(());
            }
            let (_, _, running) = self.step(action, None, 0).await.map_err(|_| ())?;
            if !running {
                return Err(());
            }
            // Allow an observable pause for the synthetic reconnect/cancel probe.
            sleep(Duration::from_millis(750)).await;
            let (_, _, running) = self.step("events", None, 0).await.map_err(|_| ())?;
            if !running {
                control.write_all(b"cancel\n").await.map_err(|_| ())?;
                let mut end = [0; 8];
                output.read_exact(&mut end).await.map_err(|_| ())?;
                if &end == b"aborted\n" && child.wait().await.map_err(|_| ())?.success() {
                    println!("ABORTED_AND_REAPED");
                    let _ = std::io::Write::flush(&mut std::io::stdout());
                }
                return Err(());
            }
            control.write_all(b"next\n").await.map_err(|_| ())?;
        }
        let mut end = [0; 5];
        output.read_exact(&mut end).await.map_err(|_| ())?;
        if &end != b"stop\n" || !child.wait().await.map_err(|_| ())?.success() {
            return Err(());
        }
        Ok(())
    }
}
