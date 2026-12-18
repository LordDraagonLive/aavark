use crate::{MODEL, Result};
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
    pub async fn history(&self, g: &str, before: i64) -> Result<Vec<Value>> {
        let mut tx = self.scoped(g).await?;
        type Row = (i64, String, Vec<u8>, Option<Vec<u8>>, String);
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT seq,id,prompt,answer,state FROM turns
            WHERE owner=$1 AND galaxy=$2 AND seq<$3 ORDER BY seq DESC LIMIT 24",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(before)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let mut turns = Vec::new();
        for (seq, id, prompt, answer, state) in rows.into_iter().rev() {
            let text = self.open(g, &id, "user", &prompt)?;
            let reply = answer
                .map(|a| self.open(g, &id, "assistant", &a))
                .transpose()?;
            turns.push(json!({"seq":seq,"id":id,"text":text,"reply":reply,"state":state}));
        }
        Ok(turns)
    }
    pub async fn begin(&self, g: &str, id: &str, text: &str) -> Result<bool> {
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
        .bind(MODEL)
        .execute(&mut *tx)
        .await?;
        if row.rows_affected() == 0 {
            let existing: Vec<u8> = sqlx::query_scalar(
                "SELECT prompt FROM turns WHERE owner=$1 AND galaxy=$2 AND id=$3",
            )
            .bind(&self.owner)
            .bind(g)
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
            if self.open(g, id, "user", &existing)? != text {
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
