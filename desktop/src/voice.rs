use crate::Result;
use std::{net::TcpStream, path::PathBuf, process::Stdio, time::Duration};

const VOICE_PORT: u16 = 3900;

/// Start only the owner-installed VoiceStudio executable. This is opt-in until
/// the owner enables voice; no profile, microphone or audio data is touched.
pub async fn ensure_voice_studio() -> Result<()> {
    use std::os::windows::process::CommandExt;
    let root = PathBuf::from(r"C:\Program Files\VoiceStudio");
    let executable = root.join("VoiceStudio.exe");
    if !executable.is_file() {
        return Err("VoiceStudio installation not found".into());
    }
    let listening = || TcpStream::connect_timeout(
        &([127, 0, 0, 1], VOICE_PORT).into(),
        Duration::from_millis(150),
    )
    .is_ok();
    if listening() {
        return Ok(());
    }
    let mut child = std::process::Command::new(executable)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if listening() {
            return Ok(());
        }
        if child.try_wait()?.is_some() {
            break;
        }
    }
    Err("VoiceStudio startup".into())
}
