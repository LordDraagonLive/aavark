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
        # Deliberately omit COMSPEC and PATH to exercise native bootstrap.
        TEMP=folder, TMP=folder, AARVAK_ROOT=folder, AARVAK_DESKTOP=str(here),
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


def library(action,kind="memory",**fields):
    send(dict(op="library",**scope,request=1,kind=kind,action=action,**fields))
    return read("library")["result"]


def memory_checks():
    key=secrets.token_hex(16)
    edit=dict(id=key,version=0,text=marker)
    assert library("save",**edit)["version"]==1
    assert library("save",**edit)["version"]==1
    newer=dict(id=key,version=1,text="Updated "+marker)
    assert library("save",**newer)["version"]==2
    assert "error" in library("save",**dict(newer,text="stale"))
    assert [v["text"] for v in library("versions",id=key)["items"]]==[newer["text"],marker]
    assert len(library("list",query="updated")["items"])==1
    item=dict(conversation="demo",message="first",title="Example",role="user",text=marker)
    assert "error" in library("import","archive",items=[item,dict(item,role="tool")])
    assert not library("list","archive")["items"]
    assert library("import","archive",items=[item,item])==dict(added=1,duplicates=1)
    source=library("list","archive")["items"][0]
    assert library("save",id=secrets.token_hex(16),version=0,text="Selected",origin=source["id"])["saved"]
    assert library("list",query="Selected")["items"][0]["origin"]==source["id"]
    return key,source["id"]


def stop():
    child.stdin.close()
    assert child.wait(timeout=30) == 0


def verify_policy():
    # Connect only to this disposable cluster as the same limited runtime role.
    cluster = Path(folder)/auth["owner"]/"pg18"
    port = (cluster/"postmaster.pid").read_text().splitlines()[3]
    assert port.isdigit()
    psql = Path(os.environ["LOCALAPPDATA"])/"Aarvak-P0-04/pgsql/bin/psql.exe"
    def probe(query):
        return subprocess.run([psql,"-X","-w","-Atq","-v","ON_ERROR_STOP=1","-h","127.0.0.1",
            "-p",port,"-U","aarvak_chat","-d","postgres"],input=query,capture_output=True,
            text=True,timeout=10,env=dict(SystemRoot=os.environ["SystemRoot"],PGPASSWORD=auth["keys"][128:]))
    setup = f"BEGIN; SET LOCAL aarvak.owner='{auth['owner']}'; SET LOCAL aarvak.galaxy='personal';"
    count = "SELECT count(*) FROM turns;"
    result = probe(count + setup + count + "SET LOCAL aarvak.galaxy='helagen';" + count +
        "SET LOCAL aarvak.galaxy='personal'; SET LOCAL aarvak.owner='other';" + count + "ROLLBACK;" + count)
    assert result.returncode == 0 and result.stdout.split()==["0","1","0","0","0"]
    denied = probe(setup + """INSERT INTO turns(owner,galaxy,id,prompt,model,state)
        SELECT owner,'helagen',id,prompt,model,'pending' FROM turns; ROLLBACK;""")
    assert denied.returncode != 0 and "row-level security" in denied.stderr
    print("PASS unscoped, allowed, foreign Galaxy, foreign owner, reset, denied cross-Galaxy insert")


with tempfile.TemporaryDirectory(prefix="aarvak-chat-") as folder:
    try:
        assert start() == []
        key,source=memory_checks()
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
        verify_policy()
        send(cancel)
        read("pending")
        send(dict(cancel, op="cancel"))
        assert read("history")["rows"][-1]["state"] == "cancelled"
        for g in ["helagen","osusala","development"]:
            send(dict(op="select", galaxy=g))
            assert read("history")["rows"] == []
        send(turn)
        read("denied")
        send(dict(op="library",action="list",kind="memory",**scope))
        read("denied")
        scope.update(galaxy="development",epoch=4)
        assert not library("list")["items"]
        assert not library("versions",id=key)["items"]
        assert not library("list","archive")["items"]
        assert "error" in library("save",id=secrets.token_hex(16),version=0,text="x",origin=source)
        scope.update(galaxy="personal",epoch=1)
        stop()
        for path in Path(folder).rglob("*"):
            if path.is_file():
                assert marker.encode() not in path.read_bytes()
        restored = start()
        assert len(library("versions",id=key)["items"])==2
        assert library("list","archive")["items"][0]["text"]==marker
        print("PASS encrypted memories, history, search, stale edits, atomic import, duplicates, promotion, isolation and restart")
        assert len(restored)==2 and restored[0]["reply"]==reply and restored[1]["text"]==marker
        send(dict(cancel,id=secrets.token_hex(16)))
        read("pending")
        stop()
        assert start()[-1]["state"] == "interrupted"
        print("PASS native model, Pi deltas, duplicate, isolation, stale, cancel, ciphertext marker, restart, disconnect")
    finally:
        if child.poll() is None:
            stop()
