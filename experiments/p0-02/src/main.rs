use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

const LIMIT: u64 = 512;
const DEADLINE: Duration = Duration::from_secs(5);

// This probe deliberately accepts only the exact synthetic wire frames below.
// Never echo arbitrary worker output or use this as a general JSON decoder.
struct Turn {
    task: &'static str,
    start: Instant,
    frames: Receiver<Vec<u8>>,
    seq: u8,
}

impl Turn {
    fn remaining(&self) -> io::Result<Duration> {
        DEADLINE.checked_sub(self.start.elapsed())
            .ok_or_else(|| io::Error::other("worker deadline"))
    }

    fn send(&self, child: &mut Child, kind: &str, fields: &str) -> io::Result<()> {
        let input = child.stdin.as_mut().ok_or_else(|| io::Error::other("closed input"))?;
        writeln!(input, r#"{{"v":1,"task_id":"{}","scope":"shop","type":"{kind}"{fields}}}"#, self.task)?;
        input.flush()?;
        self.log(kind);
        Ok(())
    }

    fn expect(&mut self, kind: &str, fields: &str) -> io::Result<()> {
        let seq = self.seq + 1;
        let expected = format!(
            r#"{{"v":1,"task_id":"{}","seq":{},"type":"{kind}","data":{{"scope":"shop",{fields}}}}}"#,
            self.task, seq
        );
        let frame = self.frames.recv_timeout(self.remaining()?)
            .map_err(|_| io::Error::other("missing event or timeout"))?;
        if frame.len() as u64 > LIMIT {
            return Err(io::Error::other("oversized event"));
        }
        if frame.strip_suffix(b"\n") != Some(expected.as_bytes()) {
            return Err(io::Error::other("unexpected event"));
        }
        self.seq = seq;
        self.log(kind);
        Ok(())
    }

    fn log(&self, kind: &str) {
        println!("shop {} {}ms last_seq={} {kind}", self.task, self.start.elapsed().as_millis(), self.seq);
    }

    fn exchange(&mut self, child: &mut Child) -> io::Result<()> {
        self.send(child, "run", "")?;
        self.expect("text_delta", r#""text":"Checking""#)?;
        if self.task == "t1" {
            self.expect("tool_proposal", r#""action":"stock.read","args":{"sku":"demo-1"}"#)?;
            // One scoped synthetic answer. No connector, secrets or real stock.
            self.send(child, "tool_result", r#","sku":"demo-1","units":7"#)?;
            self.expect("text_delta", r#""text":"7""#)?;
            self.expect("complete", r#""status":"succeeded""#)?;
        } else {
            self.send(child, "cancel", "")?;
            self.expect("complete", r#""status":"cancelled""#)?;
        }
        drop(child.stdin.take());
        // An acknowledgement alone cannot establish that the worker stopped.
        match self.frames.recv_timeout(self.remaining()?) {
            Err(mpsc::RecvTimeoutError::Disconnected) => (),
            Err(_) => return Err(io::Error::other("worker deadline")),
            Ok(_) => return Err(io::Error::other("event after completion")),
        }
        while child.try_wait()?.is_none() {
            self.remaining()?;
            thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }
}

fn run(node: &Path, task: &'static str) -> io::Result<()> {
    let start = Instant::now();
    let worker = std::env::current_exe()?.with_file_name("worker.cjs");
    let mut command = Command::new(node);
    command.env_clear();
    // Node's crypto initialization requires SystemRoot on Windows.
    #[cfg(windows)]
    command.env("SystemRoot", std::env::var_os("SystemRoot").ok_or_else(|| {
        io::Error::other("missing Windows system root")
    })?);
    let mut child = command
        .args(["--permission", "--max-old-space-size=64"])
        .arg(worker)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let (tx, frames) = mpsc::sync_channel(1);
    let reader = thread::Builder::new().spawn(move || -> io::Result<()> {
        loop {
            let mut frame = Vec::new();
            let n = out.by_ref().take(LIMIT + 1).read_until(b'\n', &mut frame)?;
            if n == 0 || tx.send(frame).is_err() || n as u64 > LIMIT {
                return Ok(());
            }
        }
    });
    let mut turn = Turn { task, start, frames, seq: 0 };
    let result = if reader.is_ok() {
        turn.exchange(&mut child)
    } else {
        Err(io::Error::other("reader startup failed"))
    };
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    turn.log(&format!("reaped {status}"));
    drop(turn);
    reader?.join().map_err(|_| io::Error::other("reader failed"))??;
    result?;
    if !status.success() {
        return Err(io::Error::other("worker failed"));
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let node = PathBuf::from(std::env::var_os("P0_NODE").expect("use run.py"));
    if !node.is_absolute() || !node.is_file() {
        return Err(io::Error::other("expected absolute Node executable"));
    }
    run(&node, "t1")?;
    run(&node, "t2")
}
