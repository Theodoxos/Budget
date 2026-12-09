$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$Data = Join-Path $env:APPDATA "Budget"
New-Item -ItemType Directory -Force -Path $Data | Out-Null

$VenvPython = Join-Path $Root ".venv\Scripts\python.exe"
if (-not (Test-Path $VenvPython)) {
    python -m venv (Join-Path $Root ".venv")
    & $VenvPython -m pip install -r (Join-Path $Root "apps\assistant\requirements.txt")
}

$env:BUDGET_BIND = "127.0.0.1"
$env:BUDGET_PORT = "8787"
$env:BUDGET_DATA_DIR = $Data
$env:ASSISTANT_PYTHON = $VenvPython
$env:ASSISTANT_SCRIPT = Join-Path $Root "apps\assistant\assistant.py"

$Flutter = "flutter"
if (-not (Get-Command flutter -ErrorAction SilentlyContinue)) {
    $Flutter = "C:\src\flutter\bin\flutter.bat"
}

$Server = Start-Process -FilePath "cargo" -ArgumentList @(
    "run", "-p", "server", "--manifest-path", (Join-Path $Root "Cargo.toml")
) -WorkingDirectory $Root -PassThru -WindowStyle Hidden

try {
    Push-Location (Join-Path $Root "apps\app")
    & $Flutter run -d windows
}
finally {
    Pop-Location
    if ($Server -and -not $Server.HasExited) {
        Stop-Process -Id $Server.Id -Force -ErrorAction SilentlyContinue
    }
}
