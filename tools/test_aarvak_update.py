"""Run with python -B tools/test_aarvak_update.py. Synthetic files only."""
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

import aarvak_update as update


class Releases(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.home = Path(tmp.name)
        self.root = self.home / "slots"
        self.chat = self.home / "chat"
        for galaxy in ("first", "second"):
            directory = self.chat / "owner" / galaxy
            directory.mkdir(parents=True)
            (directory / "record").write_bytes(b"one")
            (directory / "empty").mkdir()
        (self.chat / "owner/chat.lock").touch()
        self.message = self.chat / "owner/second/record"
        self.first = self.install("a")

    def release(self, letter, other=None, schema="v1", width=40):
        archive = self.home / "test.zip"
        revision = letter * width
        with zipfile.ZipFile(archive, "w") as package:
            for name in sorted(update.REQUIRED):
                value = letter
                if name == "release.json":
                    value = json.dumps(dict(revision=revision, branch="master"))
                if name == update.SCHEMA:
                    value = schema
                package.writestr(name, value)
            if other:
                package.writestr(other, "unsafe")
        return archive, revision, update._file_hash(archive)

    def snapshot(self):
        return update.fingerprint(self.chat, skip_locks=True)

    def backup(self):
        return update.copy_backup(self.chat, Path(tempfile.mkdtemp(dir=self.home)))

    def install(self, letter, health=lambda _: True, **kwargs):
        return update.install(self.root, *self.release(letter, **kwargs), self.snapshot, self.backup, health)

    def test_sha256_revision_and_invalid_lengths(self):
        new = self.install("b", width=64)
        self.assertEqual(update.current(self.root), new)
        for width in (39, 41, 63, 65):
            with self.assertRaises(RuntimeError):
                self.install("c", width=width)
        self.assertEqual(update.current(self.root), new)

    def test_rollback_preserves_new_data_even_on_broken_binary(self):
        new = self.install("b")
        self.assertEqual(self.install("b"), new)
        self.message.write_bytes(b"two")
        (new / "target/bastion/Aarvak.exe").write_bytes(b"broken")
        with self.assertRaises(RuntimeError):
            update.current(self.root)
        self.assertEqual(update.rollback(self.root, self.snapshot, self.backup, lambda _: True), self.first)
        self.assertEqual(self.message.read_bytes(), b"two")

    def test_reject_stale_master_and_digest_and_failed_backup(self):
        archive, revision, digest = self.release("b")
        for rev, sha in [(revision, "0"*64), ("0"*40, digest)]:
            with self.assertRaises(RuntimeError):
                update.install(self.root, archive, rev, sha, self.snapshot, self.backup, lambda _: True)
        with self.assertRaises(RuntimeError):
            update.install(self.root, archive, revision, digest, self.snapshot, lambda: "0"*64, lambda _: True)
        self.assertEqual(update.current(self.root), self.first)

    def test_schema_change_health_and_path_rejections(self):
        for args in [{"schema":"v2"}, {"health":lambda _:False}, {"other":"../x"},
                     {"other":"C:/x"}, {"other":"foo:ads"}, {"other":"RELEASE.JSON"},
                     {"other":"x/CON.txt"}, {"other":"dir//evil"}]:
            with self.assertRaises(RuntimeError):
                self.install("b", **args)
            self.assertEqual(update.current(self.root), self.first)

    def test_preflight_loss(self):
        def changed(_):
            self.message.write_bytes(b"two")
            return True
        with self.assertRaisesRegex(RuntimeError, "before activation"):
            self.install("b", health=changed)
        self.assertEqual(update.current(self.root), self.first)

    def test_interruption_and_post_switch_loss(self):
        for interrupt in (False, True):
            def snapshot():
                state = json.loads((self.root / "state.json").read_text())
                if "pending" in state:
                    if interrupt:
                        raise KeyboardInterrupt
                    self.message.unlink()
                return self.snapshot()
            with self.assertRaises(KeyboardInterrupt if interrupt else RuntimeError):
                update.install(self.root, *self.release("b"), snapshot, self.backup, lambda _: True)
            self.assertEqual(update.current(self.root), self.first)
            self.message.write_bytes(b"one")

    def test_previous_slot_tamper(self):
        second = self.install("b")
        (self.first / "desktop/package.json").write_bytes(b"different")
        with self.assertRaises(RuntimeError):
            update.rollback(self.root, self.snapshot, self.backup, lambda _:True)
        self.assertEqual(update.current(self.root), second)


if __name__ == "__main__":
    unittest.main()
