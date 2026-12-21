"""Disposable Foundry handover. No enrolled identity or real archive."""
import os
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile

parser=argparse.ArgumentParser()
mode=parser.add_mutually_exclusive_group()
mode.add_argument("--native",action="store_true")
mode.add_argument("--crate",action="store_true")
mode.add_argument("--dependency",action="store_true")
mode.add_argument("--history",action="store_true")
mode.add_argument("--recovery",action="store_true")
mode.add_argument("--rust-svelte-trial",action="store_true")
args=parser.parse_args()
native=args.native
here = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix="aarvak-handover-") as root:
    env = {k: v for k,v in os.environ.items() if k.upper() in {
        "USERPROFILE","PATH","SYSTEMROOT","COMSPEC","LOCALAPPDATA","APPDATA",
        "HOMEDRIVE","HOMEPATH","PROGRAMFILES","PROGRAMFILES(X86)","PROGRAMDATA",
        "PATHEXT","RUSTUP_HOME","CARGO_HOME","SYSTEMDRIVE","WINDIR"}}
    env.update(AARVAK_ROOT=root, AARVAK_DESKTOP=str(here),
               AARVAK_PG=str(Path(os.environ["LOCALAPPDATA"])/"Aarvak-P0-04/pgsql/bin"),
               AARVAK_NODE=shutil.which("node"), TEMP=root, TMP=root)
    test = ("foundry::tests::recoverable_task_run_persistence" if args.recovery else
            "foundry::tests::repair_history_persistence" if args.history else
            "foundry::tests::dependency_crate_repair_trial" if args.dependency else
            "foundry::tests::crate_repair_trial" if args.crate else
            "foundry::tests::native_repair_trial" if native else
            "foundry::tests::handover")
    result=subprocess.run(["cargo","test","--locked","--offline","--bin","aarvak-chat",test,
                    "--","--ignored","--nocapture"],cwd=here,env=env,timeout=480,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,check=False)
    print(result.stdout)
    result.check_returncode()
    if args.recovery:
        if "PASS recoverable task run persisted" not in result.stdout:
            raise RuntimeError("Missing recoverable task run evidence")
    elif args.history:
        if "PASS encrypted repair history" not in result.stdout:
            raise RuntimeError("Missing repair history evidence")
    elif args.dependency:
        if "PASS pinned dependency-backed repair" in result.stdout:
            pass
        elif "BLOCKED: Bernard's proposal was safely rejected or requested more evidence; full repair evidence was retained." in result.stdout:
            print("BLOCKED: no repaired crate passed; the attempt and full evidence were retained for review.")
        else:
            raise RuntimeError("Missing dependency-backed repair evidence")
    elif args.crate:
        if "PASS isolated Cargo repair" in result.stdout:
            pass
        elif "BLOCKED: Bernard's proposal was safely rejected; full repair evidence was retained." in result.stdout:
            print("BLOCKED: no repaired crate passed; the rejected attempt was recorded for review.")
        else:
            raise RuntimeError("Missing crate evidence")
    elif native:
        if 'PASS 66 native checks' not in result.stdout:
            raise RuntimeError('Missing native repair evidence')
    else:
        if 'PASS failed assertion denied' not in result.stdout:
            raise RuntimeError('Missing handover test evidence')
        # Export only the two validated fixture files for an isolated candidate build.
        out=here/"target"/("verified-"+Path(root).name)
        out.mkdir()
        for name in ("Foundry.svelte","foundry.check.json"):
            shutil.copyfile(Path(root)/name,out/name)
        print("Verified fixture:",out.name)
print("PASS isolated Foundry and cluster cleanup")

if args.rust_svelte_trial:
    trial = here / "trial-fixture" / "run.py"
    completed = subprocess.run([os.environ.get("PYTHON", "python"), str(trial)], cwd=here, text=True, check=False)
    completed.check_returncode()
