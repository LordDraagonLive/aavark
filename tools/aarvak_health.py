"""Health checks for an already verified Windows release, without owner data or accounts."""
import json
import os
from pathlib import Path
import secrets
import subprocess
import tempfile

GALAXIES = ("personal", "helagen", "osusala", "development")


def _execute(args, env, cwd, frames=(), timeout=30):
    payload = "".join(json.dumps(frame) + "\n" for frame in frames) + ("done\n" if str(args[-1]).endswith("adapter.mjs") else "")
    result = subprocess.run(args, env=env, cwd=cwd, input=payload.encode("ascii"),
                            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                            timeout=timeout, check=True,
                            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    if len(result.stdout) > 131072:
        raise ValueError("Unexpected probe output")
    return result.stdout.decode("utf8").splitlines()


def _dependencies(desktop, env):
    # No access to Pi authentication or network. Import only, never dispatch.
    args = [env["AARVAK_NODE"], "--permission", "--max-old-space-size=128",
            f"--allow-fs-read={desktop}"]
    probe = ("import {dispatch} from './cloud.mjs';"
             "if(typeof dispatch!=='function'||process.permission.has('net'))throw Error();"
             "console.log('ok')")
    if _execute(args + ["--input-type=module", "-e", probe], env, desktop) != ["ok"]:
        return False
    output = _execute(args + [str(desktop / "target/adapter.mjs")], env, desktop,
                      [{"model": "fixture", "text": "probe"}, "echo"])
    return output == ["ready", '"echo"', "stop"]


def _check(lines, sentinels, save):
    rows = iter(map(json.loads, lines))
    for epoch, galaxy in enumerate(GALAXIES, 1):
        history = next(rows)
        if (history["op"], history["galaxy"], history["epoch"], history["rows"]) != (
                "history", galaxy, epoch, []):
            return False
        response = next(rows)
        if (response["op"], response["galaxy"], response["epoch"]) != ("library", galaxy, epoch):
            return False
        result = response["result"]
        if save:
            if not result["saved"] or result["version"] != 1:
                return False
        elif [entry["text"] for entry in result["items"]] != [sentinels[galaxy]]:
            return False
    return not any(True for _ in rows)


def _worker(desktop, env):
    auth = {"owner": secrets.token_hex(32), "keys": secrets.token_hex(96)}
    sentinels = {g: secrets.token_hex(16) for g in GALAXIES}
    cluster = Path(env["AARVAK_ROOT"]) / auth["owner"] / "pg18"
    try:
        for save in (True, False):
            frames = [auth]
            for epoch, galaxy in enumerate(GALAXIES, 1):
                frames.append(dict(op="select", galaxy=galaxy))
                action = (dict(action="save", id=secrets.token_hex(16), version=0, text=sentinels[galaxy])
                          if save else dict(action="list", query=""))
                frames.append(dict(op="library", kind="memory", galaxy=galaxy,
                                   epoch=epoch, request=epoch, **action))
            lines = _execute([desktop / "target/debug/aarvak-chat.exe"], env,
                             env["AARVAK_ROOT"], frames, timeout=100)
            if not _check(lines, sentinels, save) or (cluster / "postmaster.pid").exists():
                return False
        return (cluster / "PG_VERSION").read_text().strip() == "18"
    finally:
        if (cluster / "postmaster.pid").exists():
            system = Path(env["SystemRoot"]) / "System32"
            _execute([Path(env["AARVAK_PG"]) / "pg_ctl.exe", "-D", cluster, "-w", "-t",
                      "15", "-m", "fast", "stop"],
                     dict(env, PATH=str(system), COMSPEC=str(system / "cmd.exe")), env["AARVAK_ROOT"])


def health(slot: Path) -> bool:
    try:
        desktop = slot.resolve(strict=True) / "desktop"
        local = Path(os.environ["LOCALAPPDATA"])
        with tempfile.TemporaryDirectory(prefix="aarvak-probe-") as private:
            env = dict(SystemRoot=os.environ["SystemRoot"], TEMP=private, TMP=private,
                       AARVAK_ROOT=private, AARVAK_DESKTOP=str(desktop),
                       AARVAK_PG=str(local / "Aarvak-P0-04/pgsql/bin"),
                       AARVAK_NODE=str(local / "Programs/Aarvak-Node/node-v26.15.0-win-x64/node.exe"))
            return _dependencies(desktop, env) and _worker(desktop, env)
    except (ValueError, OSError, subprocess.SubprocessError, StopIteration, KeyError, TypeError):
        return False
