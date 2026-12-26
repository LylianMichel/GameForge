#Requires -Version 7.0

param(
    [ValidateSet('ARM64', 'x64')]
    [string]$Architecture = 'ARM64'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$rustTargets = @{
    ARM64 = 'aarch64-pc-windows-msvc'
    x64 = 'x86_64-pc-windows-msvc'
}
$rustTarget = $rustTargets[$Architecture]
$root = Split-Path -Parent $PSScriptRoot

function Invoke-Check {
    param(
        [string]$Command,
        [string[]]$Arguments
    )

    Write-Host "> $Command $($Arguments -join ' ')"
    & $Command @Arguments
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }
}

Push-Location -LiteralPath $root
try {
    if (-not (Test-Path -LiteralPath 'apps/desktop/node_modules/typescript/bin/tsc' -PathType Leaf)) {
        throw 'Dépendances frontend absentes. Exécutez npm.cmd ci depuis apps/desktop.'
    }

    Invoke-Check cargo @('fmt', '--all', '--', '--check')
    Invoke-Check cargo @('clippy', '--locked', '-p', 'gameforge-contracts', '--all-targets', '--target', $rustTarget, '--', '-D', 'warnings')
    Invoke-Check cargo @('test', '--locked', '-p', 'gameforge-contracts', '--target', $rustTarget)
    Invoke-Check npm.cmd @('--prefix', 'packages/contracts-ts', 'run', 'typecheck')
    Invoke-Check npm.cmd @('--prefix', 'packages/contracts-ts', 'test')
    Invoke-Check npm.cmd @('--prefix', 'apps/desktop', 'run', 'build')
}
finally {
    Pop-Location
}
