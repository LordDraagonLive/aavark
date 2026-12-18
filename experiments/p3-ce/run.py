"""Disposable readback rehearsal. Never pass a real URL, flow or credential."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import http.client
import json
import os
import secrets
import subprocess
import tempfile
import time

import instance
from client import Client, request, identifier

HERE = Path(__file__).resolve().parent
GATE = HERE.parent/"p3-connectors/target/debug/ce_gate.exe"


def wait_ready():
    for _ in range(90):
        try:
            request("flags")
            return
        except (OSError, RuntimeError, http.client.HTTPException):
            time.sleep(1)
    raise TimeoutError("CE readiness")


def readback(ce, event, baseline):
    for _ in range(60):
        rows = [r for r in ce.runs() if r["id"] not in baseline]
        if len(rows)>1:
            raise RuntimeError("ambiguous runs")
        if rows and rows[0]["status"]=="SUCCEEDED":
            proof=ce.run(rows[0]["id"])
            assert proof["status"]=="SUCCEEDED" and proof["id"]==rows[0]["id"]
            trigger=proof["steps"]["trigger"]["output"]["body"]
            assert trigger==dict(occurrence=event["occurrence"],argument=event["argument"])
            return dict(project=proof["projectId"],flow=proof["flowId"],version=proof["flowVersionId"],
                        run=identifier(proof["id"]),input=trigger["occurrence"],
                        output=proof["steps"]["step_1"]["output"]["receipt"])
        time.sleep(1)
    raise TimeoutError("unknown outcome, no resubmission")


def exercise(ce, root):
    registration=dict(project=ce.project,flow=ce.flow,version=ce.version)
    event=dict(workflow=ce.flow,galaxy="development",trigger_owner="aarvak",
               occurrence=secrets.token_hex(16),argument="synthetic")
    baseline={r["id"] for r in ce.runs()}
    assert len(baseline)<10

    def gate(value=event, revoke=False, evidence=None):
        frame=dict(registration=registration,event=value,revoke=revoke,evidence=evidence)
        result=subprocess.run([GATE],cwd=root,input=json.dumps(frame),text=True,capture_output=True,
            env={"SystemRoot":os.environ["SystemRoot"]},timeout=10,check=True)
        return result.stdout.strip()

    for change in [dict(galaxy="personal"),dict(trigger_owner="ce"),dict(workflow="unrelated")]:
        assert gate(dict(event,**change))=="denied"
    assert gate(revoke=True)=="denied"
    assert not list(Path(root).glob("*.intent"))
    print("PASS wrong scope, competing trigger owner and pre-dispatch revocation denied",flush=True)

    # A claim without a webhook response remains uncertain even when CE never saw it.
    uncertain=dict(event,occurrence=secrets.token_hex(16))
    assert gate(uncertain)=="dispatch"
    assert gate(uncertain)=="reconcile"

    def submit(_):
        active=ce.api("flows/"+ce.flow+ce.query)
        if active["status"]!="ENABLED" or active["publishedVersionId"]!=ce.version:
            raise RuntimeError("flow is disabled or changed")
        decision=gate()
        if decision=="dispatch":
            # Deliberately discard the webhook acknowledgement, persisting no receipt.
            request("webhooks/"+ce.flow,dict(occurrence=event["occurrence"],argument=event["argument"]))
        return decision

    with ThreadPoolExecutor(max_workers=2) as pool:
        outcomes=sorted(pool.map(submit,range(2)))
    assert outcomes==["dispatch","reconcile"]
    proof=readback(ce,event,baseline)
    assert gate(dict(event,argument="changed"))=="conflict"
    assert gate(evidence=dict(proof,output="mismatch"))=="unverified"
    assert gate(evidence=dict(proof,version="other"))=="unverified"
    assert gate()=="reconcile"
    print("PASS concurrent duplicate, changed argument, wrong output and revision",flush=True)

    # CE completed, but the local process has not committed a verified result.
    instance.docker("restart","--time","25",instance.owned()[1])
    assert gate()=="reconcile"
    assert gate(uncertain)=="reconcile"
    wait_ready()
    recovered=readback(ce,event,baseline)
    assert recovered==proof
    assert gate(revoke=True,evidence=recovered)=="denied"
    assert gate(evidence=recovered)=="verified"
    assert gate(evidence=dict(recovered,run="second-run"))=="conflict"
    assert gate()=="verified" and gate(revoke=True)=="denied"
    assert len(list(Path(root).glob("*.receipt")))==1
    assert len(ce.runs())==len(baseline)+1
    print("PASS restart, same independent run readback, one CE run and one local receipt",flush=True)


if __name__=="__main__":
    if not __debug__:
        raise RuntimeError("Checks require Python assertions")
    if not GATE.is_file():
        raise RuntimeError("Build the Rust gate first")
    # Keep Debian alive through the restart. Only this child owns the keepalive pipe.
    with subprocess.Popen(["wsl.exe","-d","Debian","--exec","cat"],
                          stdin=subprocess.PIPE,stdout=subprocess.DEVNULL) as keepalive:
        instance.start()
        try:
            instance.owned()
            wait_ready()
            client=Client()
            client.register()
            with tempfile.TemporaryDirectory(prefix="aarvak-ce-") as directory:
                exercise(client,directory)
            disabled=client.operation("CHANGE_STATUS",dict(status="DISABLED"))
            assert disabled["status"]=="DISABLED"
            print("Flow disabled")
        finally:
            instance.stop()
            keepalive.stdin.close()
