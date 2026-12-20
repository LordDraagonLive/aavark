"""Exercise the rebuilt worker without using live logins or sending provider traffic."""
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile


def main(worker):
    desktop=Path(__file__).resolve().parent
    local=Path(os.environ["LOCALAPPDATA"])
    with tempfile.TemporaryDirectory(prefix="aarvak-cloud-test-") as tmp:
        home=Path(tmp)
        agent=home/".pi/agent"
        agent.mkdir(parents=True)
        # Only synthetic account metadata. No usable login or provider traffic.
        (agent/"auth.json").write_text(json.dumps({"github-copilot":{"availableModelIds":["allowed"],"access":"discard"}}))
        (agent/"models-store.json").write_text(json.dumps({
            "openai-codex":{"models":[{"id":"gpt-5.6-sol"}]},
            "openai":{"models":[{"id":"api"}]},
            "github-copilot":{"models":[{"id":"allowed"},{"id":"excluded"}]}}))
        env=dict(USERPROFILE=tmp, SystemRoot=os.environ["SystemRoot"],TEMP=tmp,TMP=tmp,
                 AARVAK_ROOT=tmp,AARVAK_DESKTOP=str(desktop),
                 AARVAK_NODE=str(local/"Programs/Aarvak-Node/node-v26.15.0-win-x64/node.exe"),
                 AARVAK_PG=str(local/"Aarvak-P0-04/pgsql/bin"))
        repo=home/"repo"
        subprocess.run(["git","init","-q",str(repo)],check=True)
        env["AARVAK_DEVELOPMENT_CHECKOUT"]=str(repo)
        auth=dict(owner=secrets.token_hex(32),keys=secrets.token_hex(96))
        model=dict(name="gpt-5.6-sol",digest="pi:openai-codex")
        scope=dict(galaxy="personal",epoch=1)
        msg=dict(op="send",**scope,route="openai-codex",model=model,id=secrets.token_hex(16),text="hello")
        for first in (True,False):
            proc=subprocess.Popen([worker],env=env,cwd=tmp,text=True,encoding="utf8",stdin=-1,stdout=-1)
            import threading
            timer=threading.Timer(75,proc.kill)
            timer.start()
            def read(expected):
                frame=json.loads(proc.stdout.readline())
                assert frame["op"]==expected,frame["op"]
                return frame
            def send(frame):
                print(json.dumps(frame),file=proc.stdin,flush=True)
            try:
                send(auth)
                send(dict(op="select",galaxy="personal"))
                history=read("history")
                if first:
                    send(dict(op="choose",model=model,**scope))
                    result=read("models")
                    assert result["saved"]
                    assert result["catalog"]=={"openai-codex":["gpt-5.6-sol"],"github-copilot":["allowed"]}
                    for classification in ("internal","confidential","restricted"):
                        send(dict(msg,classification=classification))
                        read("denied")
                    send(dict(msg,classification="public"))
                    read("pending")
                    assert "Pi" in read("cloud_error")["message"]
                    history=read("history")
                assert history["selected"]==model
                assert len(history["rows"])==1 and history["rows"][0]["state"]=="failed"
                assert history["rows"][0]["model"]=="openai-codex / gpt-5.6-sol"
                send(dict(op="select",galaxy="helagen"))
                other=read("history")
                assert other["selected"]!=model and not other["rows"]
                send(dict(op="select",galaxy="development"))
                read("history")
                for i, fields in enumerate([
                    dict(action="projects"),
                    dict(action="tasks",projectId="d"*32),
                    dict(action="files",taskId="e"*32),
                    dict(action="projects")
                ]):
                    send(dict(op="library",kind="foundry",galaxy="development",
                              epoch=3,request=i+1,**fields))
                    frame=read("library")
                    assert frame["request"]==i+1
                    assert bool(frame["result"].get("error")) == (i in (1,2))
                proc.stdin.close()
                assert proc.wait(timeout=30)==0
            finally:
                timer.cancel()
                if proc.poll() is None:
                    proc.kill()
                    proc.wait()
        print("PASS cloud selection restart, Galaxy separation, classification missing credentials and scoped project/task failures")


if __name__=="__main__":
    main(Path(sys.argv[1]).resolve(strict=True))
