"""Disposable OpenBao single-node Raft recovery check. Never print response bodies."""
from contextlib import contextmanager
import json
import os
from pathlib import Path
import secrets
import shutil
import socket
import subprocess
import tempfile
import time
from urllib.error import HTTPError, URLError
from urllib.request import HTTPRedirectHandler, ProxyHandler, Request, build_opener

TOOLS = Path(os.environ['LOCALAPPDATA']) / 'Aarvak-P0-05'


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


HTTP = build_opener(ProxyHandler({}), NoRedirect())


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


@contextmanager
def server(root, storage):
    with socket.socket() as sock, socket.socket() as raft:
        sock.bind(('127.0.0.1', 0))
        raft.bind(('127.0.0.1', 0))
        port = sock.getsockname()[1]
        raft_port = raft.getsockname()[1]
    storage.mkdir(exist_ok=True)
    config = root / (storage.name + '.json')
    log = root / (storage.name + '.log')
    config.write_text(json.dumps({'log_level': 'warn', 'api_addr': f'http://127.0.0.1:{port}',
                                  'cluster_addr': f'https://127.0.0.1:{raft_port}',
                                  'disable_clustering': False,
                                  'storage': {'raft': {'path': str(storage), 'node_id': 'fixture'}},
                                  'listener': {'tcp': {'address': f'127.0.0.1:{port}', 'cluster_address': f'127.0.0.1:{raft_port}', 'tls_disable': True}}}),
                      encoding='utf-8')
    env = {k: os.environ[k] for k in ('SystemRoot', 'TEMP', 'PATH')}

    def request(path, data=None, token=None, expected=200):
        headers = {'Content-Type': 'application/json'}
        if token:
            headers['X-Vault-Token'] = token
        req = Request(f'http://127.0.0.1:{port}/v1/{path}',
                      data=None if data is None else json.dumps(data).encode(), headers=headers)
        try:
            with HTTP.open(req, timeout=12) as response:
                status, body = response.status, response.read(65537)
        except HTTPError as err:
            with err:
                status, body = err.code, err.read(65537)
        require(status == expected, f'{path}: expected HTTP {expected}, got {status}')
        require(len(body) <= 65536, 'Response exceeds fixture bound')
        return json.loads(body) if body else None

    with log.open('wb') as output:
        proc = subprocess.Popen([TOOLS / 'bao.exe', 'server', '-config', config], cwd=root,
                                env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 15
            while True:
                require(proc.poll() is None, f'OpenBao startup exited {proc.returncode}')
                try:
                    request('sys/seal-status')
                    break
                except URLError:
                    require(time.monotonic() < deadline, 'OpenBao startup deadline')
                    time.sleep(.1)
            yield request
        finally:
            if proc.poll() is None:
                # Ctrl+C to a dedicated Windows console is unnecessary for this fixture:
                # callers seal before stopping and only copy while the process is gone.
                proc.terminate()
            proc.wait(timeout=10)
    for closed_port in (port, raft_port):
        with socket.socket() as sock:
            sock.settimeout(2)
            require(sock.connect_ex(('127.0.0.1', closed_port)) != 0, 'Test listener did not close')


def main():
    old, current = (secrets.token_hex(32) for _ in range(2))
    with tempfile.TemporaryDirectory(prefix='bao-', dir=TOOLS) as folder:
        root = Path(folder)
        source, restored = root / 'source', root / 'restored'
        with server(root, source) as api:
            init = api('sys/init', {'secret_shares': 1, 'secret_threshold': 1})
            key, token = init['keys_base64'][0], init['root_token']
            require(api('sys/unseal', {'key': key})['sealed'] is False, 'Source remained sealed')
            deadline = time.monotonic() + 12
            while not api('sys/leader')['is_self']:
                require(time.monotonic() < deadline, 'Raft leader deadline')
                time.sleep(.2)
            api('sys/mounts/fixture', {'type': 'kv', 'options': {'version': '2'}}, token, 204)
            path = 'fixture/data/synthetic'
            api(path, {'data': {'value': old}}, token)
            require(api(path, token=token)['data']['data']['value'] == old, 'Initial read mismatch')
            api(path, {'data': {'value': current}}, token)
            api('fixture/destroy/synthetic', {'versions': [1]}, token, 204)
            api(path + '?version=1', token=token, expected=404)
            api('sys/seal', {}, token, 204)
        shutil.copytree(source, restored)
        with server(root, restored) as api:
            require(api('sys/seal-status')['sealed'] is True, 'Restored vault unexpectedly unsealed')
            api(path, token=token, expected=503)
            api('sys/unseal', {'key': secrets.token_hex(32)}, expected=400)
            require(api('sys/seal-status')['sealed'] is True, 'Incorrect key unsealed restore')
            require(api('sys/unseal', {'key': key})['sealed'] is False, 'Recovery key failed')
            deadline = time.monotonic() + 12
            while not api('sys/leader')['is_self']:
                require(time.monotonic() < deadline, 'Restored Raft leader deadline')
                time.sleep(.2)
            api(path, expected=403)
            record = api(path, token=token)['data']
            require(record['data']['value'] == current and record['metadata']['version'] == 2, 'Restored rotation mismatch')
            api(path + '?version=1', token=token, expected=404)
            api('sys/seal', {}, token, 204)
        for path in root.glob('*.log'):
            log = path.read_bytes()
            require(not any(x.encode() in log for x in (old, current, key, token)), 'Fixture material found in server log')
    print('PASS: rotated KV v2, old version unavailable, sealed restore denied, wrong/missing authority denied, correct recovery; both listeners closed and scratch removed')


if __name__ == '__main__':
    main()
