"""Test the update archive contract with inert files."""
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from package_windows import FILES, assemble


class Packaging(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.out = self.root / "output"
        for path in FILES.values():
            file = self.root / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(b"fixture")
        (self.root / "desktop/package.json").write_text('{"dependencies":{"fixture":"1"}}')
        self.dep = self.root / "desktop/node_modules/fixture"
        self.dep.mkdir(parents=True)
        (self.dep / "package.json").write_bytes(b"{}")
        self.sha = "c" * 64

    def test_exact_files(self):
        (self.root / "desktop/.env").write_bytes(b"excluded")
        assemble(self.root, self.sha, self.out)
        with zipfile.ZipFile(self.out / "aarvak.zip") as archive:
            self.assertEqual(set(archive.namelist()), set(FILES) | {
                "release.json", "desktop/node_modules/fixture/package.json"})
            self.assertEqual(json.loads(archive.read("release.json")),
                             {"branch": "master", "revision": self.sha})
        self.assertEqual((self.out / "aarvak.zip.sha256").read_text().strip(),
                         hashlib.sha256((self.out / "aarvak.zip").read_bytes()).hexdigest())
        with self.assertRaises(FileExistsError):
            assemble(self.root, self.sha, self.out)

    def test_missing_dependency(self):
        (self.dep / "package.json").unlink()
        with self.assertRaises(ValueError):
            assemble(self.root, self.sha, self.out)

    def test_unexpected_private_configuration(self):
        (self.dep / ".npmrc").write_bytes(b"excluded")
        with self.assertRaises(ValueError):
            assemble(self.root, self.sha, self.out)

    def test_revision(self):
        with self.assertRaises(ValueError):
            assemble(self.root, "master", self.out)

    def test_incomplete(self):
        (self.root / "desktop/src/schema.sql").write_bytes(b"")
        with self.assertRaises(ValueError):
            assemble(self.root, self.sha, self.out)


if __name__ == "__main__":
    unittest.main()
