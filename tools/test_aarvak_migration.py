"""Opt-in migration rehearsal using two known candidate builds and synthetic data only."""
import json
import os
from pathlib import Path
import secrets
import shutil
import tempfile
import unittest

from aarvak_health import GALAXIES, _execute
from aarvak_update import copy_backup, fingerprint


@unittest.skipUnless(os.environ.get("AARVAK_MIGRATION_TRIAL") == "1", "needs two trusted local builds")
class Migration(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix="av-mig-")
        self.addCleanup(scratch.cleanup)
        self.home = Path(scratch.name)
        self.auth = dict(owner=secrets.token_hex(32), keys=secrets.token_hex(96))
        self.ids = {g: secrets.token_hex(16) for g in GALAXIES}
        self.markers = {g: secrets.token_hex(12) for g in GALAXIES}

    def copy_worker(self, name):
        source = Path(__file__).resolve().parents[1] / "target" / name / "desktop"
        exe = self.home / name / "aarvak-chat.exe"
        exe.parent.mkdir()
        shutil.copyfile(source / "target/debug/aarvak-chat.exe", exe)
        schema = (source / "src/schema.sql").read_bytes()
        self.assertTrue(schema and schema in exe.read_bytes())
        return exe, schema.replace(b"\r\n", b"\n")

    def check(self, exe, root, version, write=False):
        frames = [self.auth]
        for epoch, g in enumerate(GALAXIES, 1):
            frames.append(dict(op="select", galaxy=g))
            def request(action, kind="memory", **kwargs):
                frames.append(dict(op="library", galaxy=g, epoch=epoch, request=len(frames),
                                   kind=kind, action=action, **kwargs))
            if write:
                request("save", id=self.ids[g], version=version-1, text=self.markers[g]+str(version))
                if version == 1:
                    request("import", "archive", items=[dict(conversation="synthetic", message="1",
                            title="fixture", role="user", text=self.markers[g])])
            request("versions", id=self.ids[g])
            request("list", "archive", query="")
        pg = Path(os.environ["LOCALAPPDATA"]) / "Aarvak-P0-04/pgsql/bin"
        env = dict(SystemRoot=os.environ["SystemRoot"], TEMP=str(self.home), TMP=str(self.home),
                   AARVAK_ROOT=str(root), AARVAK_DESKTOP=str(exe.parent), AARVAK_PG=str(pg))
        cluster = root / self.auth["owner"] / "pg18"
        try:
            results = _execute([exe], env, root, frames, timeout=110)
        finally:
            if (cluster / "postmaster.pid").exists():
                system = Path(env["SystemRoot"]) / "System32"
                _execute([pg / "pg_ctl.exe", "-D", cluster, "-w", "-t", "15", "-m", "fast", "stop"],
                         dict(env, PATH=str(system), COMSPEC=str(system / "cmd.exe")), root)
                self.fail("Worker left PostgreSQL running")
        self.assertEqual((cluster / "PG_VERSION").read_text().strip(), "18")
        self.assertEqual(len(results), len(frames)-1)
        for input_, line in zip(frames[1:], results, strict=True):
            row = json.loads(line)
            g = input_["galaxy"]
            self.assertTrue(row.get("galaxy")==g and row.get("epoch")==GALAXIES.index(g)+1)
            if input_["op"]=="select":
                self.assertTrue(row["op"]=="history" and row["rows"]==[])
                continue
            self.assertTrue(row["op"]=="library" and row["request"]==input_["request"])
            result = row["result"]
            if input_["action"]=="save":
                self.assertTrue(result["saved"] and result["version"]==version)
            elif input_["action"]=="import":
                self.assertEqual(result["added"],1)
            else:
                expected = ([self.markers[g]+str(v) for v in range(version,0,-1)]
                            if input_["action"]=="versions" else [self.markers[g]])
                self.assertTrue([i["text"] for i in result["items"]]==expected)

    def test_migrate_and_reopen(self):
        old, original = self.copy_worker("verification")
        candidate, newer = self.copy_worker("verified-update")
        current = Path(__file__).resolve().parents[1] / "desktop/src/schema.sql"
        self.assertTrue(newer == current.read_bytes().replace(b"\r\n",b"\n"))
        self.assertTrue(b"CREATE TABLE IF NOT EXISTS foundry_tasks" in newer and original != newer)
        source, clone = self.home / "before", self.home / "clone"
        source.mkdir()
        clone.mkdir()
        self.check(old, source, 1, write=True)
        baseline = copy_backup(source, clone)
        self.check(candidate, clone, 1)
        self.check(candidate, clone, 2, write=True)
        self.check(old, clone, 2)
        self.check(candidate, clone, 2)
        self.assertTrue(fingerprint(source, True) == baseline)


if __name__ == "__main__":
    unittest.main()
