param(
    [ValidateSet('software','plan','backup','assignments','macros','restore-assignments','restore-macro','restore-all')]
    [string]$Mode = 'software',
    [string]$Transport,
    [string]$BackupFile = 'artifacts/assignment-macro-tests/baseline.json',
    [Nullable[byte]]$MacroId,
    [switch]$AllowWrites,
    [switch]$AllActions,
    [switch]$FullBuffer,
    [switch]$SkipMacroBinding,
    [switch]$ContinueAfterVerifiedRestore,
    [switch]$LogicalFeatureWrites
)
$ErrorActionPreference = 'Stop'
$taskRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..')).TrimEnd('\')
$cargoCommand = Get-Command cargo -ErrorAction SilentlyContinue
$cargoExecutable = if ($cargoCommand) { $cargoCommand.Source } else { Join-Path $env:USERPROFILE '.cargo/bin/cargo.exe' }
Push-Location -LiteralPath $taskRoot
try {
    if ($Mode -eq 'software') {
        if ($Transport -or $AllowWrites -or $AllActions -or $FullBuffer -or $SkipMacroBinding -or $ContinueAfterVerifiedRestore -or $LogicalFeatureWrites -or $PSBoundParameters.ContainsKey('MacroId') -or $PSBoundParameters.ContainsKey('BackupFile')) {
            throw 'Software mode takes no physical test options.'
        }
        $outputPath = Join-Path $taskRoot 'artifacts/assignment-macro-tests/software'
        New-Item -ItemType Directory -Path $outputPath -Force | Out-Null
        $summaries = @()
        foreach ($test in @(
            @{Name='application'; Arguments=@('test','--offline','--features','ui-tests','--bin','attackshark-x11-windows')},
            @{Name='workflow'; Arguments=@('test','--offline','--example','assignments_macros')}
        )) {
            $arguments = $test.Arguments
            $output = & $cargoExecutable @arguments 2>&1
            $exitCode = $LASTEXITCODE
            $output | Tee-Object -FilePath (Join-Path $outputPath ($test.Name + '.log'))
            $match = [regex]::Match(($output | Out-String), 'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored')
            if ($exitCode -ne 0 -or -not $match.Success -or $match.Groups[1].Value -ne 'ok') { throw "Failed $($test.Name) suite" }
            $summaries += [ordered]@{suite=$test.Name;passed=[int]$match.Groups[2].Value;failed=[int]$match.Groups[3].Value;ignored=[int]$match.Groups[4].Value}
        }
        [ordered]@{finishedAtUtc=[DateTimeOffset]::UtcNow.ToString('o');physicalHardwareAccess=$false;suites=$summaries} |
            ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $outputPath 'summary.json') -Encoding utf8
        return
    }
    $arguments = @('run','--offline','--example','assignments_macros','--','--mode',$Mode)
    if ($Mode -eq 'plan') {
        if ($Transport -or $AllowWrites -or $PSBoundParameters.ContainsKey('MacroId') -or $PSBoundParameters.ContainsKey('BackupFile')) { throw 'Plan mode takes no device/backup/write arguments.' }
    } else {
        if ($Transport -notin @('wired','wireless')) { throw 'Choose -Transport wired or wireless.' }
        $backupPath = [IO.Path]::GetFullPath((Join-Path $taskRoot $BackupFile))
        $artifactRoot = Join-Path $taskRoot 'artifacts'
        if (-not $backupPath.StartsWith($artifactRoot+'\',[StringComparison]::OrdinalIgnoreCase)) { throw 'Keep physical backups under artifacts/.' }
        $arguments += @('--transport',$Transport,'--backup-file',$backupPath)
        if ($PSBoundParameters.ContainsKey('MacroId')) { $arguments += @('--macro-id',"$MacroId") }
        if (($Mode -eq 'backup') -eq $AllowWrites.IsPresent) { throw 'Backup forbids -AllowWrites; write/restore modes require it.' }
    }
    if ($AllowWrites) { $arguments += '--allow-writes' }
    if ($AllActions) { $arguments += '--all-actions' }
    if ($FullBuffer) { $arguments += '--full-buffer' }
    if ($SkipMacroBinding) { $arguments += '--skip-macro-binding' }
    if ($ContinueAfterVerifiedRestore) { $arguments += '--continue-after-verified-restore' }
    if ($LogicalFeatureWrites) { $arguments += '--logical-feature-writes' }
    if ($Mode -eq 'plan') {
        & $cargoExecutable @arguments
    } else {
        $runDirectory = Split-Path -Parent $backupPath
        New-Item -ItemType Directory -Path $runDirectory -Force | Out-Null
        $consoleName = 'console-{0}-{1}-{2}.log' -f $Mode, [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ'), $PID
        & $cargoExecutable @arguments 2>&1 | Tee-Object -FilePath (Join-Path $runDirectory $consoleName)
    }
    if ($LASTEXITCODE -ne 0) { throw 'Verification stopped. Inspect its journal/summary; never assume restoration passed.' }
} finally { Pop-Location }
