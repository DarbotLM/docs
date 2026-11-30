Set-StrictMode -Version Latest

function Invoke-WingenDocs {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][ValidateSet('schemas','schema','validate','discover','build','query','capabilities')][string]$Command,
        [string[]]$Arguments = @(),
        [string]$Executable = 'docs-cli',
        [ValidateRange(1,3600)][int]$TimeoutSeconds = 120
    )
    $start = [Diagnostics.ProcessStartInfo]::new($Executable)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.StandardOutputEncoding = [Text.Encoding]::UTF8
    $start.StandardErrorEncoding = [Text.Encoding]::UTF8
    $start.ArgumentList.Add('wingen')
    $start.ArgumentList.Add($Command)
    foreach ($argument in $Arguments) { $start.ArgumentList.Add($argument) }
    $process = [Diagnostics.Process]::Start($start)
    try {
        # Drain both pipes concurrently. Native commands enforce bounded input/output sizes.
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
            $process.Kill($true)
            throw 'Native command timed out'
        }
        $output = $stdout.GetAwaiter().GetResult()
        $errors = $stderr.GetAwaiter().GetResult()
        if ($process.ExitCode -notin @(0,2)) { throw "Native command failed (exit $($process.ExitCode)): $errors" }
        [pscustomobject]@{ ExitCode = $process.ExitCode; Partial = ($process.ExitCode -eq 2); Data = ($output | ConvertFrom-Json -Depth 100); Stderr = $errors }
    }
    finally {
        if (-not $process.HasExited) { $process.Kill($true) }
        $process.Dispose()
    }
}

Export-ModuleMember -Function Invoke-WingenDocs
