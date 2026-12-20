"""Offline release slots. Caller verifies master provenance and holds all DB locks.

Use a private, trusted root outside Chat. Never execute a release in the updater.
No migrations. A rollback switches code only and never writes to the live database.
"""
import hashlib
import json
import os
from pathlib import Path, PureWindowsPath
import re
import shutil
import stat
import tempfile
import zipfile
from contextlib import contextmanager

SCHEMA = "desktop/src/schema.sql"
REQUIRED = {"release.json", "target/bastion/Aarvak.exe", "desktop/package.json",
            "desktop/target/debug/aarvak-chat.exe", "desktop/target/adapter.mjs", SCHEMA}


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def _directory(path):
    info = path.lstat()
    require(not getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT
            and (stat.S_ISDIR(info.st_mode) or stat.S_ISREG(info.st_mode)),
            "Unsupported link or special file")
    return stat.S_ISDIR(info.st_mode)


def _file_hash(path):
    require(not _directory(path), "Expected a file")
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def _entries(path, skip_locks):
    require(_directory(path), "Expected a directory")
    for item in sorted(path.iterdir()):
        if _directory(item):
            yield item, True
            yield from _entries(item, skip_locks)
        elif not (skip_locks and item.name == "chat.lock"):
            yield item, False


def fingerprint(path, skip_locks=False):
    path = Path(path)
    digest = hashlib.sha256()
    for item, directory in _entries(path, skip_locks):
        entry = [item.relative_to(path).as_posix(), None if directory else _file_hash(item)]
        digest.update(json.dumps(entry, ensure_ascii=True).encode("ascii") + b"\n")
    return digest.hexdigest()


def copy_backup(chat, output):
    """Copy an offline tree into an already protected empty folder and read it back."""
    chat, output = Path(chat), Path(output)
    require(_directory(output) and not any(output.iterdir())
            and not output.resolve().is_relative_to(chat.resolve()), "Invalid backup destination")
    before = fingerprint(chat, skip_locks=True)
    for item, directory in _entries(chat, True):
        target = output / item.relative_to(chat)
        if directory:
            target.mkdir()
        else:
            with item.open("rb") as src, target.open("xb") as dst:
                shutil.copyfileobj(src, dst)
                dst.flush()
                os.fsync(dst.fileno())
    result = fingerprint(output)
    require(result == before == fingerprint(chat, skip_locks=True), "Backup verification failed")
    return result


@contextmanager
def _locked(root):
    root.mkdir(parents=True, exist_ok=True)
    require(_directory(root), "Invalid installation root")
    with (root / "update.lock").open("a+b") as lock:
        if os.name == "nt":
            import msvcrt
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield


def _save(root, state):
    with tempfile.NamedTemporaryFile(dir=root, delete=False, mode="w", encoding="ascii") as tmp:
        json.dump(state, tmp)
        tmp.flush()
        os.fsync(tmp.fileno())
    os.replace(tmp.name, root / "state.json")


def _state(root):
    path = root / "state.json"
    if not path.exists():
        return {"active": None, "previous": None}
    require(not _directory(path) and path.stat().st_size < 4096, "Invalid release state")
    state = json.loads(path.read_text(encoding="ascii"))
    if "pending" in state:
        # A crash before the post-switch check leaves the old slot authoritative.
        state = state["pending"]
        _save(root, state)
    return state


def _hex(value, length=64):
    return isinstance(value, str) and len(value) == length and re.fullmatch("[a-f0-9]+", value)


def valid_revision(value):
    return isinstance(value, str) and len(value) in (40, 64) and bool(_hex(value, len(value)))


def _slot(root, record):
    require(record and _hex(record["sha256"]) and valid_revision(record["revision"]), "No verified slot")
    releases = root / "releases"
    path = releases / record["sha256"]
    require(_directory(releases) and fingerprint(path) == record["tree"], "Release integrity failed")
    return path


def current(root):
    root = Path(root)
    with _locked(root):
        return _slot(root, _state(root)["active"])


def _extract(archive, folder, revision):
    with zipfile.ZipFile(archive) as package:
        items = package.infolist()
        require(len(items) <= 60000 and sum(item.file_size for item in items) <= 3 * 1024**3,
                "Package exceeds limits")
        names = set()
        for item in items:
            name = item.filename
            parts = name.split("/")
            require(name == item.orig_filename and not item.is_dir()
                    and not re.search(r'[\\:<>"|?*\x00-\x1f]', name)
                    and all(p and not p.endswith((" ", ".")) and not PureWindowsPath(p).is_reserved()
                            for p in parts)
                    and not stat.S_ISLNK(item.external_attr >> 16)
                    and name.casefold() not in names, "Unsafe archive entry")
            names.add(name.casefold())
            target = folder.joinpath(*parts)
            target.parent.mkdir(parents=True, exist_ok=True)
            with package.open(item) as src, target.open("xb") as dst:
                shutil.copyfileobj(src, dst)
    require(all((folder / rel).is_file() and (folder / rel).stat().st_size for rel in REQUIRED),
            "Incomplete release")
    meta = folder / "release.json"
    require(meta.stat().st_size <= 65536, "Invalid metadata")
    details = json.loads(meta.read_text(encoding="utf-8-sig"))
    require(details.get("branch") == "master" and details.get("revision") == revision,
            "Master revision mismatch")


def _switch(root, state, candidate, snapshot, backup, health):
    destination = _slot(root, candidate)
    before = snapshot()
    require(_hex(before) and backup() == before, "Unverified backup")
    if state["active"]:
        require(state["active"]["schema"] == _file_hash(destination / SCHEMA),
                "Schema change requires a reviewed migration")
    require(health(destination) is True, "Offline health check failed")
    require(snapshot() == before, "Data changed before activation")
    _slot(root, candidate)
    switched = {"active": candidate, "previous": state["active"]}
    _save(root, dict(switched, pending=state))
    try:
        require(snapshot() == before, "Data changed during activation")
        _save(root, switched)
    except Exception:
        _save(root, state)
        raise
    return destination


def install(root, archive, revision, approved_sha256, snapshot, backup, health):
    root, archive = Path(root), Path(archive)
    require(valid_revision(revision) and _hex(approved_sha256), "Invalid master identity")
    with _locked(root):
        state = _state(root)
        releases = root / "releases"
        releases.mkdir(exist_ok=True)
        require(_directory(releases), "Invalid slot directory")
        slot = releases / approved_sha256
        with tempfile.TemporaryDirectory(dir=root) as tmp:
            package = Path(tmp) / "package.zip"
            require(not _directory(archive) and archive.stat().st_size <= 3 * 1024**3, "Invalid ZIP")
            shutil.copyfile(archive, package)
            require(_file_hash(package) == approved_sha256, "Artifact SHA mismatch")
            folder = Path(tmp) / "release"
            folder.mkdir()
            _extract(package, folder, revision)
            record = dict(revision=revision, sha256=approved_sha256, tree=fingerprint(folder),
                          schema=_file_hash(folder / SCHEMA))
            if not slot.exists():
                folder.rename(slot)
        if state["active"] == record:
            return _slot(root, record)
        return _switch(root, state, record, snapshot, backup, health)


def rollback(root, snapshot, backup, health):
    root = Path(root)
    with _locked(root):
        state = _state(root)
        return _switch(root, state, state["previous"], snapshot, backup, health)
