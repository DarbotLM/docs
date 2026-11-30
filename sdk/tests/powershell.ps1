param([Parameter(Mandatory)][string]$Executable, [Parameter(Mandatory)][string]$Fixture)
$ErrorActionPreference = 'Stop'
Import-Module "$PSScriptRoot/../powershell/Wingen.Docs.psd1" -Force
function Check([bool]$Value) { if (-not $Value) { throw 'Native PowerShell SDK assertion failed' } }
Check ((Invoke-WingenDocs schemas -Executable $Executable).Data.schemas.Count -eq 8)
$database = Join-Path $Fixture 'powershell.ddb.json'
$result = Invoke-WingenDocs build -Executable $Executable -Arguments @((Join-Path $Fixture 'input'), $database, '--format','ddb','--strict','--title','café & $(no-shell)')
Check (-not $result.Partial -and (Test-Path -LiteralPath $database))
Check ((Invoke-WingenDocs query -Executable $Executable -Arguments @($database,'needle')).Data.total_documents -gt 0)
$partial = Invoke-WingenDocs build -Executable $Executable -Arguments @((Join-Path $Fixture 'partial'),(Join-Path $Fixture 'powershell-partial.html'))
Check ($partial.Partial -and $partial.ExitCode -eq 2)
$refused = Join-Path $Fixture 'powershell-refused.html'
$failed = $false
try { Invoke-WingenDocs build -Executable $Executable -Arguments @((Join-Path $Fixture 'partial'), $refused, '--strict') | Out-Null } catch { $failed = $true }
Check ($failed -and -not (Test-Path -LiteralPath $refused))
"PowerShell $($PSVersionTable.PSVersion) SDK native smoke passed"
