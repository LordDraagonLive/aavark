use crate::Result;
use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit, Nonce,
    aead::{Aead, AeadCore, OsRng, Payload},
};
use serde_json::{Value, json};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};
use std::{
    env,
    fs::{self, File},
    io::Write,
    net::TcpListener,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
use zeroize::Zeroizing;

pub const DEFAULT_PROJECT_ID: &str = "00000000000000000000000000000001";
const TASK_PAGE_SIZE: i64 = 50;

fn project_role(project_id: &str, role: &str) -> String {
    if project_id == DEFAULT_PROJECT_ID {
        role.to_owned()
    } else {
        format!("{role}/{project_id}")
    }
}

fn task_role(project_id: &str, task_id: &str, role: &str) -> String {
    format!("{role}/{project_id}/{task_id}")
}

// The authenticated desktop sends key material only on its private stdin pipe.
pub struct Database {
    pub pool: PgPool,
    pub owner: String,
    cipher: ChaCha20Poly1305,
    _server: Server,
}

struct Server {
    _lock: File,
    bin: PathBuf,
    path: PathBuf,
    started: bool,
}

fn command(bin: &Path, name: &str) -> Command {
    let mut cmd = Command::new(bin.join(name));
    // initdb can crash with STATUS_ACCESS_VIOLATION when launched without
    // both COMSPEC and PATH. Supply system tools even in a stripped environment.
    let system =
        PathBuf::from(env::var_os("SystemRoot").expect("Windows system root")).join("System32");
    cmd.env("COMSPEC", system.join("cmd.exe"))
        .env("PATH", system)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .current_dir(bin);
    cmd
}

impl Drop for Server {
    fn drop(&mut self) {
        if self.started {
            let _ = command(&self.bin, "pg_ctl.exe")
                .arg("-D")
                .arg(&self.path)
                .args(["-w", "-t", "15", "-m", "fast", "stop"])
                .status();
        }
    }
}

impl Server {
    fn start(root: &Path, admin: &str) -> Result<(Self, u16)> {
        let bin = PathBuf::from(env::var("AARVAK_PG")?);
        fs::create_dir_all(root)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(root.join("chat.lock"))?;
        lock.try_lock().map_err(|_| "already-open")?;
        let path = root.join("pg18");
        let mut server = Self {
            _lock: lock,
            bin,
            path,
            started: false,
        };
        if !server.path.try_exists()? {
            let stage = root.join("initializing");
            if stage.try_exists()? {
                return Err("partial-init".into());
            }
            let password = root.join("bootstrap.tmp");
            let mut file = File::options()
                .write(true)
                .create_new(true)
                .open(&password)?;
            let init = (|| -> Result<_> {
                writeln!(file, "{admin}")?;
                drop(file);
                Ok(command(&server.bin, "initdb.exe")
                    .arg("-D")
                    .arg(&stage)
                    .args([
                        "--username=aarvak_setup",
                        "--auth=scram-sha-256",
                        "--pwfile",
                    ])
                    .arg(&password)
                    .args(["--encoding=UTF8", "--no-locale"])
                    .status()?)
            })();
            fs::remove_file(password)?;
            if !init?.success() {
                return Err("init".into());
            }
            fs::rename(stage, &server.path)?;
        }
        let status = command(&server.bin, "pg_ctl.exe")
            .arg("-D")
            .arg(&server.path)
            .arg("status")
            .status()?;
        if status.success() {
            // A previous application crash may have left our own cluster running.
            let pid = fs::read_to_string(server.path.join("postmaster.pid"))?;
            return Ok((server, pid.lines().nth(3).ok_or("port")?.parse()?));
        }
        let port = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
        let settings = format!(
            "-h 127.0.0.1 -p {port} -c max_connections=12 -c shared_buffers=32MB -c log_statement=none -c log_min_error_statement=panic -c log_parameter_max_length_on_error=0"
        );
        let ok = command(&server.bin, "pg_ctl.exe")
            .arg("-D")
            .arg(&server.path)
            .arg("-l")
            .arg(root.join("postgres.log"))
            .args(["-w", "-t", "20", "-o", &settings, "start"])
            .status()?;
        if !ok.success() {
            return Err("startup".into());
        }
        server.started = true;
        Ok((server, port))
    }
}

impl Database {
    pub async fn connect(owner: String, keys: Zeroizing<Vec<u8>>) -> Result<Self> {
        if keys.len() != 96 || owner.len() != 64 || !owner.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("binding".into());
        }
        let root = PathBuf::from(env::var("AARVAK_ROOT")?).join(&owner);
        let password = |bytes: &[u8]| {
            Zeroizing::new(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
        };
        let admin = password(&keys[32..64]);
        let user = password(&keys[64..]);
        let (mut server, port) = Server::start(&root, &admin)?;
        let config = PgConnectOptions::new()
            .host("127.0.0.1")
            .port(port)
            .database("postgres")
            .ssl_mode(PgSslMode::Disable);
        let setup = PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(config.clone().username("aarvak_setup").password(&admin))
            .await?;
        server.started = true;
        let mut tx = setup.begin().await?;
        if !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT FROM pg_roles WHERE rolname='aarvak_chat')",
        )
        .fetch_one(&mut *tx)
        .await?
        {
            // Only hex-encoded random bytes, never user input.
            sqlx::query(&format!(
                "CREATE ROLE aarvak_chat LOGIN PASSWORD '{}'",
                user.as_str()
            ))
            .execute(&mut *tx)
            .await?;
        }
        sqlx::raw_sql(include_str!("schema.sql"))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        setup.close().await;
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .acquire_timeout(Duration::from_secs(4))
            .connect_with(config.username("aarvak_chat").password(&user))
            .await?;
        let db = Self {
            pool,
            owner,
            cipher: ChaCha20Poly1305::new_from_slice(&keys[..32]).unwrap(),
            _server: server,
        };
        for galaxy in crate::GALAXIES {
            let mut tx = db.scoped(galaxy).await?;
            sqlx::query("UPDATE turns SET state='interrupted' WHERE owner=$1 AND galaxy=$2 AND state='pending'")
                .bind(&db.owner).bind(galaxy).execute(&mut *tx).await?;
            tx.commit().await?;
        }
        Ok(db)
    }
    // Transaction-local settings never follow a pooled connection into another request.
    pub(crate) async fn scoped(&self, g: &str) -> Result<sqlx::Transaction<'_, sqlx::Postgres>> {
        if !crate::GALAXIES.contains(&g) {
            return Err("scope".into());
        }
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "SELECT set_config('aarvak.owner',$1,true),set_config('aarvak.galaxy',$2,true)",
        )
        .bind(&self.owner)
        .bind(g)
        .execute(&mut *tx)
        .await?;
        Ok(tx)
    }
    fn aad(&self, g: &str, id: &str, role: &str) -> String {
        format!("v1/{}/{g}/{id}/{role}", self.owner)
    }
    pub(crate) fn seal(&self, g: &str, id: &str, role: &str, text: &str) -> Result<Vec<u8>> {
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let mut bytes = nonce.to_vec();
        bytes.extend(
            self.cipher
                .encrypt(
                    &nonce,
                    Payload {
                        aad: self.aad(g, id, role).as_bytes(),
                        msg: text.as_bytes(),
                    },
                )
                .map_err(|_| "seal")?,
        );
        Ok(bytes)
    }
    pub(crate) fn open(&self, g: &str, id: &str, role: &str, bytes: &[u8]) -> Result<String> {
        if bytes.len() < 28 || bytes.len() > 131100 {
            return Err("invalid length".into());
        }
        let plain = self
            .cipher
            .decrypt(
                Nonce::from_slice(&bytes[..12]),
                Payload {
                    aad: self.aad(g, id, role).as_bytes(),
                    msg: &bytes[12..],
                },
            )
            .map_err(|_| "corrupt")?;
        Ok(String::from_utf8(plain)?)
    }
    pub async fn selection(&self, g: &str) -> Result<crate::models::Pin> {
        let mut tx = self.scoped(g).await?;
        let row = sqlx::query_as::<_, (String, String)>(
            "SELECT model,digest FROM chat_models WHERE owner=$1 AND galaxy=$2",
        )
        .bind(&self.owner)
        .bind(g)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(row
            .map(|(mut name, digest)| {
                if digest == "pi:freellmapi" && name == "auto:aarvak-gemini" {
                    name = crate::models::ROUTER_MODEL.into();
                }
                crate::models::Pin { name, digest }
            })
            .unwrap_or_default())
    }

    pub async fn choose(&self, g: &str, pin: &crate::models::Pin) -> Result<()> {
        let mut tx = self.scoped(g).await?;
        sqlx::query(
            "INSERT INTO chat_models(owner,galaxy,model,digest) VALUES($1,$2,$3,$4)
            ON CONFLICT(owner,galaxy) DO UPDATE SET model=excluded.model,digest=excluded.digest",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(&pin.name)
        .bind(&pin.digest)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn project(&self, g: &str, id: &str) -> Result<Option<Value>> {
        if g != "development" || !valid_foundry_id(id) {
            return Err("scope or project id".into());
        }
        let mut tx = self.scoped(g).await?;
        let row = sqlx::query_as::<_, (String, Vec<u8>)>(
            "SELECT id,payload FROM foundry_projects WHERE owner=$1 AND galaxy=$2 AND id=$3",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        row.map(|(key, payload)| {
            let mut project: Value =
                serde_json::from_str(&self.open(g, &key, "foundry-project", &payload)?)?;
            project["id"] = json!(key);
            Ok(project)
        })
        .transpose()
    }

    pub async fn projects(&self, g: &str) -> Result<Vec<Value>> {
        if g != "development" {
            return Err("scope".into());
        }
        let mut tx = self.scoped(g).await?;
        let rows = sqlx::query_as::<_, (String, Vec<u8>)>(
            "SELECT id,payload FROM foundry_projects WHERE owner=$1 AND galaxy=$2 ORDER BY seq",
        )
        .bind(&self.owner)
        .bind(g)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        rows.into_iter()
            .map(|(key, payload)| {
                let mut project: Value =
                    serde_json::from_str(&self.open(g, &key, "foundry-project", &payload)?)?;
                project["id"] = json!(key);
                Ok(project)
            })
            .collect()
    }

    pub async fn record_project(&self, g: &str, id: &str, project: &Value) -> Result<()> {
        if g != "development" || !valid_foundry_id(id) {
            return Err("scope or project id".into());
        }
        let text = project.to_string();
        if text.len() > 16384 {
            return Err("project size".into());
        }
        let payload = self.seal(g, id, "foundry-project", &text)?;
        let mut tx = self.scoped(g).await?;
        sqlx::query("INSERT INTO foundry_projects(owner,galaxy,id,payload) VALUES($1,$2,$3,$4)")
            .bind(&self.owner)
            .bind(g)
            .bind(id)
            .bind(payload)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn update_project(&self, g: &str, id: &str, project: &Value) -> Result<()> {
        if g != "development" || !valid_foundry_id(id) {
            return Err("scope or project id".into());
        }
        let text = project.to_string();
        if text.len() > 16384 {
            return Err("project size".into());
        }
        let payload = self.seal(g, id, "foundry-project", &text)?;
        let mut tx = self.scoped(g).await?;
        let result = sqlx::query(
            "UPDATE foundry_projects SET payload=$4 WHERE owner=$1 AND galaxy=$2 AND id=$3",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(id)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err("project not found".into());
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn create_foundry_task(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
        task: &Value,
        event_id: &str,
        event: &Value,
    ) -> Result<()> {
        if g != "development"
            || !valid_foundry_id(project_id)
            || !valid_foundry_id(id)
            || !valid_foundry_id(event_id)
        {
            return Err("task scope or id".into());
        }
        let task_text = task.to_string();
        let event_text = event.to_string();
        if task_text.len() > 24000 || event_text.len() > 16384 {
            return Err("task size".into());
        }
        let task_payload = self.seal(
            g,
            id,
            &task_role(project_id, id, "foundry-task"),
            &task_text,
        )?;
        let event_payload = self.seal(
            g,
            event_id,
            &task_role(project_id, id, "foundry-task-event"),
            &event_text,
        )?;
        let mut tx = self.scoped(g).await?;
        sqlx::query(
            "INSERT INTO foundry_tasks(owner,galaxy,id,project_id,payload) VALUES($1,$2,$3,$4,$5)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(id)
        .bind(project_id)
        .bind(task_payload)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO foundry_task_events(owner,galaxy,project_id,task_id,id,payload) \
             VALUES($1,$2,$3,$4,$5,$6)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .bind(event_id)
        .bind(event_payload)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn foundry_task(&self, g: &str, project_id: &str, id: &str) -> Result<Option<Value>> {
        if g != "development" || !valid_foundry_id(project_id) || !valid_foundry_id(id) {
            return Err("task scope or id".into());
        }
        let mut tx = self.scoped(g).await?;
        let row = sqlx::query_as::<_, (Vec<u8>, String, String)>(
            "SELECT payload,created_at::text,updated_at::text FROM foundry_tasks \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        row.map(|(payload, created, updated)| {
            let mut task: Value = serde_json::from_str(&self.open(
                g,
                id,
                &task_role(project_id, id, "foundry-task"),
                &payload,
            )?)?;
            task["id"] = json!(id);
            task["projectId"] = json!(project_id);
            task["createdAt"] = json!(created);
            task["updatedAt"] = json!(updated);
            Ok(task)
        })
        .transpose()
    }

    pub async fn foundry_tasks(
        &self,
        g: &str,
        project_id: &str,
        before: Option<i64>,
    ) -> Result<Value> {
        if g != "development" || !valid_foundry_id(project_id) || before.is_some_and(|n| n <= 0) {
            return Err("task scope or cursor".into());
        }
        type Row = (i64, String, Vec<u8>, String, String);
        let mut tx = self.scoped(g).await?;
        let mut rows: Vec<Row> = sqlx::query_as(
            "SELECT seq,id,payload,created_at::text,updated_at::text FROM foundry_tasks \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 \
               AND ($4::bigint IS NULL OR seq<$4) \
             ORDER BY seq DESC LIMIT $5",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(before)
        .bind(TASK_PAGE_SIZE + 1)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let has_more = rows.len() as i64 > TASK_PAGE_SIZE;
        rows.truncate(TASK_PAGE_SIZE as usize);
        let next_before = has_more.then(|| rows.last().map(|row| row.0)).flatten();
        let tasks = rows
            .into_iter()
            .map(|(_, id, payload, created, updated)| {
                let mut task: Value = serde_json::from_str(&self.open(
                    g,
                    &id,
                    &task_role(project_id, &id, "foundry-task"),
                    &payload,
                )?)?;
                task["id"] = json!(id);
                task["projectId"] = json!(project_id);
                task["createdAt"] = json!(created);
                task["updatedAt"] = json!(updated);
                Ok(task)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(json!({"tasks":tasks,"nextBefore":next_before}))
    }

    pub async fn update_foundry_task_with_event(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
        task: &Value,
        event_id: &str,
        event: &Value,
    ) -> Result<()> {
        if g != "development"
            || !valid_foundry_id(project_id)
            || !valid_foundry_id(id)
            || !valid_foundry_id(event_id)
        {
            return Err("task scope or id".into());
        }
        let task_text = task.to_string();
        let event_text = event.to_string();
        if task_text.len() > 24000 || event_text.len() > 16384 {
            return Err("task size".into());
        }
        let task_payload = self.seal(
            g,
            id,
            &task_role(project_id, id, "foundry-task"),
            &task_text,
        )?;
        let event_payload = self.seal(
            g,
            event_id,
            &task_role(project_id, id, "foundry-task-event"),
            &event_text,
        )?;
        let mut tx = self.scoped(g).await?;
        let result = sqlx::query(
            "UPDATE foundry_tasks SET payload=$5,updated_at=now() \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .bind(task_payload)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err("task not found".into());
        }
        sqlx::query(
            "INSERT INTO foundry_task_events(owner,galaxy,project_id,task_id,id,payload) \
             VALUES($1,$2,$3,$4,$5,$6)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .bind(event_id)
        .bind(event_payload)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn append_foundry_task_event(
        &self,
        g: &str,
        project_id: &str,
        task_id: &str,
        event_id: &str,
        event: &Value,
    ) -> Result<()> {
        if g != "development"
            || !valid_foundry_id(project_id)
            || !valid_foundry_id(task_id)
            || !valid_foundry_id(event_id)
        {
            return Err("task scope or id".into());
        }
        let text = event.to_string();
        if text.len() > 16384 {
            return Err("task event size".into());
        }
        let payload = self.seal(
            g,
            event_id,
            &task_role(project_id, task_id, "foundry-task-event"),
            &text,
        )?;
        let mut tx = self.scoped(g).await?;
        sqlx::query(
            "INSERT INTO foundry_task_events(owner,galaxy,project_id,task_id,id,payload) \
             VALUES($1,$2,$3,$4,$5,$6)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .bind(event_id)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn foundry_task_events(
        &self,
        g: &str,
        project_id: &str,
        task_id: &str,
        before: Option<i64>,
    ) -> Result<Value> {
        if g != "development"
            || !valid_foundry_id(project_id)
            || !valid_foundry_id(task_id)
            || before.is_some_and(|n| n <= 0)
        {
            return Err("task scope or cursor".into());
        }
        type Row = (i64, String, Vec<u8>, String);
        let mut tx = self.scoped(g).await?;
        let mut rows: Vec<Row> = sqlx::query_as(
            "SELECT seq,id,payload,created_at::text FROM foundry_task_events \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND task_id=$4 \
               AND ($5::bigint IS NULL OR seq<$5) \
             ORDER BY seq DESC LIMIT $6",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .bind(before)
        .bind(TASK_PAGE_SIZE + 1)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let has_more = rows.len() as i64 > TASK_PAGE_SIZE;
        rows.truncate(TASK_PAGE_SIZE as usize);
        let next_before = has_more.then(|| rows.last().map(|row| row.0)).flatten();
        let events = rows
            .into_iter()
            .map(|(_, id, payload, created)| {
                let mut event: Value = serde_json::from_str(&self.open(
                    g,
                    &id,
                    &task_role(project_id, task_id, "foundry-task-event"),
                    &payload,
                )?)?;
                event["id"] = json!(id);
                event["createdAt"] = json!(created);
                Ok(event)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(json!({"events":events,"nextBefore":next_before}))
    }

    pub async fn foundry_task_run(
        &self,
        g: &str,
        project_id: &str,
        task_id: &str,
    ) -> Result<Option<Value>> {
        if g != "development" || !valid_foundry_id(project_id) || !valid_foundry_id(task_id) {
            return Err("task run scope or id".into());
        }
        let mut tx = self.scoped(g).await?;
        let payload = sqlx::query_scalar::<_, Vec<u8>>(
            "SELECT payload FROM foundry_task_runs \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND task_id=$4",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        payload
            .map(|payload| {
                let run = serde_json::from_str(&self.open(
                    g,
                    task_id,
                    &task_role(project_id, task_id, "foundry-task-run"),
                    &payload,
                )?)?;
                Ok(run)
            })
            .transpose()
    }

    pub async fn record_foundry_task_run(
        &self,
        g: &str,
        project_id: &str,
        task_id: &str,
        run: &Value,
        event_id: &str,
        event: &Value,
    ) -> Result<()> {
        if g != "development"
            || !valid_foundry_id(project_id)
            || !valid_foundry_id(task_id)
            || !valid_foundry_id(event_id)
            || run["projectId"] != project_id
            || run["taskId"] != task_id
        {
            return Err("task run scope or id".into());
        }
        let run_text = run.to_string();
        let event_text = event.to_string();
        if run_text.len() > 100000 || event_text.len() > 16384 {
            return Err("task run size".into());
        }
        let run_payload = self.seal(
            g,
            task_id,
            &task_role(project_id, task_id, "foundry-task-run"),
            &run_text,
        )?;
        let event_payload = self.seal(
            g,
            event_id,
            &task_role(project_id, task_id, "foundry-task-event"),
            &event_text,
        )?;
        let mut tx = self.scoped(g).await?;
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM foundry_tasks \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .fetch_one(&mut *tx)
        .await?;
        if !exists {
            return Err("task not found".into());
        }
        sqlx::query(
            "INSERT INTO foundry_task_runs(owner,galaxy,project_id,task_id,payload) \
             VALUES($1,$2,$3,$4,$5) \
             ON CONFLICT(owner,galaxy,project_id,task_id) \
             DO UPDATE SET payload=excluded.payload,updated_at=now()",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .bind(run_payload)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO foundry_task_events(owner,galaxy,project_id,task_id,id,payload) \
             VALUES($1,$2,$3,$4,$5,$6)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .bind(event_id)
        .bind(event_payload)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn record_foundry_task_checkpoint(
        &self,
        g: &str,
        project_id: &str,
        task_id: &str,
        id: &str,
        checkpoint: &Value,
    ) -> Result<()> {
        if g != "development"
            || !valid_foundry_id(project_id)
            || !valid_foundry_id(task_id)
            || !valid_foundry_id(id)
        {
            return Err("task scope or id".into());
        }
        let text = checkpoint.to_string();
        if text.len() > 32000 {
            return Err("task checkpoint size".into());
        }
        let payload = self.seal(
            g,
            id,
            &task_role(project_id, task_id, "foundry-task-checkpoint"),
            &text,
        )?;
        let mut tx = self.scoped(g).await?;
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM foundry_tasks \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .fetch_one(&mut *tx)
        .await?;
        if !exists {
            return Err("task not found".into());
        }
        sqlx::query(
            "INSERT INTO foundry_task_checkpoints(owner,galaxy,project_id,task_id,id,payload) \
             VALUES($1,$2,$3,$4,$5,$6)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .bind(id)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn foundry_task_checkpoints(
        &self,
        g: &str,
        project_id: &str,
        task_id: Option<&str>,
        before: Option<i64>,
    ) -> Result<Value> {
        if g != "development"
            || !valid_foundry_id(project_id)
            || task_id.is_some_and(|id| !valid_foundry_id(id))
            || before.is_some_and(|n| n <= 0)
        {
            return Err("task scope or cursor".into());
        }
        type Row = (i64, String, String, Vec<u8>, String, bool);
        let mut tx = self.scoped(g).await?;
        let mut rows: Vec<Row> = sqlx::query_as(
            "SELECT c.seq,c.id,c.task_id,c.payload,c.created_at::text, \
             EXISTS(SELECT 1 FROM foundry_tasks t WHERE t.owner=c.owner AND t.galaxy=c.galaxy \
               AND t.project_id=c.project_id AND t.id=c.task_id) \
             FROM foundry_task_checkpoints c \
             WHERE c.owner=$1 AND c.galaxy=$2 AND c.project_id=$3 \
               AND ($4::text IS NULL OR c.task_id=$4) AND ($5::bigint IS NULL OR c.seq<$5) \
             ORDER BY c.seq DESC LIMIT $6",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(task_id)
        .bind(before)
        .bind(TASK_PAGE_SIZE + 1)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let has_more = rows.len() as i64 > TASK_PAGE_SIZE;
        rows.truncate(TASK_PAGE_SIZE as usize);
        let next_before = has_more.then(|| rows.last().map(|row| row.0)).flatten();
        let checkpoints = rows
            .into_iter()
            .map(|(_, id, task_id, payload, created, task_present)| {
                let mut checkpoint: Value = serde_json::from_str(&self.open(
                    g,
                    &id,
                    &task_role(project_id, &task_id, "foundry-task-checkpoint"),
                    &payload,
                )?)?;
                checkpoint["id"] = json!(id);
                checkpoint["taskId"] = json!(task_id);
                checkpoint["taskPresent"] = json!(task_present);
                checkpoint["createdAt"] = json!(created);
                Ok(checkpoint)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(json!({"checkpoints":checkpoints,"nextBefore":next_before}))
    }

    pub async fn remove_foundry_task(&self, g: &str, project_id: &str, id: &str) -> Result<()> {
        if g != "development" || !valid_foundry_id(project_id) || !valid_foundry_id(id) {
            return Err("task scope or id".into());
        }
        let mut tx = self.scoped(g).await?;
        sqlx::query(
            "DELETE FROM foundry_task_events WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND task_id=$4",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
        let result = sqlx::query(
            "DELETE FROM foundry_tasks WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err("task not found".into());
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn history(&self, g: &str, before: i64) -> Result<Vec<Value>> {
        let mut tx = self.scoped(g).await?;
        type Row = (i64, String, Vec<u8>, Option<Vec<u8>>, String, String);
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT seq,id,prompt,answer,state,model FROM turns
            WHERE owner=$1 AND galaxy=$2 AND seq<$3 ORDER BY seq DESC LIMIT 24",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(before)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let mut turns = Vec::new();
        for (seq, id, prompt, answer, state, model) in rows.into_iter().rev() {
            let text = self.open(g, &id, "user", &prompt)?;
            let reply = answer
                .map(|a| self.open(g, &id, "assistant", &a))
                .transpose()?;
            turns.push(
                json!({"seq":seq,"id":id,"text":text,"reply":reply,"state":state,"model":model}),
            );
        }
        Ok(turns)
    }
    pub async fn begin(&self, g: &str, id: &str, text: &str, model: &str) -> Result<bool> {
        let mut tx = self.scoped(g).await?;
        let sealed = self.seal(g, id, "user", text)?;
        let row = sqlx::query(
            "INSERT INTO turns(owner,galaxy,id,prompt,model,state)
            VALUES($1,$2,$3,$4,$5,'pending') ON CONFLICT(owner,galaxy,id) DO NOTHING",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(id)
        .bind(sealed)
        .bind(model)
        .execute(&mut *tx)
        .await?;
        if row.rows_affected() == 0 {
            let (existing, prior): (Vec<u8>, String) = sqlx::query_as(
                "SELECT prompt,model FROM turns WHERE owner=$1 AND galaxy=$2 AND id=$3",
            )
            .bind(&self.owner)
            .bind(g)
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
            if prior != model || self.open(g, id, "user", &existing)? != text {
                return Err("conflict".into());
            }
            tx.commit().await?;
            return Ok(false);
        }
        tx.commit().await?;
        Ok(true)
    }
    pub async fn finish(&self, g: &str, id: &str, state: &str, reply: Option<&str>) -> Result<()> {
        let mut tx = self.scoped(g).await?;
        let sealed = reply
            .map(|s| self.seal(g, id, "assistant", s))
            .transpose()?;
        let count = sqlx::query(
            "UPDATE turns SET answer=$4,state=$5
          WHERE owner=$1 AND galaxy=$2 AND id=$3 AND state='pending'",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(id)
        .bind(sealed)
        .bind(state)
        .execute(&mut *tx)
        .await?;
        if count.rows_affected() != 1 {
            return Err("turn".into());
        }
        tx.commit().await?;
        Ok(())
    }
}

impl Database {
    #[cfg(test)]
    pub async fn record_development_with_attempt(
        &self,
        g: &str,
        id: &str,
        note: &Value,
        attempt: Option<(&str, &Value)>,
    ) -> Result<()> {
        self.record_development_with_attempt_in_project(g, DEFAULT_PROJECT_ID, id, note, attempt)
            .await
    }
    pub async fn record_development_in_project(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
        note: &Value,
    ) -> Result<()> {
        self.record_development_with_attempt_in_project(g, project_id, id, note, None)
            .await
    }
    pub async fn record_development_with_attempt_in_project(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
        note: &Value,
        attempt: Option<(&str, &Value)>,
    ) -> Result<()> {
        if g != "development" || !valid_foundry_id(project_id) || !valid_foundry_id(id) {
            return Err("scope".into());
        }
        let text = note.to_string();
        if text.len() > 120000 {
            return Err("record size".into());
        }
        let payload = self.seal(g, id, &project_role(project_id, "foundry"), &text)?;
        let attempt_payload = if let Some((attempt_id, value)) = attempt {
            if !valid_foundry_id(attempt_id) {
                return Err("attempt id".into());
            }
            let text = value.to_string();
            if text.len() > 120000 {
                return Err("attempt size".into());
            }
            Some((
                attempt_id,
                self.seal(
                    g,
                    attempt_id,
                    &project_role(project_id, "foundry-repair"),
                    &text,
                )?,
            ))
        } else {
            None
        };
        let mut tx = self.scoped(g).await?;
        sqlx::query(
            "INSERT INTO foundry_notes(owner,galaxy,id,project_id,payload) VALUES($1,$2,$3,$4,$5)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(id)
        .bind(project_id)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
        if let Some((attempt_id, payload)) = attempt_payload {
            let result = sqlx::query(
                "UPDATE foundry_repair_attempts SET payload=$5,updated_at=now() \
                 WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4",
            )
            .bind(&self.owner)
            .bind(g)
            .bind(project_id)
            .bind(attempt_id)
            .bind(payload)
            .execute(&mut *tx)
            .await?;
            if result.rows_affected() != 1 {
                return Err("repair attempt expired".into());
            }
        }
        tx.commit().await?;
        Ok(())
    }
    #[cfg(test)]
    pub async fn development_notes(&self, g: &str, id: Option<&str>) -> Result<Vec<Value>> {
        self.development_notes_in_project(g, DEFAULT_PROJECT_ID, id)
            .await
    }
    pub async fn development_notes_in_project(
        &self,
        g: &str,
        project_id: &str,
        id: Option<&str>,
    ) -> Result<Vec<Value>> {
        if g != "development" || !valid_foundry_id(project_id) {
            return Err("scope".into());
        }
        let mut tx = self.scoped(g).await?;
        let records=sqlx::query_as::<_,(String,Vec<u8>)>("SELECT id,payload FROM foundry_notes WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND ($4::text IS NULL OR id=$4) ORDER BY seq DESC LIMIT 24")
            .bind(&self.owner).bind(g).bind(project_id).bind(id).fetch_all(&mut *tx).await?;
        tx.commit().await?;
        records
            .into_iter()
            .map(|(key, payload)| {
                let mut row: Value = serde_json::from_str(&self.open(
                    g,
                    &key,
                    &project_role(project_id, "foundry"),
                    &payload,
                )?)?;
                row["id"] = json!(key);
                row["projectId"] = json!(project_id);
                Ok(row)
            })
            .collect()
    }
    #[cfg(test)]
    pub async fn record_repair_attempt(&self, g: &str, id: &str, attempt: &Value) -> Result<()> {
        self.record_repair_attempt_in_project(g, DEFAULT_PROJECT_ID, id, attempt)
            .await
    }
    pub async fn record_repair_attempt_in_project(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
        attempt: &Value,
    ) -> Result<()> {
        if g != "development" || !valid_foundry_id(project_id) || !valid_foundry_id(id) {
            return Err("scope or attempt id".into());
        }
        let text = attempt.to_string();
        if text.len() > 120000 {
            return Err("attempt size".into());
        }
        let payload = self.seal(g, id, &project_role(project_id, "foundry-repair"), &text)?;
        let mut tx = self.scoped(g).await?;
        sqlx::query(
            "INSERT INTO foundry_repair_attempts(owner,galaxy,id,project_id,payload) \
             VALUES($1,$2,$3,$4,$5)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(id)
        .bind(project_id)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "DELETE FROM foundry_repair_attempts WHERE owner=$1 AND galaxy=$2 AND id IN \
             (SELECT id FROM foundry_repair_attempts WHERE owner=$1 AND galaxy=$2 AND project_id=$3 \
              ORDER BY seq DESC OFFSET 24)",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }
    #[cfg(test)]
    pub async fn update_repair_attempt(&self, g: &str, id: &str, attempt: &Value) -> Result<()> {
        self.update_repair_attempt_in_project(g, DEFAULT_PROJECT_ID, id, attempt)
            .await
    }
    pub async fn update_repair_attempt_in_project(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
        attempt: &Value,
    ) -> Result<()> {
        if g != "development" || !valid_foundry_id(project_id) || !valid_foundry_id(id) {
            return Err("scope or attempt id".into());
        }
        let text = attempt.to_string();
        if text.len() > 120000 {
            return Err("attempt size".into());
        }
        let payload = self.seal(g, id, &project_role(project_id, "foundry-repair"), &text)?;
        let mut tx = self.scoped(g).await?;
        let result = sqlx::query(
            "UPDATE foundry_repair_attempts SET payload=$5,updated_at=now() \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() != 1 {
            return Err("repair attempt expired".into());
        }
        tx.commit().await?;
        Ok(())
    }
    #[cfg(test)]
    pub async fn repair_attempt(&self, g: &str, id: &str) -> Result<Option<Value>> {
        self.repair_attempt_in_project(g, DEFAULT_PROJECT_ID, id)
            .await
    }
    pub async fn repair_attempt_in_project(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
    ) -> Result<Option<Value>> {
        if g != "development" || !valid_foundry_id(project_id) || !valid_foundry_id(id) {
            return Err("scope or attempt id".into());
        }
        let mut tx = self.scoped(g).await?;
        let row = sqlx::query_as::<_, (String, Vec<u8>, String)>(
            "SELECT id,payload,created_at::text FROM foundry_repair_attempts \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 AND id=$4",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        row.map(|(key, payload, created)| {
            self.open_repair_attempt(g, project_id, &key, &payload, created)
        })
        .transpose()
    }
    #[cfg(test)]
    pub async fn repair_attempts(&self, g: &str) -> Result<Vec<Value>> {
        self.repair_attempts_in_project(g, DEFAULT_PROJECT_ID).await
    }
    pub async fn repair_attempts_in_project(
        &self,
        g: &str,
        project_id: &str,
    ) -> Result<Vec<Value>> {
        if g != "development" || !valid_foundry_id(project_id) {
            return Err("scope".into());
        }
        let mut tx = self.scoped(g).await?;
        let rows = sqlx::query_as::<_, (String, Vec<u8>, String)>(
            "SELECT id,payload,created_at::text FROM foundry_repair_attempts \
             WHERE owner=$1 AND galaxy=$2 AND project_id=$3 ORDER BY seq DESC LIMIT 24",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(project_id)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        rows.into_iter()
            .map(|(key, payload, created)| {
                self.open_repair_attempt(g, project_id, &key, &payload, created)
            })
            .collect()
    }
    fn open_repair_attempt(
        &self,
        g: &str,
        project_id: &str,
        id: &str,
        payload: &[u8],
        created: String,
    ) -> Result<Value> {
        let mut attempt: Value = serde_json::from_str(&self.open(
            g,
            id,
            &project_role(project_id, "foundry-repair"),
            payload,
        )?)?;
        attempt["id"] = json!(id);
        attempt["projectId"] = json!(project_id);
        attempt["createdAt"] = json!(created);
        Ok(attempt)
    }
}

fn valid_foundry_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}
