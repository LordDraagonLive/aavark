"""Disposable native Windows PostgreSQL/pgvector proof; no application policy."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from hashlib import sha256
import os
from pathlib import Path
import secrets
import socket
import subprocess
import tempfile
from time import monotonic

BASE = Path(os.environ['LOCALAPPDATA']) / 'Aarvak-P0-04'
FIXTURE = Path(__file__).with_name('fixture.sql')


def require(actual, expected):
    if actual != expected:
        raise RuntimeError(f'Expected {expected!r}, got {actual!r}')


@contextmanager
def cluster(*, recovery=None):
    with tempfile.TemporaryDirectory(prefix='p0-04-', dir=BASE) as folder:
        root = Path(folder)
        data = root / 'data'
        env = {k: os.environ[k] for k in ('SystemRoot', 'TEMP', 'PATH')}
        env.update(PGPASSWORD=secrets.token_hex(24), PGCONNECT_TIMEOUT='5')
        with socket.socket() as sock:
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]

        def run(exe, *args, capture=True):
            return subprocess.run([str(BASE / 'pgsql/bin' / (exe + '.exe')), *map(str, args)],
                                  cwd=root, env=env, timeout=35, text=True,
                                  capture_output=capture, stdin=subprocess.DEVNULL,
                                  stdout=None if capture else subprocess.DEVNULL,
                                  stderr=None if capture else subprocess.DEVNULL)

        def checked(*args, **kwargs):
            result = run(*args, **kwargs)
            if result.returncode:
                raise RuntimeError(f'{args[0]} exited {result.returncode}: {result.stderr}')
            return result.stdout

        def control(action):
            args = ('-o', f'-h 127.0.0.1 -p {port}', '-l', root / 'server.log') if action != 'stop' else ('-m', 'fast')
            checked('pg_ctl', '-D', data, '-w', '-t', '15', *args, action, capture=False)

        client = ('psql', '-XAt', '-v', 'ON_ERROR_STOP=1', '-v', 'VERBOSITY=verbose',
                  '-h', '127.0.0.1', '-p', port, '-U', 'fixture_admin', '-d', 'postgres')

        def sql(query, error=None, reader=True):
            role = ('-c', 'SET ROLE fixture_reader') if reader else ()
            result = run(*client, *role, '-c', query)
            if error:
                if not result.returncode or f'ERROR:  {error}:' not in result.stderr:
                    raise RuntimeError(f'Expected SQLSTATE {error}: {result.stderr}')
                return ''
            if result.returncode:
                raise RuntimeError(result.stderr)
            return result.stdout.removeprefix('SET\n').strip()

        password = root / 'pw'
        password.write_text(env['PGPASSWORD'] + '\n', encoding='ascii')
        try:
            checked('initdb', '-D', data, '-U', 'fixture_admin', '--auth=scram-sha-256',
                    '--pwfile=' + str(password), '--no-locale', '-E', 'UTF8')
        finally:
            password.unlink()
        try:
            control('start')
            if recovery is None:
                checked(*client, '-f', FIXTURE.resolve())
            else:
                connection = client[client.index('-h'):]
                recovery(checked, connection, sql)
            yield sql, lambda: control('restart')
        finally:
            if (data / 'postmaster.pid').exists():
                control('stop')
            with socket.socket() as sock:
                sock.settimeout(2)
                if sock.connect_ex(('127.0.0.1', port)) == 0:
                    raise RuntimeError('Test port still accepts connections')


def baseline(sql, plans=False):
    totals = sql('SELECT (SELECT count(*) FROM galaxy),(SELECT count(*) FROM item),(SELECT count(*) FROM chunk)')
    require(totals, '2|4|8')
    require(sql("SELECT id FROM chunk ORDER BY embedding <-> '[0,0]'::vector,id LIMIT 1"), '211')
    outputs = [totals]
    for scope, items, chunks, nearest in [(1, '11,12', '111,112,121,122', '111\n112'),
                                           (2, '11,21', '211,212,221,222', '222\n221')]:
        join = ('SELECT string_agg(DISTINCT i.id::text,\',\' ORDER BY i.id::text),'
                "string_agg(c.id::text,',' ORDER BY c.id::text) FROM item i JOIN chunk c "
                f'ON (i.scope,i.id)=(c.scope,c.item_id) WHERE i.scope={scope}')
        # The closest overall row is deliberately foreign for either query.
        target, foreign = ('[0,0]', 211) if scope == 1 else ('[5,0]', 111)
        require(sql(f"SELECT id FROM chunk ORDER BY embedding <-> '{target}'::vector,id LIMIT 1"), str(foreign))
        vector = f"SELECT id FROM chunk WHERE scope={scope} ORDER BY embedding <-> '{target}'::vector,id LIMIT 2"
        pair = (sql(join), sql(vector))
        require(pair, (f'{items}|{chunks}', nearest))
        require(sql(f'SELECT id FROM chunk WHERE scope={scope} AND id={foreign}'), '')
        outputs.extend(pair)
        if plans:
            for query in (join, vector):
                print(f'Scope {scope}:\n' + sql('EXPLAIN (ANALYZE, BUFFERS) ' + query))
    require(sql('SELECT id FROM chunk WHERE scope=NULL::int'), '')
    sql("INSERT INTO chunk VALUES (1,999,21,'[0,0]')", error='23503')
    require(sql('SELECT count(*) FROM chunk'), '8')
    return sha256('\n'.join(outputs).encode()).hexdigest()


def event_state(sql):
    return sql('SELECT e.scope,e.key,e.payload,count(f.key) FROM event e LEFT JOIN effect f '
               'USING(scope,key) GROUP BY e.scope,e.key,e.payload ORDER BY e.scope,e.key')


def main():
    start = monotonic()
    with cluster() as (sql, restart):
        require(sql("SELECT current_setting('server_version'),extversion FROM pg_extension WHERE extname='vector'"), '18.7|0.8.7')
        require(sql('SELECT current_user, rolsuper FROM pg_roles WHERE rolname=current_user'), 'fixture_reader|f')
        digest = baseline(sql, plans=True)
        event = "SELECT apply_fixture(1,'same','a')"
        # Hold the inserting transaction open briefly so the second session can contend.
        transaction = f'BEGIN; {event}; SELECT pg_sleep(1); COMMIT;'
        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(sql, (transaction, transaction)))
        require(sorted(r.splitlines()[1] for r in results), ['applied', 'replayed'])
        require(event_state(sql), '1|same|a|1')
        sql("SELECT apply_fixture(1,'same','different')", error='22000')
        require(event_state(sql), '1|same|a|1')
        require(sql("SELECT apply_fixture(2,'same','b')"), 'applied')
        restart()
        require(baseline(sql), digest)
        require(sql(event), 'replayed')
        require(event_state(sql), '1|same|a|1\n2|same|b|1')
    with cluster() as (sql, _):
        require(baseline(sql), digest)
        require(event_state(sql), '')
        require(sql('SELECT count(*) FROM effect'), '0')
    print(f'PASS: baseline {digest}; scoped counts and top-2, conflict/FK rejection, concurrent replay, restart and clean reseed; {monotonic()-start:.2f}s')
    print('Both temporary clusters stopped, their ports closed and their directories removed.')


if __name__ == '__main__':
    main()
