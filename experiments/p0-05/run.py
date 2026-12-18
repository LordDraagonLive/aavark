"""Compare pinned local policy CLIs on synthetic data only."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from time import perf_counter

HERE = Path(__file__).resolve().parent
TOOLS = Path(os.environ['LOCALAPPDATA']) / 'Aarvak-P0-05'
CEDAR = TOOLS / 'cedar-0fec026978317f36d5f996bbfac0cc80defe5f0b/target/debug/cedar.exe'
OPA = TOOLS / 'opa.exe'


def invoke(argv, cwd):
    env = {k: os.environ[k] for k in ('SystemRoot', 'TEMP', 'PATH')}
    start = perf_counter()
    result = subprocess.run(argv, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                            capture_output=True, text=True, timeout=10)
    return result, (perf_counter() - start) * 1000


def main():
    fixture = json.loads((HERE / 'cases.json').read_text(encoding='utf-8'))
    uid = {'actor': 'User', 'action': 'Action', 'target': 'Item'}
    with tempfile.TemporaryDirectory(dir=TOOLS) as folder:
        root = Path(folder)
        path = root / 'input.json'
        entities = root / 'entities.json'
        entities.write_text('[]', encoding='utf-8')
        for case in fixture['cases']:
            stages = [('dispatch', case, case['expected'])]
            if 'planning_expected' in case:
                stages.insert(0, ('planning', {}, case['planning_expected']))
            for stage, changes, expected in stages:
                req = fixture['request'] | changes.get('request_patch', {})
                grant = {} if changes.get('remove_grant') else fixture['grant'] | changes.get('grant_patch', {})
                fields = {**req, 'request_scope': req.get('scope') or '', 'has_grant': bool(grant),
                          'grant_scope': grant.get('scope', ''), 'now': fixture['dispatch_at'],
                          'revoked': grant.get('revoked', False), 'expires_at': grant.get('expires_at', 0),
                          **{'grant_' + key: grant.get(key, 'absent') for key in uid}}
                for name, executable in [('cedar', CEDAR), ('opa', OPA)]:
                    if name == 'cedar':
                        args = [str(executable), 'authorize', '-p', str(HERE / 'fixture.cedar'), '--entities', str(entities), '--request-json', str(path)]
                        context = {key: fields[key] for key in ('request_scope', 'has_grant', 'grant_scope', 'now', 'revoked', 'expires_at')}
                        for key, typ in uid.items():
                            context['grant_' + key] = {'__entity': {'type': typ, 'id': fields['grant_' + key]}}
                        payload = {'principal': 'User::' + json.dumps(req['actor']),
                                   'action': 'Action::' + json.dumps(req['action']),
                                   'resource': 'Item::' + json.dumps(req['target']), 'context': context}
                    else:
                        args = [str(executable), 'eval', '--format', 'json', '-d', str(HERE / 'fixture.rego'), '-i', str(path), 'data.fixture.allow']
                        payload = fields
                    path.write_text(json.dumps(payload), encoding='utf-8')
                    if changes.get('engine_unavailable'):
                        args[0] = str(root / 'deliberately-missing.exe')
                    try:
                        result, elapsed = invoke(args, root)
                    except FileNotFoundError:
                        if not changes.get('engine_unavailable'):
                            raise
                        actual, elapsed = 'blocked', 0
                    else:
                        if name == 'cedar' and result.returncode in (0, 1, 2, 3) and result.stdout.strip() in ('ALLOW', 'DENY') and not result.stderr.strip():
                            actual = result.stdout.strip().lower()
                        elif name == 'opa' and result.returncode == 0 and not result.stderr.strip():
                            value = json.loads(result.stdout)['result'][0]['expressions'][0]['value']
                            if type(value) is not bool:
                                raise RuntimeError('OPA did not return a Boolean')
                            actual = 'allow' if value else 'deny'
                        else:
                            raise RuntimeError(f'{name}: invalid engine result {result.returncode}: {result.stdout!r} {result.stderr!r}')
                    if actual != expected:
                        raise RuntimeError(f'{name} {case["id"]}: expected {expected}, got {actual}')
                    print(f'{case["id"]} {stage} {name} {actual} {elapsed:.1f} ms')


if __name__ == '__main__':
    main()
