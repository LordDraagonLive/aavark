"""Opt-in local Pi probe. Arguments are the approved Ollama model digest only."""
from contextlib import closing
from http.client import HTTPConnection
from pathlib import Path
from queue import Queue, Empty
from threading import Thread
import json
import os
import re
import shutil
import subprocess as sp
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent


def local(path, data=None):
    with closing(HTTPConnection("127.0.0.1", 11434, timeout=10)) as conn:
        conn.request("POST" if data else "GET", "/api/" + path,
                     json.dumps(data) if data else None, {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError("Ollama metadata unavailable")
        return json.loads(response.read(2_000_000))


def approved(digest):
    matches = [m for m in local("tags")["models"] if m["digest"] == digest]
    if len(matches) != 1:
        raise RuntimeError("expected one matching local model")
    name = matches[0]["name"]
    if not re.fullmatch(r"[a-zA-Z0-9._/-]+:[a-zA-Z0-9._-]+", name) or "cloud" in name.lower() or matches[0].get("remote_host"):
        raise RuntimeError("remote model")
    info = local("show", {"model": name})
    if info.get("remote_host") or "tools" not in info["capabilities"]:
        raise RuntimeError("requires local tool support")
    return name


def send(proc, line):
    proc.stdin.write(line + b"\n")
    proc.stdin.flush()


def infer(worker, name, payload, cancel, deadline):
    if payload["model"] != "fixture-local" or payload["stream"] is not True:
        raise RuntimeError("unexpected model request")
    messages = payload["messages"]
    if not 1 <= len(messages) <= 6:
        raise RuntimeError("unexpected transcript length")
    for msg in messages:
        if msg.get("role") not in {"system", "user", "assistant", "tool"}:
            raise RuntimeError("unknown role")
        content = msg.get("content")
        if isinstance(content, list):
            if any(item.get("type") != "text" for item in content):
                raise RuntimeError("text-only probe")
        elif content is not None and not isinstance(content, str):
            raise RuntimeError("invalid message")
    request = dict(model=name, messages=messages, stream=True,
                   temperature=0, max_tokens=128, reasoning_effort="none")
    if payload.get("tools"):
        if cancel or [t["function"]["name"] for t in payload["tools"]] != ["stock_read"]:
            raise RuntimeError("unexpected tool")
        request["tools"] = payload["tools"]
    with closing(HTTPConnection("127.0.0.1", 11434, timeout=90)) as conn:
        conn.request("POST", "/v1/chat/completions", json.dumps(request),
                     {"Content-Type": "application/json"})
        with conn.getresponse() as response:
            if response.status != 200:
                raise RuntimeError(f"Ollama HTTP {response.status}")
            for _ in range(512):
                line = response.readline(8193)
                if len(line) > 8192 or time.monotonic() > deadline:
                    raise RuntimeError("stream bound exceeded")
                if not line:
                    break
                line = line.rstrip(b"\r\n")
                if not line:
                    continue
                if line == b"data: [DONE]":
                    send(worker, b"END")
                    return
                if not line.startswith(b"data: "):
                    raise RuntimeError("invalid SSE")
                choices = json.loads(line[6:])["choices"]
                send(worker, line)
                if cancel and choices and choices[0]["delta"].get("content"):
                    # Hold the stream open until Rust asks Pi to abort it.
                    send(worker, b"PAUSE")
                    yield True
                    return
    raise RuntimeError("incomplete stream")


def read_pipe(proc, queue):
    while True:
        line = proc.stdout.readline(32769)
        queue.put(line)
        if not line or len(line) > 32768:
            return


def exchange(gate, worker, digest):
    start = time.monotonic()
    deadline = start + 180
    streams = {p: Queue(maxsize=4) for p in (gate, worker)}
    for p, queue in streams.items():
        Thread(target=read_pipe, args=(p, queue), daemon=True).start()

    def receive(proc):
        try:
            line = streams[proc].get(timeout=max(0, min(deadline - time.monotonic(), 15)))
        except Empty:
            raise RuntimeError("pipe deadline") from None
        if len(line) > 32768 or (line and not line.endswith(b"\n")):
            raise RuntimeError("bad pipe frame")
        return line.rstrip(b"\r\n")

    def log(task, event):
        print(f"shop {task} {round((time.monotonic()-start)*1000)}ms {event}", flush=True)

    def command(task, kind):
        line = receive(gate)
        if not line or json.loads(line)["type"] != kind:
            raise RuntimeError("Rust rejected event")
        send(worker, line)
        log(task, kind)

    for task, events in [("t1", ["tool_proposal", "text_delta", "complete"]),
                         ("t2", ["text_delta", "complete"])]:
        command(task, "run")
        pending = None
        for seq, kind in enumerate(events, 1):
            if (task, seq) in {("t1", 1), ("t1", 2), ("t2", 1)}:
                line = receive(worker)
                if not line:
                    raise RuntimeError("Pi exited before request")
                msg = json.loads(line)
                if (msg["v"], msg["scope"], msg["task_id"], msg["type"]) != (1, "shop", task, "inference"):
                    raise RuntimeError("unexpected inference frame")
                log(task, "inference")
                stream = infer(worker, approved(digest), msg["payload"], task == "t2", deadline)
                if next(stream, False):
                    pending = stream
            line = receive(worker)
            if not line or len(line) > 512 or json.loads(line)["type"] != kind:
                raise RuntimeError(f"missing {task} event {seq}")
            send(gate, line)
            log(task, f"seq={seq} {kind}")
            if kind == "tool_proposal":
                command(task, "tool_result")
            if task == "t2" and seq == 1:
                if pending is None:
                    raise RuntimeError("stream ended before cancel")
                command(task, "cancel")
        if pending is not None:
            pending.close()
    worker.stdin.close()
    if receive(worker):
        raise RuntimeError("late worker output")
    gate.stdin.close()
    if receive(gate):
        raise RuntimeError("late gate output")
    for proc in (worker, gate):
        if proc.wait(timeout=5):
            raise RuntimeError("nonzero exit")
    log("t2", "Pi cancelled, worker and gate exit 0")


def main(digest):
    if not re.fullmatch("[a-f0-9]{64}", digest):
        raise SystemExit("Supply the approved local model SHA-256")
    name = approved(digest)
    if local("ps")["models"]:
        raise SystemExit("Use an idle Ollama server")
    for package in ("pi-agent-core", "pi-ai"):
        manifest = HERE / "node_modules" / "@earendil-works" / package / "package.json"
        if json.loads(manifest.read_text(encoding="utf-8"))["version"] != "1.10.0":
            raise SystemExit("Expected pinned Pi 1.10.0")
    env = {"SystemRoot": os.environ["SystemRoot"]} if os.name == "nt" else {}
    with tempfile.TemporaryDirectory(dir=HERE, prefix="build-") as folder:
        exe = Path(folder) / ("gate.exe" if os.name == "nt" else "gate")
        sp.run(["rustc", "--edition=2024", "-Dwarnings", "gate.rs", "-o", exe],
               cwd=HERE, check=True, timeout=60)
        sp.run([shutil.which("tsc.cmd" if os.name == "nt" else "tsc"), "adapter.ts",
                "--strict", "--target", "es2022", "--module", "nodenext", "--types",
                "node", "--skipLibCheck", "--outDir", Path(folder).name],
               cwd=HERE, check=True, timeout=60)
        args = [shutil.which("node"), "--permission", "--max-old-space-size=192",
                f"--allow-fs-read={HERE / 'node_modules'}", f"--allow-fs-read={HERE / 'package.json'}",
                Path(folder) / "adapter.js"]
        children = []
        try:
            for cmd in [[exe], args]:
                children.append(sp.Popen(cmd, cwd=folder, env=env, stdin=sp.PIPE,
                                         stdout=sp.PIPE, stderr=sp.DEVNULL))
            exchange(*children, digest)
        finally:
            for child in children:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=5)
            if any(m["digest"] == digest for m in local("ps")["models"]) and approved(digest) == name:
                local("generate", {"model": name, "keep_alive": 0, "stream": False})


if __name__ == "__main__":
    main(*sys.argv[1:])
