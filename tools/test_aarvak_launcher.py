"""No account access. Two synthetic owners in a temporary profile."""
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch
import aarvak_launcher as app


class Launcher(unittest.TestCase):
    def setUp(self):
        tmp=tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        base=Path(tmp.name)
        self.root=base/"slots"
        self.root.mkdir()
        self.chat=base/"chat"
        self.legacy=base/"legacy"
        for rel in [app.APP,app.WORKER,"desktop/target/adapter.mjs"]:
            file=self.legacy/rel
            file.parent.mkdir(exist_ok=True,parents=True)
            file.write_bytes(b"before-SQL-after")
        for letter in "ab":
            owner=self.chat/(letter*64)
            pg=owner/"pg18"
            (pg/"global").mkdir(parents=True)
            (pg/"global/pg_control").write_bytes(b"control")
            (pg/"PG_VERSION").write_bytes(b"18")
            (owner/"chat.lock").touch()
        (self.chat/"desktop.lock").touch()
        self.rev="c"*40
        self.schema="SQL"
        self.ready=True
        self.head=self.enterContext(patch.object(app.source,"head",side_effect=lambda:self.rev))
        self.fetch=self.enterContext(patch.object(app.source,"fetch",side_effect=self.download))
        self.enterContext(patch.object(app,"protect"))

    def download(self,folder,revision):
        archive=folder/"fixture.zip"
        with zipfile.ZipFile(archive,"w") as z:
            for name in app.slots.REQUIRED:
                value="content"
                if name=="release.json":
                    value=app.json.dumps(dict(branch="master",revision=revision))
                if name==app.WORKER:
                    value="worker-"+self.schema
                if name==app.slots.SCHEMA:
                    value=self.schema
                z.writestr(name,value)
        return archive,app.slots._file_hash(archive)

    def step(self,revert=False):
        return app.transition(self.root,self.chat,lambda _:self.ready,revert=revert,legacy=self.legacy)

    def test_automatic_once_and_offline_rollback(self):
        old=self.step()
        self.assertEqual(old,self.step())
        self.assertEqual(self.fetch.call_count,1)
        self.rev="d"*40
        new=self.step()
        self.assertNotEqual(old,new)
        record=self.chat/("a"*64)/"pg18/record"
        record.write_bytes(b"new data")
        self.assertEqual(old,self.step(True))
        self.assertEqual(old,self.step())
        self.assertEqual(self.fetch.call_count,2)
        self.assertEqual(record.read_bytes(),b"new data")
        self.assertEqual(len(list(self.root.glob("backup-*/verified.sha256"))),3)

    def test_initial_rollback_and_schema(self):
        self.schema="unknown"
        with self.assertRaises(RuntimeError):
            self.step()
        self.assertIsNone(app.active(self.root))
        self.schema="SQL"
        self.step()
        self.assertIsNone(self.step(True))
        self.assertIsNone(app.active(self.root))

    def test_failed_health_and_moved_head(self):
        self.ready=False
        with self.assertRaises(RuntimeError):
            self.step()
        self.ready=True
        self.head.side_effect=[self.rev,"a"*40]
        with self.assertRaises(RuntimeError):
            self.step()
        self.assertIsNone(app.active(self.root))

    def test_database_busy_and_exclusive_lock(self):
        with app.offline(self.chat):
            with self.assertRaises(OSError):
                self.step()
        (self.chat/("a"*64)/"pg18/postmaster.pid").touch()
        with self.assertRaises(RuntimeError):
            self.step()

    def test_missing_owner_data(self):
        (self.chat/("b"*64)/"pg18/global/pg_control").unlink()
        with self.assertRaises(RuntimeError):
            self.step()
        self.assertIsNone(app.active(self.root))


if __name__=="__main__":
    unittest.main()
