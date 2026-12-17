"""Exercise the fixture gate offline without Pi or an Ollama server."""
from pathlib import Path
import json
import os
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent


def frame(task, seq, kind, **fields):
    event = dict(v=1, task_id=task, seq=seq, scope="shop", type=kind, **fields)
    return json.dumps(event, separators=(",", ":")).encode() + b"\n"


class GateTest(unittest.TestCase):
    def test_fixture_boundaries(self):
        proposal = frame("t1", 1, "tool_proposal", action="stock.read", sku="demo-1")
        read = proposal + frame("t1", 2, "text_delta", text="7") + frame(
            "t1", 3, "complete", status="succeeded")
        interrupted = read + frame("t2", 1, "text_delta", redacted=True)
        success = interrupted + frame("t2", 2, "complete", status="cancelled")
        cases = [
            ("valid", success, 0, 1),
            ("scope", proposal.replace(b"shop", b"personal"), 1, 0),
            ("sku", proposal.replace(b"demo-1", b"demo-2"), 1, 0),
            ("duplicate", proposal + success, 1, 1),
            ("oversized", b"x" * 513, 1, 0),
            ("late", success + proposal, 1, 1),
            ("missing acknowledgement", interrupted, 1, 1),
        ]
        with tempfile.TemporaryDirectory(dir=HERE, prefix="build-") as tmp:
            gate = Path(tmp) / ("gate.exe" if os.name == "nt" else "gate")
            subprocess.run(["rustc", "--edition=2024", "-Dwarnings", "gate.rs", "-o", gate],
                           cwd=HERE, check=True, timeout=60)
            for name, lines, status, count in cases:
                with self.subTest(name=name):
                    run = subprocess.run([gate], input=lines, capture_output=True, timeout=5)
                    self.assertEqual(run.returncode, status)
                    self.assertEqual(run.stdout.count(b"tool_result"), count)


if __name__ == "__main__":
    unittest.main()
