# Sign only a reviewed release executable. The signing key stays in Windows CNG.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Executable)
$ErrorActionPreference = 'Stop'
$exe = Get-Item -LiteralPath $Executable
if ($exe.Name -ne 'attackshark-x11-windows.exe') { throw 'Expected the Windows release executable.' }
$version = $exe.VersionInfo.ProductVersion
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid Windows product version.' }
$sha = (Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
$message = [Text.Encoding]::ASCII.GetBytes("attackshark-x11-windows.exe v$version $sha")
$key = [Security.Cryptography.CngKey]::Open('AttackShark-X11-Windows-Release-v1')
try {
    $signer = [Security.Cryptography.ECDsaCng]::new($key)
    try {
        $signature = $signer.SignData($message, [Security.Cryptography.HashAlgorithmName]::SHA256)
        if ($signature.Length -ne 64 -or !$signer.VerifyData($message, $signature, [Security.Cryptography.HashAlgorithmName]::SHA256)) {
            throw 'Invalid detached release signature.'
        }
        [IO.File]::WriteAllBytes("$($exe.FullName).sig", $signature)
        Write-Output "Signed v$version  SHA256 $sha"
    } finally { $signer.Dispose() }
} finally { $key.Dispose() }
