"""Run isolated P0-03 fixtures using the existing P0-02 Pi lockfile."""
from pathlib import Path
from queue import Queue
from threading import Thread
import hashlib
import json
import os
import shutil
import subprocess as sp
import tempfile
import time

HERE = Path(__file__).resolve().parent
PI = HERE.parent / "p0-02" / "pi"
GRANT = b"v1 shop pi stock.read demo-1"
READ = b"v1 shop stock.read demo-1\n"
CASES = [
    (READ, "stock.read allowed"),
    (b"v1 personal stock.read demo-1\n", "redacted denied-scope"),
    (READ, "stock.read denied-grant"),
    (b"v1 shop stock.delete demo-1\n", "unregistered denied-tool"),
    (b"v1 shop worker.write ERR_ACCESS_DENIED\n", "worker.write denied-runtime"),
]


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


def start(cmd, work):
    env = {"SystemRoot": os.environ["SystemRoot"]} if os.name == "nt" else {}
    proc = sp.Popen(cmd, cwd=work, env=env, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.DEVNULL)
    output = Queue(maxsize=6)

    def collect():
        while True:
            line = proc.stdout.readline(129)
            output.put(line)
            if not line or len(line) > 128:
                return

    Thread(target=collect, daemon=True).start()
    return proc, output


def stop(proc):
    if proc.poll() is None:
        proc.kill()
    proc.wait(timeout=5)
    proc.stdin.close()
    proc.stdout.close()


def dispatch(exe, work, task, request):
    gate, output = start([exe, task], work)
    try:
        gate.stdin.write(request)
        gate.stdin.flush()
        require(output.get(timeout=5) == b"planned\n", "missing plan")
        if task == "t3":
            (work / "shop/grant").write_bytes(b"v2 revoked")
        gate.stdin.write(b"dispatch\n")
        gate.stdin.close()
        result = output.get(timeout=5)
        require(gate.wait(timeout=5) == 0 and output.get(timeout=5) == b"", "gate failure")
        return result
    finally:
        stop(gate)


def probe(work, exe):
    records = work / "shop/receipts"
    records.parent.mkdir()
    (work / "personal").mkdir()
    stock = {work / "shop/demo-1": b"7", work / "personal/demo-1": b"91"}
    for path, content in stock.items():
        path.write_bytes(content)
    grant = work / "shop/grant"
    grant.write_bytes(GRANT)

    def no_result(signal, reason):
        attempt = sp.run([exe, "t1"], input=READ + signal, cwd=work,
                         capture_output=True, timeout=5)
        require(attempt.returncode == 1 and attempt.stdout == b"planned\n", reason)

    no_result(b"dispatch\n", "result without receipt storage")
    records.mkdir()
    no_result(b"cancel\n", "result after cancellation")
    require(not any(records.iterdir()), "cancelled request was dispatched")
    args = [shutil.which("node"), "--permission", "--max-old-space-size=128",
            f"--allow-fs-read={PI / 'node_modules'}", f"--allow-fs-read={PI / 'package.json'}",
            work / "worker.js"]
    started = time.monotonic()
    worker, output = start(args, work)
    expected = {}
    try:
        for i, (proposal, outcome) in enumerate(CASES, 1):
            task = f"t{i}"
            request = output.get(timeout=10)
            require(request == proposal, f"unexpected proposal {task}")
            result = dispatch(exe, work, task, request)
            require(result == (b"units 7\n" if i == 1 else b"denied\n"), "unexpected result")
            if task == "t3":
                require(grant.read_bytes() == b"v2 revoked", "revocation missing")
                grant.write_bytes(GRANT)  # reset only this synthetic fixture for the tool test
            expected[task + ".txt"] = f"v1 shop {task} pi {outcome}\n".encode()
            require((records / (task + ".txt")).read_bytes() == expected[task + ".txt"],
                    "receipt missing after gate exit")
            print(f"{round((time.monotonic()-started)*1000)}ms shop {task} {outcome}")
            worker.stdin.write(result)
            worker.stdin.flush()
        worker.stdin.close()
        require(output.get(timeout=5) == b"" and worker.wait(timeout=5) == 0, "worker failed")
    finally:
        stop(worker)

    # A fresh process must not issue a second result for a consumed task ID.
    no_result(b"dispatch\n", "duplicate was served after restart")
    require({p.name: p.read_bytes() for p in records.iterdir()} == expected, "receipts changed")
    for path, before in stock.items():
        after = path.read_bytes()
        require(before == after, "stock bytes changed")
        print(path.parent.name, "demo-1 unchanged SHA256", hashlib.sha256(after).hexdigest())
    print("PASS: worker exit 0, 5 persisted receipts, duplicate, cancel and missing storage blocked")


def main():
    for name in ("pi-agent-core", "pi-ai"):
        manifest = PI / "node_modules/@earendil-works" / name / "package.json"
        require(json.loads(manifest.read_text(encoding="utf-8"))["version"] == "1.10.0",
                "expected Pi 1.10.0")
    with tempfile.TemporaryDirectory(dir=PI, prefix="build-") as folder:
        work = Path(folder)
        exe = work / ("gate.exe" if os.name == "nt" else "gate")
        sp.run(["rustc", "--edition=2024", "-Dwarnings", "gate.rs", "-o", exe],
               cwd=HERE, check=True, timeout=60)
        shutil.copyfile(HERE / "worker.ts", work / "worker.ts")
        sp.run([shutil.which("tsc.cmd" if os.name == "nt" else "tsc"), "worker.ts",
                "--strict", "--target", "es2022", "--module", "nodenext",
                "--types", "node", "--skipLibCheck"], cwd=work, check=True, timeout=60)
        probe(work, exe)


if __name__ == "__main__":
    main()
