"""Stable Windows entry point. Run from a trusted checkout outside the managed slots."""
import argparse
import contextlib
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import subprocess
import tempfile

import aarvak_fetch as source
import aarvak_update as slots
from aarvak_update import require

APP = "target/bastion/Aarvak.exe"
WORKER = "desktop/target/debug/aarvak-chat.exe"
SOURCE = Path(__file__).resolve().parents[1]


def protect(path):
    """Only the owner, SYSTEM and Administrators may inherit access."""
    require(slots._directory(path), "Invalid private directory")
    ps = Path(os.environ["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    script = r"""
$ErrorActionPreference='Stop'
$p=$env:AARVAK_PRIVATE_DIR
$acl=[Security.AccessControl.DirectorySecurity]::new()
$acl.SetAccessRuleProtection($true,$false)
foreach($id in @([Security.Principal.WindowsIdentity]::GetCurrent().User.Value,'S-1-5-18','S-1-5-32-544')){
  $acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new(
    [Security.Principal.SecurityIdentifier]::new($id),'FullControl','ContainerInherit,ObjectInherit','None','Allow'))
}
[IO.Directory]::SetAccessControl($p,$acl)
"""
    subprocess.run([ps, "-NoProfile", "-NonInteractive", "-Command", script],
                   env={"SystemRoot":os.environ["SystemRoot"], "AARVAK_PRIVATE_DIR":str(path)},
                   stdin=subprocess.DEVNULL, check=True, timeout=30, creationflags=subprocess.CREATE_NO_WINDOW)


def owners(chat):
    require(slots._directory(chat), "Missing storage")
    result = []
    for item in chat.iterdir():
        if item.name in ("desktop.lock", "TauriView", "View"):
            continue
        require(re.fullmatch("[a-f0-9]{64}", item.name) and slots._directory(item), "Unexpected storage")
        pg = item / "pg18"
        require(slots._directory(pg) and (pg/"PG_VERSION").read_bytes().strip()==b"18"
                and (pg/"global/pg_control").is_file() and not (pg/"postmaster.pid").exists()
                and not (item/"initializing").exists(), "Incomplete or running PostgreSQL")
        result.append(item)
    require(result, "No existing Galaxy data to verify")
    return sorted(result)


@contextlib.contextmanager
def offline(chat):
    import msvcrt
    with contextlib.ExitStack() as stack:
        def lock(path):
            require(not slots._directory(path), "Expected existing application lock")
            stream=stack.enter_context(path.open("r+b"))
            msvcrt.locking(stream.fileno(),msvcrt.LK_NBLCK,1)
        lock(chat/"desktop.lock")
        existing=owners(chat)
        for owner in existing:
            lock(owner/"chat.lock")
        require(owners(chat)==existing, "Owner change")
        yield


def manifest(directories):
    digest=hashlib.sha256()
    for item in directories:
        digest.update(item.name.encode("ascii"))
        digest.update(slots.fingerprint(item,skip_locks=True).encode("ascii"))
    return digest.hexdigest()


def verified_backup(chat,root):
    copies=[]
    out=Path(tempfile.mkdtemp(prefix="backup-",dir=root))
    protect(out)
    for owner in owners(chat):
        copy=out/owner.name
        copy.mkdir()
        slots.copy_backup(owner,copy)
        copies.append(copy)
    result=manifest(copies)
    (out/"verified.sha256").write_text(result,encoding="ascii")
    return result


def embedded_schema(slot, schema):
    # Verify the build actually embeds the same SQL that accompanies its worker.
    with (slot/WORKER).open("rb") as worker, mmap.mmap(worker.fileno(),0,access=mmap.ACCESS_READ) as data:
        return bool(schema) and data.find(schema)>=0


def active(root):
    if not (root/"state.json").exists():
        return None
    with slots._locked(root):
        record=slots._state(root)["active"]
        return slots._slot(root,record) if record else None


def legacy_files(legacy):
    return {path: slots._file_hash(legacy/path)
            for path in (APP, WORKER, "desktop/target/adapter.mjs")}


def transition(root,chat,check,*,revert=False,legacy=SOURCE):
    held=root/"paused"
    if not revert and held.exists():
        return active(root)
    if not revert:
        revision=source.head()
        previous=active(root)
        if previous and json.loads((previous/"release.json").read_text())["revision"]==revision:
            return previous
    def snapshot():
        return manifest(owners(chat))
    def backup():
        return verified_backup(chat,root)
    def verify(slot):
        schema=(slot/slots.SCHEMA).read_bytes()
        if not embedded_schema(slot,schema):
            return False
        if not revert and not previous:
            if not embedded_schema(legacy,schema):
                return False
            (root/"legacy.json").write_text(json.dumps(legacy_files(legacy)),encoding="ascii")
        if not check(slot):
            return False
        return revert or source.head()==revision
    if revert:
        with offline(chat):
            held.touch()
            with slots._locked(root):
                state=slots._state(root)
                if state["active"] and not state["previous"]:
                    require(legacy_files(legacy)==json.loads((root/"legacy.json").read_text()),
                            "Original installation changed")
                    before=snapshot()
                    require(before==backup()==snapshot(),"Backup failed")
                    slots._save(root,{"active":None,"previous":None})
                    return None
            return slots.rollback(root,snapshot,backup,verify)
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        archive,digest=source.fetch(Path(tmp),revision)
        with offline(chat):
            return slots.install(root,archive,revision,digest,snapshot,backup,verify)


def main():
    from aarvak_health import health
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument("--rollback",action="store_true")
    mode.add_argument("--resume",action="store_true")
    mode.add_argument("--offline",action="store_true")
    args=parser.parse_args()
    base=Path(os.environ["LOCALAPPDATA"])/"Aarvak"
    root=base/"Releases"
    root.mkdir(parents=True,exist_ok=True)
    protect(root)
    with slots._locked(root/"launcher"):
        if not (root/"checkout.path").exists():
            with (root/"checkout.path").open("x",encoding="utf8") as path:
                path.write(str(SOURCE))
        require((root/"checkout.path").read_text(encoding="utf8")==str(SOURCE),"Checkout changed")
        if args.resume:
            (root/"paused").unlink(missing_ok=True)
        if not args.offline:
            try:
                transition(root,base/"Chat",health,revert=args.rollback)
            except Exception:
                if args.rollback:
                    raise SystemExit("Rollback blocked. Check backups and available slots. Updates paused.")
                print("Update unavailable or blocked. Using the last verified installation.")
        release=active(root) or SOURCE
        print("Starting",release.name)
        subprocess.Popen([release/APP],cwd=SOURCE,stdin=subprocess.DEVNULL)


if __name__=="__main__":
    main()
