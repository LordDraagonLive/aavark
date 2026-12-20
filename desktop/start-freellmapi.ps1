# Foreground launcher for the installed Gemini pilot.
$ErrorActionPreference = 'Stop'
$pilotRoot = Join-Path $env:LOCALAPPDATA 'Aarvak-FreeLLMAPI'
$runtime = Join-Path $pilotRoot 'node-v22.24.0-win-x64/node.exe'
$source = Join-Path $pilotRoot 'upstream'
$settings = Join-Path $pilotRoot 'service.env'
if (!(Test-Path -LiteralPath $settings)) {
    & $runtime -e "require('node:fs').writeFileSync(process.argv[1], 'ENCRYPTION_KEY='+require('node:crypto').randomBytes(32).toString('hex'), {flag:'wx'})" $settings
    if ($LASTEXITCODE -ne 0) { throw 'Could not initialize local router settings.' }
}
Push-Location $source
try {
    $env:HOST = '127.0.0.1'
    $env:PORT = '3001'
    $env:NODE_ENV = 'production'
    $env:FREEAPI_DB_PATH = Join-Path $pilotRoot 'pilot.sqlite'
    $env:CLIENT_DIST = Join-Path $source 'client/dist'
    & $runtime "--env-file=$settings" --import tsx server/src/index.ts
} finally { Pop-Location }
