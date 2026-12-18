"""Disposable P0-07 probe. Requires an idle, pre-populated local Ollama."""
import argparse
import json
import subprocess
import time
from urllib.request import Request, build_opener, ProxyHandler, HTTPRedirectHandler

MODEL = 'huihui_ai/qwen3.5-abliterated:9b'
DIGEST = '92a443adb124f5e805bbdee23fdb38fcd22a7bf00a1016b53f764e741369c600'


class LocalOnly(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('target', choices=['windows', 'wsl'])
    native = parser.parse_args().target == 'windows'
    port = 11434 if native else 18707
    client = build_opener(ProxyHandler({}), LocalOnly())

    def call(path, body=None):
        data = json.dumps(body).encode() if body else None
        req = Request(f'http://127.0.0.1:{port}/api/{path}', data,
                      {'Content-Type': 'application/json'})
        with client.open(req, timeout=180) as response:
            return json.loads(response.read(262144))

    def sample():
        command = (['powershell.exe', '-NoProfile', '-Command',
                    '$services = Get-Process ollama*; '
                    '$children = Get-CimInstance Win32_Process | Where-Object { $_.ParentProcessId -in $services.Id }; '
                    'Get-Process -Id (@($services.Id) + @($children | ForEach-Object ProcessId) | Sort-Object -Unique) '
                    '| Measure-Object WorkingSet64 -Sum | Select-Object Count,Sum | ConvertTo-Json -Compress']
                   if native else ['wsl.exe', '-d', 'Debian', '-u', 'root', '--exec',
                                   'docker', 'stats', '--no-stream', '--format',
                                   '{{.PIDs}} {{.MemUsage}}', 'aarvak-p007'])
        print(subprocess.check_output(command, timeout=15, text=True).strip(), flush=True)
        if not native:
            procs = subprocess.check_output(['wsl.exe', '-d', 'Debian', '-u', 'root', '--exec',
                                             'docker', 'top', 'aarvak-p007', '-eo', 'pid'],
                                            timeout=15, text=True)
            print('container processes', len(procs.strip().splitlines()) - 1)

    def unload():
        call('generate', {'model': MODEL, 'keep_alive': 0, 'stream': False})
        for _ in range(40):
            if not call('ps')['models']:
                print('model list empty', flush=True)
                return
            time.sleep(.5)
        raise RuntimeError('release unconfirmed')

    if call('version')['version'] != '0.40.23' or call('ps')['models']:
        raise RuntimeError('wrong runtime or busy')
    if not any(m['name'] == MODEL and m['digest'] == DIGEST for m in call('tags')['models']):
        raise RuntimeError('model mismatch')
    sample()
    try:
        for stage in ('cold', 'warm', 'resume'):
            if stage == 'resume':
                print('simulated gaming signal')
                unload()
                sample()
            start = time.monotonic()
            result = call('generate', dict(model=MODEL, prompt='Reply only with the integer sum of 2 and 3.',
                          think=False, stream=False, keep_alive='2m',
                          options=dict(num_ctx=2048, num_predict=16, temperature=0, num_thread=4, num_gpu=0)))
            elapsed = time.monotonic() - start
            models = call('ps')['models']
            if len(models) != 1 or models[0]['digest'] != DIGEST:
                raise RuntimeError('unexpected residency')
            print(stage, round(elapsed, 3), 'load_ms', round(result['load_duration']/1e6),
                  'model_bytes', models[0]['size'], 'vram_bytes', models[0]['size_vram'],
                  'correct', result['response'].strip() == '5', flush=True)
            sample()
    finally:
        unload()
    sample()


if __name__ == '__main__':
    main()
