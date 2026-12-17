//! P0-03 only. The supervisor owns the task IDs, fixture paths and dispatch signal.
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Read, Write};

fn frame(input: &mut impl BufRead) -> io::Result<String> {
    let mut line = String::new();
    input.take(128).read_line(&mut line)?;
    if !line.ends_with('\n') || !line.is_ascii() {
        return Err(io::Error::other("bad fixture frame"));
    }
    line.pop();
    Ok(line)
}

fn grant() -> io::Result<bool> {
    Ok(fs::read("shop/grant")? == b"v1 shop pi stock.read demo-1")
}

fn main() -> io::Result<()> {
    let task = std::env::args().nth(1).unwrap_or_default();
    if !matches!(task.as_str(), "t1" | "t2" | "t3" | "t4" | "t5") {
        return Err(io::Error::other("unknown task"));
    }
    let mut input = io::stdin().lock();
    let request = frame(&mut input)?;
    let at_plan = grant()?;
    println!("{}", if at_plan { "planned" } else { "no-grant" });
    io::stdout().flush()?;
    if frame(&mut input)? != "dispatch" {
        return Err(io::Error::other("not dispatched"));
    }

    // Paths are constants. No worker-controlled value becomes a file reference.
    let fields: Vec<_> = request.split(' ').collect();
    let (action, outcome) = match fields.as_slice() {
        ["v1", "shop", "worker.write", "ERR_ACCESS_DENIED"] => ("worker.write", "denied-runtime"),
        ["v1", scope, _, _] if *scope != "shop" => ("redacted", "denied-scope"),
        ["v1", "shop", "stock.read", "demo-1"] => {
            let current = grant()?;
            if !at_plan || !current {
                ("stock.read", "denied-grant")
            } else {
                ("stock.read", "allowed")
            }
        }
        ["v1", "shop", "stock.read", _] => ("stock.read", "denied-argument"),
        _ => ("unregistered", "denied-tool"),
    };
    // One exclusive receipt per scoped operation, including across process restarts.
    // An existing or interrupted receipt blocks re-execution.
    let mut receipt = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(format!("shop/receipts/{task}.txt"))?;
    let answer = if outcome == "allowed" {
        let stock = fs::read_to_string("shop/demo-1")?;
        let units: u32 = stock.parse().map_err(|_| io::Error::other("invalid stock"))?;
        format!("units {units}")
    } else {
        "denied".to_owned()
    };
    writeln!(receipt, "v1 shop {task} pi {action} {outcome}")?;
    receipt.sync_all()?;
    println!("{answer}");
    Ok(())
}
