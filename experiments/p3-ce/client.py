"""Test-only CE 0.95.0 local UI protocol. No redirects or external destinations."""
import http.client
import json
import re
import secrets
import time


def request(path, data=None, token=None):
    headers = {"Content-Type": "application/json"}
    if token:
        headers["Authorization"] = "Bearer " + token
    conn = http.client.HTTPConnection("127.0.0.1", 18716, timeout=30)
    try:
        conn.request("GET" if data is None else "POST", "/api/v1/"+path,
                     None if data is None else json.dumps(data), headers)
        response = conn.getresponse()
        raw = response.read(2_000_001)
        if len(raw)>2_000_000:
            raise ValueError("response size")
        if not 200 <= response.status < 300:
            raise RuntimeError(path.split('/')[0], response.status)
        return json.loads(raw) if raw else None
    finally:
        conn.close()


def identifier(value):
    if not isinstance(value,str) or not re.fullmatch("[A-Za-z0-9_-]{6,100}",value):
        raise ValueError("bad identifier")
    return value


class Client:
    def __init__(self):
        user=request("authentication/sign-up",dict(email=secrets.token_hex(10)+"@example.invalid",
            password=secrets.token_urlsafe(25)+"!a7Z",firstName="Local",lastName="Fixture",
            trackEvents=False,newsLetter=False))
        self.token=user["token"]
        self.project=identifier(user["projectId"])
        self.query="?projectId="+self.project

    def api(self,path,data=None):
        return request(path,data,self.token)

    def operation(self,kind,payload):
        return self.api("flows/"+self.flow+self.query,dict(type=kind,request=payload))

    def register(self):
        result=self.api("flows"+self.query,dict(displayName="Synthetic receipt",projectId=self.project))
        self.flow=identifier(result["id"])
        trigger=dict(type="PIECE_TRIGGER",name="trigger",valid=True,displayName="Synthetic occurrence",
            settings=dict(pieceName="@activepieces/piece-webhook",pieceVersion="0.3.1",
                triggerName="catch_webhook",input={"authType":"none"},propertySettings={}))
        action=dict(type="CODE",name="step_1",valid=True,skip=False,displayName="Return receipt",
            settings=dict(input={"occurrence":"{{trigger.output.body.occurrence}}"},
                sourceCode=dict(packageJson="{}",code="export const code = async (inputs) => ({receipt: inputs.occurrence});")))
        # A fresh CE instance can answer /flags before its piece catalog is ready.
        # Retry only the idempotent draft update on 404, never the live webhook.
        for attempt in range(31):
            try:
                self.operation("UPDATE_TRIGGER",trigger)
                break
            except RuntimeError as error:
                if error.args!=("flows",404) or attempt==30:
                    raise
                if attempt==0:
                    print("Waiting for webhook piece metadata",flush=True)
                time.sleep(3)
        result=self.operation("ADD_ACTION",dict(parentStep="trigger",action=action))
        if not result["version"]["valid"]:
            raise ValueError("invalid draft")
        result=self.operation("LOCK_AND_PUBLISH",{})
        self.version=identifier(result["publishedVersionId"])
        if result["status"]!="ENABLED":
            raise ValueError("not enabled")

    def runs(self):
        return self.api("flow-runs"+self.query+"&limit=20")["data"]

    def run(self,run_id):
        return self.api("flow-runs/"+identifier(run_id)+self.query)
