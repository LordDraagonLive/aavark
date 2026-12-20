"""Synthetic health probe tests. Real local binaries run only in the opt-in disposable copy."""
import json
import os
from pathlib import Path
import shutil
import tempfile
import unittest

import aarvak_health as h


class Health(unittest.TestCase):
    def test_reject_mixed_or_missing_galaxy(self):
        markers = {g: str(n) for n,g in enumerate(h.GALAXIES)}
        frames = []
        for n,g in enumerate(h.GALAXIES,1):
            frames.extend([dict(op="history", epoch=n, galaxy=g, rows=[]),
                           dict(op="library", epoch=n, galaxy=g,
                                result={"items":[{"text":markers[g]}]})])
        self.assertTrue(h._check(map(json.dumps,frames), markers, False))
        frames[-1]["result"]["items"] = []
        self.assertFalse(h._check(map(json.dumps,frames), markers, False))
        frames[-1]["result"]["items"] = [{"text":markers[h.GALAXIES[0]]}]
        self.assertFalse(h._check(map(json.dumps,frames), markers, False))

    def test_incomplete_slot(self):
        with tempfile.TemporaryDirectory() as temp:
            self.assertFalse(h.health(Path(temp)))

    @unittest.skipUnless(os.environ.get("AARVAK_HEALTH_TRIAL")=="1", "requires installed Windows tools")
    def test_disposable_copy(self):
        source = Path(__file__).resolve().parents[1] / "desktop"
        with tempfile.TemporaryDirectory() as temp:
            desktop = Path(temp) / "desktop"
            for file in ["target/debug/aarvak-chat.exe","target/adapter.mjs","package.json","cloud.mjs"]:
                (desktop / file).parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(source / file, desktop / file)
            shutil.copytree(source / "node_modules",desktop / "node_modules")
            self.assertTrue(h.health(Path(temp)))


if __name__=="__main__":
    unittest.main()
