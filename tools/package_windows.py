"""Assemble a Windows runtime only from a clean master CI build."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

from aarvak_update import _directory, _entries, _extract, valid_revision


FILES = {
    "target/bastion/Aarvak.exe": "desktop/shell/target/release/aarvak.exe",
    "desktop/target/debug/aarvak-chat.exe": "desktop/target/release/aarvak-chat.exe",
    **{f"desktop/{p}": f"desktop/{p}" for p in (
        "target/adapter.mjs", "package.json", "cloud.mjs", "src/schema.sql"
    )},
}


def assemble(root, revision, output):
    if not valid_revision(revision):
        raise ValueError("Invalid revision")
    sources = {}
    for name, path in FILES.items():
        source = root / path
        for parent in source.relative_to(root).parents:
            if not _directory(root / parent):
                raise ValueError("Invalid build path")
        if _directory(source) or not source.stat().st_size:
            raise ValueError("Missing runtime input")
        sources[name] = source
    modules = root / "desktop/node_modules"
    for path, directory in _entries(modules, False):
        if directory:
            continue
        name = path.name.casefold()
        if name.startswith(".env") or name in {".npmrc", ".gitconfig", "auth.json"} or name.endswith((".pem", ".key", ".pfx")):
            raise ValueError("Unexpected private file in dependency tree")
        if ".bin" not in path.relative_to(modules).parts:
            sources[path.relative_to(root).as_posix()] = path
    for package in json.loads((root / "desktop/package.json").read_text(encoding="utf8"))["dependencies"]:
        if f"desktop/node_modules/{package}/package.json" not in sources:
            raise ValueError("Missing installed dependency")
    output.mkdir(parents=True, exist_ok=False)
    archive = output / "aarvak.zip"
    with zipfile.ZipFile(archive, "x", compression=zipfile.ZIP_DEFLATED) as bundle:
        bundle.writestr("release.json", json.dumps({"branch": "master", "revision": revision}))
        for name, source in sorted(sources.items()):
            bundle.write(source, name)
    with tempfile.TemporaryDirectory() as check:
        _extract(archive, Path(check), revision)
    with archive.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    (output / "aarvak.zip.sha256").write_bytes((digest + "\n").encode("ascii"))
    print(f"Windows candidate {revision} SHA256 {digest}")


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[1]
    revision = os.environ["GITHUB_SHA"]
    if (os.environ.get("GITHUB_REF") != "refs/heads/master"
            or os.environ.get("GITHUB_EVENT_NAME") != "push"
            or subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root).decode().strip() != revision):
        raise SystemExit("Expected checked out master push")
    subprocess.run(["git", "diff", "--exit-code", "--quiet", "HEAD"], cwd=root, check=True)
    assemble(root, revision, root / "target/windows-candidate")
