"""Local synthetic chat harness. No permanent users, stores or live integrations."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
import argparse
import http.client
import json
import os
from pathlib import Path
from queue import Queue
import secrets
import shutil
import socket
import subprocess
import tempfile
import time
from threading import Thread

HERE = Path(__file__).resolve().parent
spec = spec_from_file_location("p004", HERE.parent / "p0-04/run.py")
db = module_from_spec(spec)
spec.loader.exec_module(db)
expect = db.require


@contextmanager
def serving(env):
    proc = subprocess.Popen([HERE / "target/debug/p1-chat.exe"], cwd=HERE, env=env,
                            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE)
    port = None
    try:
        lines = Queue(maxsize=1)
        Thread(target=lambda: lines.put(proc.stdout.readline(10)), daemon=True).start()
        port = int(lines.get(timeout=15))
        if not 0 < port < 65536:
            raise RuntimeError("Unexpected server port")
        yield port, proc.stdout
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=10)
        proc.stdout.close()
        if port:
            with socket.socket() as sock:
                sock.settimeout(1)
                if sock.connect_ex(("127.0.0.1", port)) == 0:
                    raise RuntimeError("Fixture listener remains open")


def call(port, token, payload, expected=200):
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=8)
    try:
        headers = {"Content-Type": "application/json"}
        if token:
            headers["Authorization"] = "Bearer " + token
        conn.request("POST", "/chat", json.dumps(payload), headers)
        response = conn.getresponse()
        if isinstance(expected, tuple):
            if response.status not in expected:
                raise RuntimeError(f"Unexpected HTTP status {response.status}")
        else:
            expect(response.status, expected)
        raw = response.read(524289)
        if len(raw) > 524288:
            raise RuntimeError("Response over limit")
        if response.status == 200:
            return json.loads(raw)
        if b"Studio only" in raw or b"Garden only" in raw:
            raise RuntimeError("Denial disclosed a message")
    finally:
        conn.close()


def browser(port, token, stage):
    data = json.dumps(dict(port=port, token=token, stage=stage)).encode()
    subprocess.run(["node", "browser.mjs"], cwd=HERE, check=True, input=data,
                   timeout=640 if stage == "preview" else 50)


def revoke_while_visible(port, token, sql):
    with subprocess.Popen(["node", "browser.mjs"], cwd=HERE, stdout=subprocess.PIPE,
                          stdin=subprocess.PIPE) as proc:
        try:
            proc.stdin.write(json.dumps(dict(port=port, token=token, stage="live")).encode())
            proc.stdin.close()
            ready = Queue(maxsize=1)
            Thread(target=lambda: ready.put(proc.stdout.readline(40)), daemon=True).start()
            expect(ready.get(timeout=20).strip(), b"VISIBLE")
            sql("UPDATE devices SET active=false WHERE device='one'", reader=False)
            expect(proc.wait(timeout=20), 0)
            print("PASS live revocation clears visible messages and draft")
        finally:
            if proc.poll() is None:
                proc.kill()


def exercise_tasks(port, output, sql, first, second, garden, studio):
    def request(token, scope, name, action, status=200, **options):
        payload = dict(op="task", task=name, action=action, argument="sample", after=0, **scope)
        payload.update(options)
        return call(port, token, payload, status)

    def approve(token, scope, name):
        plan = request(token, scope, name, "plan")
        expect(plan["model"], "offline-v1")
        proof = plan["digest"]
        expect(request(token, scope, name, "approve", digest=proof)["state"], "approved")
        return proof

    def wait_for(token, scope, name, condition):
        end = time.monotonic() + 18
        while time.monotonic() < end:
            job = request(token, scope, name, "events")
            if condition(job):
                return job
            if job["state"] != "running":
                raise RuntimeError("Unexpected worker outcome " + job["state"])
            time.sleep(.05)
        raise RuntimeError("Pi stream timed out")

    stale = approve(first, garden, "stale")
    request(first, garden, "stale", "dispatch", 409, argument="alternate", digest=stale)
    request(first, garden, "stale", "dispatch", 409, digest="old")
    request(first, garden, "stale", "complete", 403)
    sql("UPDATE jobs SET valid_until=now() WHERE galaxy='garden' AND thread='notes' "
        "AND device='one' AND task='stale'", reader=False)
    request(first, garden, "stale", "dispatch", 409, digest=stale)
    request(first, garden, "stale", "cancel")
    suspended = approve(second, studio, "suspended")
    sql("UPDATE membership SET enabled=false WHERE device='two' AND galaxy='studio'", reader=False)
    request(second, studio, "suspended", "dispatch", 403, digest=suspended)
    sql("UPDATE membership SET enabled=true WHERE device='two' AND galaxy='studio'", reader=False)
    request(second, studio, "suspended", "dispatch", 409, digest=suspended)
    request(second, studio, "suspended", "cancel")
    print("PASS changed arguments, stale digest, expiry, forged worker event and revoked dispatch denied")

    attempts = [(first, garden, approve(first,garden,"race")),
                (second, studio, approve(second,studio,"race"))]
    sql("UPDATE fixture_models SET model='unavailable' WHERE scope='global'", reader=False)
    request(first, garden, "fallback", "plan", 403)

    def compete(attempt):
        token, scope, proof = attempt
        return request(token, scope, "race", "dispatch", (200,429), digest=proof)

    with ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(compete, attempts))
    expect(sum(bool(result) for result in results), 1)
    winner = next(i for i,r in enumerate(results) if r)
    token, scope, proof = attempts[winner]
    expect(results[winner]["launch"], True)
    expect(sql("SELECT reserved FROM budget WHERE scope='global'",reader=False),"60")
    request(token, scope, "race", "dispatch", 409, digest=proof)
    first_chunk = wait_for(token,scope,"race",lambda job:len(job["events"]) == 4)
    expect(first_chunk["events"][-1]["text"],"Local ")
    expect(first_chunk["model"],"offline-v1")
    complete = wait_for(token,scope,"race",lambda job:job["state"]=="succeeded")
    tail = request(token,scope,"race","events",after=4)
    expect([event["seq"] for event in tail["events"]],[5,6])
    expect(tail["events"][0]["text"],"reply.")
    expect(complete["receipt"],dict(execution="succeeded",verification="verified",units=10,model="offline-v1"))
    print("PASS one reservation, pinned scripted Pi deltas, ordered reconnect and verified receipt")
    loser, other, other_proof = attempts[1-winner]
    request(loser,other,"race","dispatch",digest=other_proof)
    wait_for(loser,other,"race",lambda job:len(job["events"]) == 4)
    expect(request(loser,other,"race","cancel")["receipt"]["execution"],"cancelled")
    stopped = Queue(maxsize=1)
    Thread(target=lambda: stopped.put(output.readline(64)), daemon=True).start()
    expect(stopped.get(timeout=12).strip(), b"ABORTED_AND_REAPED")
    closed = request(loser,other,"race","events")
    expect([event["type"] for event in closed["events"]][-2:],["text_delta","cancelled"])
    expect(sql("SELECT reserved,spent FROM budget WHERE scope='global'",reader=False),"0|10")
    sql("UPDATE fixture_models SET model='offline-v1' WHERE scope='global'",reader=False)
    approve(first,garden,"pending-restore")
    print("PASS Pi aborted, child exited and was reaped, no second delta, reservation reconciled")
    return token,scope,proof,complete


def recover(dump, sql, source):
    """Check a stopped, isolated target before any application can connect."""
    def snapshot(query):
        rows = []
        for galaxy, thread in (("studio","drafts"), ("garden","notes")):
            for table, order in (("turns","seq"),("jobs","device,task")):
                rows.append(query(f"SELECT count(*),encode(sha256(convert_to(jsonb_agg(t ORDER BY {order})::text,'UTF8')),'hex') "
                                  f"FROM {table} t WHERE galaxy='{galaxy}' AND thread='{thread}'",
                                  reader=False))
        return rows

    before = snapshot(sql)
    archive = source / "chat.dump"
    dump(archive)
    digest = sha256(archive.read_bytes()).digest()
    start = time.monotonic()

    def restore(checked, connection, query):
        expect(sha256(archive.read_bytes()).digest(), digest)
        query("CREATE ROLE chat_client NOLOGIN", reader=False)
        checked("pg_restore", *connection, "--single-transaction", archive)
        expect(snapshot(query), before)
        # New isolated cluster, no listener for the app and no worker. Quarantine
        # both fixture scopes before testing any replay against the restored DB.
        query("BEGIN; UPDATE devices SET active=false WHERE device IN ('one','two'); "
              "UPDATE jobs SET state='paused' WHERE galaxy IN ('studio','garden') "
              "AND state IN ('pending','approved','running'); COMMIT", reader=False)

    with db.cluster(recovery=restore) as (query, restart):
        restart()
        expect(query("SELECT count(*) FROM devices WHERE device IN ('one','two') AND active",reader=False),"0")
        expect(query("SELECT state FROM jobs WHERE galaxy='garden' AND thread='notes' "
                     "AND device='one' AND task='pending-restore'",reader=False),"paused")
        expect(query("SELECT count(*) FROM jobs WHERE galaxy IN ('garden','studio') "
                     "AND state IN ('running','approved')",reader=False),"0")
    expect(snapshot(sql),before)
    print("PASS restored isolated chat and task digests, disabled sessions and paused jobs after restart",
          round(time.monotonic()-start,2),"s including teardown")


def main(preview, work):
    subprocess.run(["node", "build.mjs"], cwd=HERE, check=True, timeout=30)
    subprocess.run(["cargo", "build", "--locked", "--offline", "--jobs", "4"],
                   cwd=HERE, check=True, timeout=300)
    env = {k: os.environ[k] for k in ("SystemRoot", "TEMP", "PATH")}
    env.update(FIXTURE_PI_DIR=str(work), FIXTURE_NODE=shutil.which("node"))
    env["FIXTURE_PASSWORD"] = secrets.token_hex(24)
    first, second = secrets.token_hex(32), secrets.token_hex(32)
    backup = {}

    def setup(checked, connection, sql):
        env["FIXTURE_PORT"] = str(connection[connection.index("-p") + 1])
        backup["dump"] = lambda path: checked("pg_dump", *connection, "-Fc", "-f", path)
        sql("CREATE ROLE chat_client LOGIN PASSWORD '" + env["FIXTURE_PASSWORD"] + "'", reader=False)
        checked("psql", "-X", "-v", "ON_ERROR_STOP=1", *connection, "-f", HERE / "schema.sql")
        checked("psql", "-X", "-v", "ON_ERROR_STOP=1", *connection, "-f", HERE / "tasks.sql")
        for device, token in (("one", first), ("two", second)):
            hashed = sha256(token.encode()).hexdigest()
            sql("INSERT INTO devices(token_hash,device,selected) "
                f"VALUES(decode('{hashed}','hex'),'{device}','studio')", reader=False)
        sql("INSERT INTO membership(device,galaxy) VALUES "
            "('one','studio'),('one','garden'),('two','studio')", reader=False)

    with db.cluster(recovery=setup) as (sql, restart):
        with serving(env) as (port, output):
            if preview:
                browser(port, first, "preview")
                return
            sql("SET ROLE chat_client; SELECT body FROM turns WHERE galaxy='studio' AND thread='drafts'",
                error="42501", reader=False)
            opening = {"op": "open"}
            call(port, None, opening, 401)
            call(port, secrets.token_hex(32), opening, 401)
            expect(call(port, second, opening)["choices"], ["studio"])
            browser(port, first, "before")
            garden = dict(galaxy="garden", thread="notes", revision=2)
            studio = dict(galaxy="studio", thread="drafts", revision=1)
            page = dict(op="page", after=0)
            call(port, first, {**page, **garden, "thread": "drafts"}, 403)
            call(port, first, {**page, **studio}, 409)
            call(port, second, {"op":"switch","galaxy":"garden","revision":1}, 403)
            call(port, second, {**page, **garden, "revision":1}, 403)
            send = dict(op="send", retry="once", body="Same occurrence", **studio)
            call(port, second, {**send, "body":" "}, 422)
            call(port, second, {**send, "body":"x"*2049}, 422)
            call(port, second, {**send, "body":"x"*9000}, 413)
            with ThreadPoolExecutor(max_workers=2) as pool:
                replies = list(pool.map(lambda _: call(port, second, send), range(2)))
            expect(replies, [{"seq":2},{"seq":2}])
            call(port, second, {**send, "body":"changed"}, 409)
            print("PASS role restrictions, authentication, foreign and stale scope, limits and racing retry")
            token, scope, proof, complete = exercise_tasks(port, output, sql, first, second, garden, studio)
        with tempfile.TemporaryDirectory(dir=db.BASE,prefix="p1-chat-") as temp:
            recover(backup["dump"], sql, Path(temp))
        restart()
        with serving(env) as (port, _):
            query = dict(op="task", task="race", action="events", argument="sample", after=0, **scope)
            expect(call(port,token,query),complete)
            call(port,token,{**query,"action":"dispatch","digest":proof},409)
            print("PASS receipt persisted, repeated dispatch after restart rejected")
            expect(call(port, second, send), {"seq":2})
            expect(call(port, second, {**page, **studio, "after":1})["turns"],
                   [{"seq":2,"body":"Same occurrence"}])
            browser(port, first, "after")
            call(port, first, {**page, **studio}, 409)
            sql("UPDATE membership SET enabled=false WHERE device='two' AND galaxy='studio'", reader=False)
            call(port, second, {**page, **studio}, 403)
            call(port, second, send, 403)
            revoke_while_visible(port, first, sql)
            call(port, first, {**page, **studio, "revision":3}, 401)
            browser(port, first, "revoked")
            for galaxy, thread, count in (("studio","drafts",2),("garden","notes",1)):
                expect(sql(f"SELECT count(*) FROM turns WHERE galaxy='{galaxy}' AND thread='{thread}'",
                           reader=False), str(count))
            print("PASS cursor resume, switch-back stale revision, grant and device revocation, exact counts")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--preview", action="store_true", help="open a disposable Edge preview for up to 10 minutes")
    pi = HERE.parent / "p0-02/pi"
    for name in ("pi-agent-core", "pi-ai"):
        path = pi / "node_modules/@earendil-works" / name / "package.json"
        expect(json.loads(path.read_text(encoding="utf-8"))["version"], "1.10.0")
    with tempfile.TemporaryDirectory(dir=pi, prefix="build-") as folder:
        work = Path(folder)
        shutil.copyfile(HERE / "worker.ts", work / "worker.ts")
        subprocess.run([shutil.which("tsc.cmd"),"worker.ts","--strict","--target","es2022",
                        "--module","nodenext","--types","node","--skipLibCheck"], cwd=work,
                       timeout=60,check=True)
        main(parser.parse_args().preview, work)
    print("PASS disposable storage and listeners removed")
