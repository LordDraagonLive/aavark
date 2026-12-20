"""Run the disposable Rust/Svelte trial verifier without live services."""
import os
import shutil
import subprocess
import tempfile
from pathlib import Path


HERE = Path(__file__).resolve().parent
DESKTOP = HERE.parent


def run(command, cwd):
    return subprocess.run(command, cwd=cwd, text=True, capture_output=True, check=False)


with tempfile.TemporaryDirectory(prefix="aarvak-rust-svelte-trial-") as temp:
    root = Path(temp)
    rust = root / "user.rs"
    svelte = root / "UserPreview.svelte"
    shutil.copyfile(HERE / "user.rs", rust)
    shutil.copyfile(HERE / "UserPreview.svelte", svelte)

    baseline = run(["rustc", "--test", "user.rs", "-o", "user-tests.exe"], root)
    if baseline.returncode != 0:
        raise RuntimeError("baseline Rust fixture did not compile: " + baseline.stderr)
    baseline_test = run([str(root / "user-tests.exe")], root)
    if baseline_test.returncode == 0:
        raise RuntimeError("baseline regression did not fail")
    print("FAIL baseline Rust check reproduced")

    rust.write_text(rust.read_text().replace("value.to_owned()", "value.trim().to_owned()"), encoding="utf-8")
    svelte.write_text(svelte.read_text().replace("$: displayName = name;", "$: displayName = name.trim();"), encoding="utf-8")

    repaired = run(["rustc", "--test", "user.rs", "-o", "user-tests.exe"], root)
    if repaired.returncode != 0:
        raise RuntimeError("repaired Rust fixture did not compile: " + repaired.stderr)
    passed = run([str(root / "user-tests.exe")], root)
    if passed.returncode != 0:
        raise RuntimeError("repaired Rust check failed: " + passed.stdout + passed.stderr)
    node = shutil.which("node")
    if not node:
        raise RuntimeError("node verifier unavailable")
    compiler = (DESKTOP.parent.parent / "Aarvak" / "desktop" / "node_modules" / "svelte" / "compiler" / "index.js").as_uri()
    compile_script = f"import fs from 'node:fs'; import compilerModule from '{compiler}'; compilerModule.compile(fs.readFileSync(process.argv[1], 'utf8'), {{ filename: process.argv[1], generate: 'client' }});"
    svelte_result = run([node, "--input-type=module", "-e", compile_script, str(svelte)], DESKTOP)
    if svelte_result.returncode != 0:
        raise RuntimeError("Svelte verification failed: " + svelte_result.stderr)
    print("PASS independent Rust test and Svelte compilation")

print("PASS disposable Rust/Svelte trial cleanup")
