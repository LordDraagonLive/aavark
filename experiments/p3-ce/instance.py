"""Windows test harness. Only manage a newly created labelled Debian container."""
from pathlib import Path
import secrets, subprocess, sys, re, json

IMAGE = "activepieces/activepieces@sha256:bd0e6e935689f8a644a912db9511c2d71b944d90a15e128b1eff7535eb1adf39"
ROOT = Path(__file__).resolve().parent / "target"
LEASE = ROOT / "lease.json"
WSL = ["wsl.exe","-d","Debian","-u","root","--exec"]


def docker(*args):
    return subprocess.run([*WSL,"docker",*args],check=True,capture_output=True,timeout=90).stdout.decode().strip()


def owned():
    name,cid = json.loads(LEASE.read_text())
    if not re.fullmatch("aarvak-p3-[a-f0-9]{20}", name) or not re.fullmatch("[a-f0-9]{64}",cid):
        raise ValueError("invalid lease")
    if docker("inspect","--format","{{.Name}} {{.Config.Image}}",cid) != "/"+name+" "+IMAGE:
        raise ValueError("ownership mismatch")
    return name,cid


def start():
    ROOT.mkdir(exist_ok=True)
    name="aarvak-p3-"+secrets.token_hex(10)
    with LEASE.open("x") as lease:
        # Generate credentials inside Debian. No bind mounts, host credentials or image pulls.
        command = f"""set -eu
export AP_JWT_SECRET=$(openssl rand -hex 32)
export AP_ENCRYPTION_KEY=$(openssl rand -hex 16)
docker run --pull never -d --name {name} --label aarvak.p3=disposable --memory 3g --cpus 2 --pids-limit 512 -p 127.0.0.1:18716:80 -e AP_JWT_SECRET -e AP_ENCRYPTION_KEY -e AP_INTERNAL_URL=http://127.0.0.1:80/api -e AP_FRONTEND_URL=http://127.0.0.1:18716 -e AP_EDITION=ce -e AP_TELEMETRY_ENABLED=false -e AP_DB_TYPE=PGLITE -e AP_REDIS_TYPE=MEMORY -e AP_WORKER_CONCURRENCY=1 {IMAGE}
"""
        result=subprocess.run([*WSL,"bash","-s"],input=command.encode(),capture_output=True,timeout=90)
        if result.returncode:
            raise RuntimeError("Docker launch failed, inspect disposable instance before retrying")
        cid=result.stdout.decode().strip()
        json.dump([name,cid],lease)
    print("Disposable CE launched",flush=True)


def stop():
    _,cid=owned()
    docker("stop","--time","25",cid)
    docker("rm","-v",cid)
    if docker("ps","-aq","--filter","id="+cid):
        raise RuntimeError("cleanup incomplete")
    LEASE.unlink()
    print("Verified test container removal")


if __name__ == "__main__" and sys.argv[1:]==["stop"]:
    stop()
