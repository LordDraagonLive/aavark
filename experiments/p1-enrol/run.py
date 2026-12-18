"""Disposable process and PostgreSQL restart checks. Never reads a Windows identity."""
from importlib.util import module_from_spec, spec_from_file_location
import os
from pathlib import Path
import secrets
import subprocess

HERE = Path(__file__).resolve().parent
spec = spec_from_file_location("p004", HERE.parent / "p0-04/run.py")
db = module_from_spec(spec)
spec.loader.exec_module(db)


def main():
    subprocess.run(["cargo", "build", "--locked", "--offline"], cwd=HERE, check=True, timeout=240)
    env = {k: os.environ[k] for k in ("SystemRoot", "TEMP", "PATH")}
    password = secrets.token_hex(24)
    # Parent keeps the fixture key, password and seed in memory across child restarts.
    material = secrets.token_bytes(160)

    def setup(checked, connection, sql):
        env["FIXTURE_PORT"] = str(connection[connection.index("-p") + 1])
        sql("CREATE ROLE enrol_fixture LOGIN PASSWORD '" + password + "'", reader=False)
        checked("psql", "-X", "-v", "ON_ERROR_STOP=1", *connection, "-f", HERE / "schema.sql")

    def stage(name, expected=0):
        proc = subprocess.run([HERE / "target/debug/p1-enrol.exe", name], cwd=HERE, env=env,
                              timeout=40, input=password.encode("ascii") + material)
        db.require(proc.returncode, expected)

    with db.cluster(recovery=setup) as (sql, restart):
        def count(expected):
            db.require(sql("SELECT count(*) FROM owner_record WHERE installation='fixture'",
                           reader=False), str(expected))

        stage("reject")
        count(0)
        stage("interrupt", 42)
        restart()
        count(0)
        print("PASS process exit before commit and server restart left no owner", flush=True)
        stage("race")
        count(1)
        restart()
        stage("closed")
        count(1)
    print("PASS temporary instance removed")


if __name__ == "__main__":
    main()
