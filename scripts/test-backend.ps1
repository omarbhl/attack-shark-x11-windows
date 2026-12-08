param([string]$OutputDirectory = 'artifacts/backend-tests/latest')
$ErrorActionPreference = 'Stop'
$projectDirectory = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectDirectory
try {
    $cargoCommand = Get-Command cargo -ErrorAction SilentlyContinue
    $cargoExecutable = if ($cargoCommand) { $cargoCommand.Source } else { Join-Path $env:USERPROFILE '.cargo/bin/cargo.exe' }
    $outputPath = [System.IO.Path]::GetFullPath((Join-Path $projectDirectory $OutputDirectory))
    New-Item -ItemType Directory -Path $outputPath -Force | Out-Null
    $testArguments = @('test', '--offline', '--bin', 'attackshark-x11-windows', '--', '--skip', 'all_tray_battery_artwork_and_state_assets_render', '--skip', 'tray_popup::')
    $startedAt = [DateTimeOffset]::UtcNow
    $testOutput = & $cargoExecutable @testArguments 2>&1
    $testExitCode = $LASTEXITCODE
    $testOutput | Tee-Object -FilePath (Join-Path $outputPath 'backend-tests.log')
    $result = [regex]::Match(($testOutput | Out-String), 'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out')
    $summary = [ordered]@{
        startedAtUtc = $startedAt.ToString('o')
        finishedAtUtc = [DateTimeOffset]::UtcNow.ToString('o')
        command = 'cargo ' + ($testArguments -join ' ')
        exitCode = $testExitCode
        hardwareAccess = $false
        referenceCommit = '247eda6153bd517e953f7505a133d43f923fe32f'
        fixtureSha256 = (Get-FileHash -LiteralPath 'tests/reference/haruka-247eda6.json' -Algorithm SHA256).Hash
        passed = if ($result.Success) { [int]$result.Groups[2].Value } else { $null }
        failed = if ($result.Success) { [int]$result.Groups[3].Value } else { $null }
        ignored = if ($result.Success) { [int]$result.Groups[4].Value } else { $null }
        filtered = if ($result.Success) { [int]$result.Groups[6].Value } else { $null }
    }
    $summary | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $outputPath 'summary.json') -Encoding utf8
    if ($testExitCode -ne 0 -or !$result.Success) { throw "Backend tests failed. See $outputPath/backend-tests.log" }
} finally {
    Pop-Location
}
