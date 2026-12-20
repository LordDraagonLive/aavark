"""GitHub retrieval with synthetic CLI responses and no network."""
import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import aarvak_fetch as f


class Fetch(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.rev = "d" * 40
        self.heads = [self.rev, self.rev]
        self.rules = [{"type": kind} for kind in ("pull_request", "deletion", "non_fast_forward")]
        self.repo = dict(id=7, full_name=f.REPO)
        local = f.PIN.read_bytes().replace(b"\r\n", b"\n")
        self.workflow = dict(type="file", path=f.WORKFLOW,
            sha=hashlib.sha1(f"blob {len(local)}\0".encode() + local).hexdigest())
        self.run = dict(id=8, path=f.WORKFLOW, event="push", status="completed",
                        actor=dict(login=f.REPO.split("/")[0]),
                        conclusion="success", head_sha=self.rev, head_branch="master",
                        repository=self.repo, head_repository=self.repo)
        self.item = dict(id=9, name="aarvak-windows-" + self.rev, expired=False,
            workflow_run=dict(id=8, head_sha=self.rev, head_branch="master",
                              repository_id=7, head_repository_id=7))
        self.pack()
        stub = patch.object(f, "request", side_effect=self.fake_cli)
        stub.start()
        self.addCleanup(stub.stop)

    def pack(self, extra=False, wrong=False):
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w") as z:
            z.writestr("aarvak.zip", b"candidate")
            z.writestr("aarvak.zip.sha256", "0"*64 if wrong else hashlib.sha256(b"candidate").hexdigest())
            if extra:
                z.writestr("../bad", "")
        self.data = buf.getvalue()
        self.item.update(size_in_bytes=len(self.data), digest="sha256:" + hashlib.sha256(self.data).hexdigest())

    def fake_cli(self, endpoint, output, limit):
        if endpoint == "rules/branches/master":
            value = self.rules
        elif endpoint == "git/ref/heads/master":
            value = {"object":{"sha":self.heads.pop(0)}}
        elif endpoint == "":
            value = self.repo
        elif endpoint.startswith("contents/"):
            value = self.workflow
        elif endpoint.startswith("actions/workflows/"):
            value = {"workflow_runs":[self.run]}
        elif endpoint == "actions/runs/8/artifacts":
            value = {"artifacts":[self.item]}
        else:
            self.assertEqual(endpoint, "actions/artifacts/9/zip")
            return f.copy_limited(io.BytesIO(self.data), output, limit)
        return f.copy_limited(io.BytesIO(json.dumps(value).encode()), output, limit)

    def reject(self):
        with self.assertRaises(RuntimeError):
            f.fetch(self.folder, self.rev)
        self.assertEqual(list(self.folder.iterdir()), [])

    def test_success(self):
        path, digest = f.fetch(self.folder, self.rev)
        self.assertEqual(path.read_bytes(), b"candidate")
        self.assertEqual(digest, hashlib.sha256(b"candidate").hexdigest())

    def test_sha256_git_repository(self):
        self.rev = "d" * 64
        self.heads = [self.rev, self.rev]
        self.run["head_sha"] = self.item["workflow_run"]["head_sha"] = self.rev
        self.item["name"] = "aarvak-windows-" + self.rev
        local = f.PIN.read_bytes().replace(b"\r\n", b"\n")
        self.workflow["sha"] = hashlib.sha256(f"blob {len(local)}\0".encode() + local).hexdigest()
        path, _ = f.fetch(self.folder, self.rev)
        self.assertEqual(path.read_bytes(), b"candidate")

    def test_moving_head(self):
        self.heads[-1] = "e"*40
        self.reject()

    def test_missing_master_protections(self):
        complete = self.rules
        for rule in complete:
            with self.subTest(missing=rule["type"]):
                self.rules = [row for row in complete if row != rule]
                self.reject()

    def test_invalid_rule_response(self):
        self.rules = {"message": "unavailable"}
        self.reject()

    def test_bad_workflow(self):
        self.workflow["sha"] = "0"*40
        self.reject()

    def test_failed_run(self):
        self.run["conclusion"] = "failure"
        self.reject()

    def test_other_publisher(self):
        self.run["actor"]["login"] = "someone-else"
        self.reject()

    def test_fork(self):
        self.item["workflow_run"]["head_repository_id"] = 3
        self.reject()

    def test_tampered_artifact(self):
        self.item["digest"] = "sha256:" + "a"*64
        self.reject()

    def test_bad_checksum(self):
        self.pack(wrong=True)
        self.reject()

    def test_extra_entry(self):
        self.pack(extra=True)
        self.reject()

    def test_limit(self):
        with self.assertRaises(RuntimeError):
            f.copy_limited(io.BytesIO(b"123"), io.BytesIO(), 2)


if __name__ == "__main__":
    unittest.main()
