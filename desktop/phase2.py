"""Disposable Phase 2. No enrolled identity or real archive."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

here = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix="aarvak-phase2-") as root:
    env = {k: v for k,v in os.environ.items() if k.upper() in {
        "USERPROFILE","PATH","SYSTEMROOT","COMSPEC","LOCALAPPDATA","APPDATA",
        "HOMEDRIVE","HOMEPATH","PROGRAMFILES","PROGRAMFILES(X86)","PROGRAMDATA",
        "PATHEXT","RUSTUP_HOME","CARGO_HOME","SYSTEMDRIVE","WINDIR"}}
    env.update(AARVAK_ROOT=root, AARVAK_DESKTOP=str(here),
               AARVAK_PG=str(Path(os.environ["LOCALAPPDATA"])/"Aarvak-P0-04/pgsql/bin"),
               AARVAK_NODE=shutil.which("node"), TEMP=root, TMP=root)
    subprocess.run(["cargo","test","--locked","--offline","phase2::demonstration",
                    "--","--ignored"],cwd=here,check=True,env=env,timeout=300)
print("PASS isolated Phase 2 and cluster cleanup")
