"""Run only against a newly initialized temporary P0-04 cluster."""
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
    subprocess.run(["cargo", "build", "--locked", "--offline"], cwd=HERE, check=True, timeout=180)
    env = {k: os.environ[k] for k in ("SystemRoot", "TEMP", "PATH")}
    env["FIXTURE_PASSWORD"] = secrets.token_hex(24)

    def setup(checked, connection, sql):
        env["FIXTURE_PORT"] = str(connection[connection.index("-p") + 1])
        sql("CREATE ROLE fixture_client LOGIN PASSWORD '" + env["FIXTURE_PASSWORD"] + "'",
            reader=False)
        checked("psql", "-X", "-v", "ON_ERROR_STOP=1", *connection, "-f", HERE / "schema.sql")

    def exercise(stage):
        subprocess.run([HERE / "target/debug/p1-read.exe", stage], cwd=HERE, env=env,
                       timeout=25, check=True)

    with db.cluster(recovery=setup) as (sql, restart):
        exercise("before")
        db.require(sql("UPDATE sessions SET active=false WHERE (sid,galaxy) IN "
                       "(('s3','shop'),('s2','personal'))", reader=False), "UPDATE 2")
        restart()
        exercise("after")
        for scope, sid, tasks, events in (("shop", "s1", 7, 14), ("shop", "s3", 1, 1),
                                          ("personal", "s2", 1, 2)):
            for table, expected in (("tasks", tasks), ("events", events)):
                db.require(sql(f"SELECT count(*) FROM {table} WHERE galaxy='{scope}' AND sid='{sid}'",
                               reader=False), str(expected))
        db.require(sql("SELECT state FROM tasks WHERE galaxy='shop' AND sid='s3' AND retry='revoke'",
                       reader=False), "queued")
    print("PASS scoped row counts and cleanup")


if __name__ == "__main__":
    main()
