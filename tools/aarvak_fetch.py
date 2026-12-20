"""Read-only retrieval of a verified master Actions artifact via installed GitHub CLI."""
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tempfile
import threading
import zipfile
from aarvak_update import valid_revision

REPO = "LordDraagonLive/aavark"
WORKFLOW = ".github/workflows/windows-master.yml"
PIN = Path(__file__).resolve().parents[1] / WORKFLOW
CLI = r"C:\Program Files\GitHub CLI\gh.exe"
MAX = 3 * 1024**3


def require(condition):
    if not condition:
        raise RuntimeError("Release provenance or integrity check failed")


def copy_limited(stream, dest, limit):
    total = 0
    digest = hashlib.sha256()
    while block := stream.read(65536):
        total += len(block)
        require(total <= limit)
        dest.write(block)
        digest.update(block)
    require(total > 0)
    return digest.hexdigest()


def request(endpoint, output, limit):
    # Use only gh's stored login for github.com, never environment tokens or repo overrides.
    env = {key: os.environ[key] for key in ("SystemRoot", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP") if key in os.environ}
    env.update(GH_PROMPT_DISABLED="1", GH_NO_UPDATE_NOTIFIER="1", GH_NO_EXTENSION_UPDATE_NOTIFIER="1")
    with subprocess.Popen([CLI, "api", "--hostname", "github.com", "--method", "GET",
                           f"repos/{REPO}/{endpoint}".rstrip("/")], cwd=Path(CLI).parent, env=env,
                          stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                          creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0)) as proc:
        timer = threading.Timer(300 if limit == MAX else 30, proc.kill)
        timer.start()
        try:
            digest = copy_limited(proc.stdout, output, limit)
            require(proc.wait() == 0)
            return digest
        finally:
            timer.cancel()
            if proc.poll() is None:
                proc.kill()


def api(endpoint):
    import io
    output = io.BytesIO()
    request(endpoint, output, 2 * 1024**2)
    return json.loads(output.getvalue())


def head():
    # A merge is the sole human gate. Never adopt an unprotected branch tip.
    rules = api("rules/branches/master")
    require(isinstance(rules, list) and all(isinstance(row, dict) for row in rules))
    require({"pull_request", "deletion", "non_fast_forward"}.issubset(
        row.get("type") for row in rules if isinstance(row.get("type"), str)))
    revision = api("git/ref/heads/master")["object"]["sha"]
    require(valid_revision(revision))
    return revision


def valid_id(value):
    return type(value) is int and value > 0


def fetch(folder: Path, revision: str) -> tuple[Path, str]:
    require(head() == revision)
    repo = api("")
    require(repo["full_name"] == REPO and valid_id(repo["id"]))
    workflow = api(f"contents/{WORKFLOW}?ref={revision}")
    local = PIN.read_bytes().replace(b"\r\n", b"\n")
    # Git's file identifier, separate from the artifact SHA-256 verification.
    git_hash = hashlib.sha256 if len(revision) == 64 else hashlib.sha1
    require(workflow["type"] == "file" and workflow["path"] == WORKFLOW and
            workflow["sha"] == git_hash(f"blob {len(local)}\0".encode() + local).hexdigest())
    runs = api("actions/workflows/windows-master.yml/runs?event=push&branch=master&head_sha="
               + revision + "&per_page=1")["workflow_runs"]
    require(len(runs) == 1)
    run = runs[0]
    require(valid_id(run["id"]) and run["path"] == WORKFLOW and run["event"] == "push"
            and run.get("actor", {}).get("login") == REPO.split("/")[0]
            and run["status"] == "completed" and run["conclusion"] == "success"
            and run["head_sha"] == revision and run["head_branch"] == "master"
            and run["repository"]["id"] == repo["id"] == run["head_repository"]["id"])
    items = api(f"actions/runs/{run['id']}/artifacts")["artifacts"]
    require(len(items) == 1)
    artifact = items[0]
    origin = artifact["workflow_run"]
    require(valid_id(artifact["id"]) and artifact["name"] == "aarvak-windows-" + revision
            and artifact["expired"] is False and 0 < artifact["size_in_bytes"] <= MAX
            and origin["id"] == run["id"] and origin["head_sha"] == revision
            and origin["head_branch"] == "master"
            and origin["repository_id"] == repo["id"] == origin["head_repository_id"]
            and re.fullmatch("sha256:[0-9a-f]{64}", artifact["digest"]))
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    target = folder / "aarvak.zip"
    require(not target.exists())
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        outer = Path(temp) / "artifact"
        candidate = Path(temp) / "aarvak.zip"
        with outer.open("xb") as output:
            digest = request(f"actions/artifacts/{artifact['id']}/zip", output, MAX)
        require(artifact["digest"] == "sha256:" + digest and outer.stat().st_size == artifact["size_in_bytes"])
        with zipfile.ZipFile(outer) as archive:
            require(sorted(archive.namelist()) == ["aarvak.zip", "aarvak.zip.sha256"])
            for entry in archive.infolist():
                require(entry.filename == entry.orig_filename and not stat.S_ISLNK(entry.external_attr >> 16))
            with archive.open("aarvak.zip.sha256") as stream:
                expected = stream.read(66)
                require(re.fullmatch(rb"[a-f0-9]{64}\n?", expected))
            with archive.open("aarvak.zip") as stream, candidate.open("xb") as output:
                sha = copy_limited(stream, output, MAX)
            require(sha == expected.decode().strip())
        require(head() == revision)
        os.link(candidate, target)
    return target, sha
