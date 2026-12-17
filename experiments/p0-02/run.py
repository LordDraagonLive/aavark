"""Build in a fresh directory, run the two-turn probe and test its failure paths."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def tool(name):
    found = shutil.which(name)
    if not found:
        raise SystemExit(f"Missing {name} on PATH")
    return str(Path(found).resolve())


def main():
    node = tool("node")
    cargo = tool("cargo")
    tsc = tool("tsc.cmd" if os.name == "nt" else "tsc")
    for program in (tool("rustc"), cargo, node, tsc):
        subprocess.run([program, "--version"], check=True, timeout=15)

    with tempfile.TemporaryDirectory(dir=HERE, prefix="build-") as tmp:
        out = Path(tmp) / "debug"
        subprocess.run([cargo, "build", "--offline", "--locked", "--target-dir", tmp],
                       cwd=HERE, timeout=90, check=True)
        shutil.copyfile(HERE / "worker.ts", Path(tmp) / "worker.ts")
        subprocess.run([tsc, "worker.ts", "--strict", "--target", "es2022",
                        "--module", "commonjs", "--outDir", "debug"],
                       cwd=tmp, timeout=30, check=True)
        exe = out / ("p0-mock.exe" if os.name == "nt" else "p0-mock")
        worker = out / "worker.cjs"
        compiled = (out / "worker.js").read_text(encoding="utf-8")

        def probe(name, injection="", error=None, workers=2):
            worker.write_text(injection + "\n" + compiled, encoding="utf-8")
            run = subprocess.run([exe], cwd=tmp, env={**os.environ, "P0_NODE": node},
                                 timeout=20, capture_output=True, text=True)
            print(f"{name} parent_exit={run.returncode}", flush=True)
            print(run.stdout, end="", flush=True)
            if run.stdout.count("reaped ") != workers:
                raise SystemExit(f"{name} missing worker exit evidence: {run.stderr[:160]}")
            if error is None:
                run.check_returncode()
            elif run.returncode != 1 or error not in run.stderr:
                raise SystemExit(f"{name} unexpected outcome: {run.stderr[:160]}")
            else:
                print(f"Expected rejection: {error}", flush=True)

        probe("baseline")

        # Mutate only disposable worker output. The Rust checker is unchanged.
        def fault(condition, effect):
            return f"""
const write = console.log;
console.log = line => {{
  const event = JSON.parse(line);
  if ({condition}) {{ {effect} }} else write(line);
}};
"""
        proposal = 'event.type === "tool_proposal"'
        cancelled = 'event.data.status === "cancelled"'
        probe("foreign", fault(proposal, 'event.data.scope = "personal"; write(JSON.stringify(event));'),
              "unexpected event", 1)
        probe("duplicate", fault(proposal, "write(line); write(line);"), "unexpected event", 1)
        probe("oversized", fault(proposal, 'write("x".repeat(513));'), "oversized event", 1)
        probe("late", fault(cancelled, """
            write(line);
            write(JSON.stringify({...event, seq: 3, type: "tool_proposal",
                data: {scope: "shop", action: "stock.read", args: {sku: "demo-1"}}}));
        """), "event after completion")
        probe("stuck", fault(cancelled, "write(line); setInterval(() => {}, 1000);"),
              "worker deadline")
    print("PASS: baseline and five expected rejections, all worker exits observed")


if __name__ == "__main__":
    main()
