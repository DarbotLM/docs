param([Parameter(Mandatory)][string]$Executable, [string]$PowerShellExecutable = 'pwsh')
$ErrorActionPreference = 'Stop'
$env:WINGEN_DOCS_CLI = (Resolve-Path -LiteralPath $Executable).Path
$scratch = Join-Path ([IO.Path]::GetTempPath()) ('wingen SDK café ' + [guid]::NewGuid())
$env:WINGEN_DOCS_FIXTURE = $scratch
New-Item -ItemType Directory -Path "$scratch/input", "$scratch/partial" | Out-Null
# Original, runtime-generated test content; no downloaded repository fixtures.
'{"schema_version":"1","spec":{"title":"SDK handbook"}}' | Set-Content -LiteralPath "$scratch/input/wingen.json" -Encoding utf8
"# SDK handbook`n`nA searchable needle in the content." | Set-Content -LiteralPath "$scratch/input/index.md" -Encoding utf8
'{"schema_version":"wrong","spec":{}}' | Set-Content -LiteralPath "$scratch/invalid.json" -Encoding utf8
"# Partial`n`n[Missing](missing.md)" | Set-Content -LiteralPath "$scratch/partial/index.md" -Encoding utf8
function Require-Success { if ($LASTEXITCODE -ne 0) { throw "SDK command failed: $LASTEXITCODE" } }
Push-Location "$PSScriptRoot/../typescript"
try { npm run build; Require-Success; node --test test.mjs; Require-Success } finally { Pop-Location }
dotnet run --project "$PSScriptRoot/dotnet/Smoke.csproj"; Require-Success
dotnet build "$PSScriptRoot/../fsharp/Wingen.FSharp.fsproj"; Require-Success
dotnet fsi "$PSScriptRoot/fsharp.fsx"; Require-Success
& $PowerShellExecutable -NoProfile -File "$PSScriptRoot/powershell.ps1" -Executable $env:WINGEN_DOCS_CLI -Fixture $scratch; Require-Success
"All SDK native smoke tests passed. Artifacts: $scratch"
