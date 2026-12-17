//! Closed fixture protocol. Only the exact shop/demo-1 proposal can obtain a result.
use std::io::{self, BufRead, Read, Write};

fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut step = |task: &str, seq: u8, command: &str, event: &str| -> io::Result<()> {
        if !command.is_empty() {
            writeln!(output, r#"{{"v":1,"task_id":"{task}","scope":"shop",{command}}}"#)?;
            output.flush()?;
        }
        let mut frame = Vec::new();
        input.by_ref().take(513).read_until(b'\n', &mut frame)?;
        let expected = format!(
            r#"{{"v":1,"task_id":"{task}","seq":{seq},"scope":"shop",{event}}}"#
        );
        if frame.strip_suffix(b"\n") != Some(expected.as_bytes()) {
            return Err(io::Error::other("unexpected Pi event"));
        }
        Ok(())
    };
    let run = r#""type":"run""#;
    step("t1", 1, run, r#""type":"tool_proposal","action":"stock.read","sku":"demo-1""#)?;
    step("t1", 2, r#""type":"tool_result","units":7"#, r#""type":"text_delta","text":"7""#)?;
    step("t1", 3, "", r#""type":"complete","status":"succeeded""#)?;
    step("t2", 1, run, r#""type":"text_delta","redacted":true"#)?;
    step("t2", 2, r#""type":"cancel""#, r#""type":"complete","status":"cancelled""#)?;
    if !input.fill_buf()?.is_empty() {
        return Err(io::Error::other("event after cancellation"));
    }
    Ok(())
}
