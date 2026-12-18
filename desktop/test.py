"""Disposable native Windows test. No enrolled user, registry or production chat data."""
import json, os, secrets, shutil, subprocess, tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
auth = dict(owner=secrets.token_hex(32), keys=secrets.token_hex(96))
scope = dict(galaxy="personal", epoch=1)
marker = secrets.token_hex(14)
turn = dict(op="send", **scope, id=secrets.token_hex(16), text="Reply with the number 5 only.")
cancel = dict(turn, id=secrets.token_hex(16), text=marker)


def start():
    global child
    child = subprocess.Popen([here/"target/debug/aarvak-chat.exe"], stdin=-1, stdout=-1,
        text=True, encoding="utf8", env=dict(SystemRoot=os.environ["SystemRoot"],
        PATH=os.environ["SystemRoot"]+"/System32", COMSPEC=os.environ["COMSPEC"], USERPROFILE=folder, APPDATA=folder, TEMP=folder, TMP=folder, AARVAK_ROOT=folder, AARVAK_DESKTOP=str(here),
        AARVAK_NODE=shutil.which("node"), AARVAK_PG=str(Path(os.environ["LOCALAPPDATA"])/"Aarvak-P0-04/pgsql/bin")))
    send(auth)
    send(dict(op="select", galaxy="personal"))
    return read("history")["rows"]


def send(obj):
    print(json.dumps(obj), file=child.stdin, flush=True)


def read(op):
    data = json.loads(child.stdout.readline())
    assert data["op"] == op, data["op"]
    return data


def stop():
    child.stdin.close()
    assert child.wait(timeout=30) == 0


with tempfile.TemporaryDirectory(prefix="aarvak-chat-") as folder:
    try:
        assert start() == []
        send(dict(turn, epoch=0))
        read("denied")
        send(turn)
        read("pending")
        reply = ""
        while True:
            obj = json.loads(child.stdout.readline())
            if obj["op"] == "history":
                assert obj["rows"][0]["state"] == "complete", obj["rows"][0]["state"]
                assert reply and reply == obj["rows"][0]["reply"]
                break
            assert obj["op"] == "delta"
            reply += obj["text"]
        send(turn)
        assert len(read("history")["rows"]) == 1
        send(cancel)
        read("pending")
        send(dict(cancel, op="cancel"))
        assert read("history")["rows"][-1]["state"] == "cancelled"
        for g in ["helagen","osusala","development"]:
            send(dict(op="select", galaxy=g))
            assert read("history")["rows"] == []
        send(turn)
        read("denied")
        stop()
        for path in Path(folder).rglob("*"):
            if path.is_file():
                assert marker.encode() not in path.read_bytes()
        restored = start()
        assert len(restored)==2 and restored[0]["reply"]==reply and restored[1]["text"]==marker
        send(dict(cancel,id=secrets.token_hex(16)))
        read("pending")
        stop()
        assert start()[-1]["state"] == "interrupted"
        print("PASS native model, Pi deltas, duplicate, isolation, stale, cancel, ciphertext marker, restart, disconnect")
    finally:
        if child.poll() is None:
            stop()
