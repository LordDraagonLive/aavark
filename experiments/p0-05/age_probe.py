"""Synthetic offline rotation and recovery baseline; no vault claims."""
import os
from pathlib import Path
import secrets
import subprocess
import tempfile

TOOLS = Path(os.environ['LOCALAPPDATA']) / 'Aarvak-P0-05'


def main():
    with tempfile.TemporaryDirectory(dir=TOOLS) as folder:
        root = Path(folder)
        env = {k: os.environ[k] for k in ('SystemRoot', 'TEMP', 'PATH')}
        old, current = (secrets.token_hex(32).encode() for _ in range(2))

        def run(tool, *args, data=None, ok=True):
            result = subprocess.run([TOOLS / 'age' / (tool + '.exe'), *args], cwd=root,
                                    env=env, input=data or b'', capture_output=True, timeout=10)
            if (result.returncode == 0) != ok or any(x in result.stderr for x in (old, current)):
                raise RuntimeError(f'Unexpected {tool} result; exit={result.returncode}')
            return result.stdout

        for key in ('old.key', 'new.key'):
            run('age-keygen', '-o', key)
        run('age', '-r', run('age-keygen', '-y', 'old.key').strip().decode(), '-o', 'active.age', data=old)
        if run('age', '-d', '-i', 'old.key', 'active.age') != old:
            raise RuntimeError('Initial recovery mismatch')
        run('age', '-r', run('age-keygen', '-y', 'new.key').strip().decode(), '-o', 'rotated.age', data=current)
        (root / 'rotated.age').replace(root / 'active.age')
        target = root / 'isolated'
        target.mkdir()
        (target / 'restored.age').write_bytes((root / 'active.age').read_bytes())
        if run('age', '-d', '-i', 'old.key', 'isolated/restored.age', ok=False):
            raise RuntimeError('Old key returned bytes')
        if run('age', '-d', '-i', 'missing.key', 'isolated/restored.age', ok=False):
            raise RuntimeError('Missing key returned bytes')
        if run('age', '-d', '-i', 'new.key', 'isolated/restored.age') != current:
            raise RuntimeError('Rotated recovery mismatch')
    print('PASS: age rotation, isolated recovery, old and missing key rejected; scratch removed')


if __name__ == '__main__':
    main()
