"""P0-09 synthetic offline recovery. No production dispatch or inference client."""
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
from tempfile import TemporaryDirectory
from time import monotonic

spec = spec_from_file_location('p004', Path(__file__).resolve().parents[1] / 'p0-04/run.py')
db = module_from_spec(spec)
spec.loader.exec_module(db)


def snapshot(sql):
    rows = []
    for scope in (1, 2):
        for table in ('item', 'chunk', 'event', 'effect', 'pending'):
            rows.append(sql(f'SELECT count(*), json_agg(t ORDER BY t::text) FROM {table} t '
                            f'WHERE scope={scope}', reader=False))
    return [int(row.split('|')[0]) for row in rows], sha256(str(rows).encode()).hexdigest()


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def main(root):
    backup = root / 'backup'
    backup.mkdir()
    archive = backup / 'two-scopes.dump'
    files = ('scope1-document.txt', 'scope1-config.json')
    for name, data in zip(files, ('Synthetic A', '{"scope":1,"inference":false}')):
        source = root / name
        source.write_text(data, encoding='ascii')
        (backup / name).write_bytes(source.read_bytes())
    state = {}

    def save(checked, connection, sql):
        checked('psql', '-X', '-v', 'ON_ERROR_STOP=1', *connection, '-f', db.FIXTURE.resolve())
        sql("CREATE TABLE pending(scope int REFERENCES galaxy, id int, paused boolean NOT NULL,"
            "PRIMARY KEY(scope,id)); INSERT INTO pending VALUES(1,1,true),(2,1,false)", reader=False)
        sql("SELECT apply_fixture(1,'one','demo')")
        state['snapshot'] = snapshot(sql)
        checked('pg_dump', *connection, '-Fc', '-f', archive)
        state['end'] = monotonic()

    def restore(checked, connection, sql):
        db.require(sql("SELECT to_regclass('public.item') IS NULL", reader=False), 't')
        sql('CREATE ROLE fixture_reader NOLOGIN', reader=False)
        checked('pg_restore', *connection, '--single-transaction', archive)
        db.require(snapshot(sql), state['snapshot'])
        # No dispatcher is started. Quarantine only the restored synthetic scopes.
        db.require(sql('UPDATE pending SET paused=true WHERE scope IN (1,2) AND NOT paused RETURNING scope',
                       reader=False), '2\nUPDATE 1')
        state['paused'] = snapshot(sql)

    def verify():
        for name, expected in hashes.items():
            if digest(backup / name) != expected:
                raise ValueError('corrupt fixture')

    with db.cluster(recovery=save) as (source, _):
        hashes = {name: digest(backup / name) for name in (*files, archive.name)}
        source("SELECT apply_fixture(2,'later','after-backup')")
        print('later commit after dump ms', round((monotonic()-state['end'])*1000))
        damaged = backup / files[0]
        damaged.write_bytes(b'changed')
        try:
            verify()
        except ValueError:
            print('tamper rejected')
        else:
            raise RuntimeError('accepted corruption')
        damaged.write_bytes((root / files[0]).read_bytes())
        start = monotonic()
        verify()
        target = root / 'new'
        target.mkdir()
        for name in files:
            (target / name).write_bytes((backup / name).read_bytes())
            db.require(digest(target / name), digest(root / name))
        with db.cluster(recovery=restore) as (sql, restart):
            for attempt in range(2):
                if attempt:
                    restart()
                db.require(snapshot(sql), state['paused'])
                db.require(sql("SELECT count(*) FROM event WHERE scope=2 AND key='later'"), '0')
                for scope in (1, 2):
                    db.require(sql(f"SELECT count(*) FROM pending WHERE scope={scope} AND paused",
                                   reader=False), '1')
                    db.require(sql(f"SELECT apply_fixture(scope,'dispatch','synthetic') FROM pending "
                                   f"WHERE scope={scope} AND NOT paused", reader=False), '')
                db.require(snapshot(sql), state['paused'])
                print('verified', attempt, 'seconds', round(monotonic()-start, 3), state['snapshot'])
        db.require(source("SELECT count(*) FROM event WHERE scope=2 AND key='later'"), '1')
        db.require(source("SELECT count(*) FROM pending WHERE scope=2 AND NOT paused", reader=False), '1')


if __name__ == '__main__':
    with TemporaryDirectory(dir=db.BASE, prefix='p0-09-') as folder:
        main(Path(folder))
    print('PASS temporary clusters and backup removed')
