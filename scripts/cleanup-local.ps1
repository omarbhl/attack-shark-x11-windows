# Keep the selected release, source, evidence and dependency caches.
param([string]$CurrentExecutable = 'target/release/attackshark-x11-windows.exe')
$ErrorActionPreference = 'Stop'
$taskRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..')).TrimEnd('\')
$currentExe = [IO.Path]::GetFullPath((Join-Path $taskRoot $CurrentExecutable))
$releaseRoot = Join-Path $taskRoot 'target\release'
if ([IO.Path]::GetDirectoryName($currentExe) -ne $releaseRoot) { throw 'Release must be inside target/release.' }
$originalHash = (Get-FileHash -LiteralPath $currentExe -Algorithm SHA256).Hash
$currentName = [IO.Path]::GetFileName($currentExe)
$symbolsName = [IO.Path]::GetFileNameWithoutExtension($currentExe) + '.pdb'
$keep = @($currentName, $symbolsName)
$candidates = @(Get-ChildItem -LiteralPath $releaseRoot -File | Where-Object { $_.Name -notin $keep -and -not $_.Name.StartsWith('.') })

# Preserve the latest render recipe and verification before removing copied source/build logs.
$capture = Join-Path $taskRoot '.reference\lunar-capture\src\ui\capture.rs'
if (Test-Path -LiteralPath $capture) {
    Copy-Item -LiteralPath $capture -Destination (Join-Path $taskRoot '.reference\capture-macros.rs') -Force
}
foreach ($pair in @(@('macros-tests.log','software-tests.log'), @('macros-release-build.log','release-build.log'))) {
    $source = Join-Path $taskRoot ('.reference\' + $pair[0])
    $destination = Join-Path $taskRoot ('artifacts\macros-studio-1.9.2\' + $pair[1])
    if (Test-Path -LiteralPath $source) { Copy-Item -LiteralPath $source -Destination $destination -Force }
}
foreach ($relative in @(
    '.taste-skill',
    '.reference\lunar-capture', '.reference\uv-cache',
    '.reference\lunar-button_assignments.html', '.reference\lunar-macros.html',
    '.reference\lunar-overview.html', '.reference\lunar-profiles.html',
    '.reference\ui-before-snow.rs', '.reference\protocol-prefix.rs',
    '.reference\snow-backdrop.png', '.reference\snow-metal-texture.png',
    '.reference\snow-tray-caret.png', '.reference\snow-tray-panel.png',
    '.reference\cleanup-local-releases.ps1',
    'target\debug\openshark-layout-capture.exe', 'target\debug\openshark_layout_capture.pdb',
    'target\debug\openshark-layout-capture.d',
    'target\debug\openshark.exe', 'target\debug\openshark.pdb', 'target\debug\openshark.d'
)) {
    $path = Join-Path $taskRoot $relative
    if (Test-Path -LiteralPath $path) { $candidates += Get-Item -LiteralPath $path }
}
$candidates += Get-ChildItem -LiteralPath (Join-Path $taskRoot '.reference') -File -Filter '*.log' | Where-Object {
    $_.Name -match '^(buttons|lunar|numeric-tray|overview-polish|segmented-battery|tray-compact|tray-polish|ui-capture|layout|macros)'
}

# Validate every resolved target and reject junctions/symlinks before recursive deletion.
$validated = foreach ($item in $candidates) {
    $absolute = (Resolve-Path -LiteralPath $item.FullName).Path
    if (-not $absolute.StartsWith($taskRoot + '\', [StringComparison]::OrdinalIgnoreCase)) { throw "Outside workspace: $absolute" }
    if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Linked target: $absolute" }
    if ($item.PSIsContainer) {
        $entries = @(Get-ChildItem -LiteralPath $absolute -Recurse -Force)
        if ($entries | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }) { throw "Linked entry inside: $absolute" }
        $files = @($entries | Where-Object { -not $_.PSIsContainer })
    } else { $files = @($item) }
    [pscustomobject]@{ Path=$absolute; Directory=$item.PSIsContainer; Files=$files.Count; Bytes=($files | Measure-Object Length -Sum).Sum }
}
$removed = @(); $skipped = @()
foreach ($item in $validated) {
    try {
        if ($item.Directory) { Remove-Item -LiteralPath $item.Path -Recurse -Force }
        else { Remove-Item -LiteralPath $item.Path -Force }
        $removed += $item
    } catch { $skipped += [pscustomobject]@{ Path=$item.Path; Reason=$_.Exception.Message } }
}
if ((Get-FileHash -LiteralPath $currentExe -Algorithm SHA256).Hash -ne $originalHash) { throw 'Current executable changed.' }
$report = [pscustomobject]@{
    RemovedFiles=($removed | Measure-Object Files -Sum).Sum
    RemovedMiB=[math]::Round(($removed | Measure-Object Bytes -Sum).Sum / 1MB, 1)
    RetainedExecutable=$currentExe
    ExecutableSHA256=$originalHash
    Removed=$removed
    Skipped=$skipped
}
$report | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $taskRoot 'artifacts\cleanup-latest.json') -Encoding utf8
$report | Select-Object RemovedFiles,RemovedMiB,RetainedExecutable,@{n='Skipped';e={$_.Skipped.Count}} | ConvertTo-Json
if ($skipped.Count) { $skipped | Format-Table -AutoSize }
