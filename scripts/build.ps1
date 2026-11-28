param(
    [ValidateSet('arm64','x64')][string]$Architecture = $(if([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64'){'arm64'}else{'x64'}),
    [switch]$Check
)
$ErrorActionPreference='Stop'
$target=if($Architecture -eq 'arm64'){'aarch64-pc-windows-msvc'}else{'x86_64-pc-windows-msvc'}
function Invoke-Cargo {
    param([Parameter(Mandatory)][string[]]$CargoArguments)
    & cargo @CargoArguments
    if($LASTEXITCODE -ne 0){throw "Cargo failed ($LASTEXITCODE): $($CargoArguments -join ' ')"}
}
$root=Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    if($Check){
        Invoke-Cargo -CargoArguments @('fmt','--all','--','--check')
        Invoke-Cargo -CargoArguments @('clippy','--all-targets','--locked','--target',$target,'--','-D','warnings')
        Invoke-Cargo -CargoArguments @('test','--all-targets','--locked','--target',$target)
    }
    $previousRustFlags=$env:RUSTFLAGS
    try {
        # Link the C runtime into the distributed executable.
        $env:RUSTFLAGS="$previousRustFlags -C target-feature=+crt-static".Trim()
        Invoke-Cargo -CargoArguments @('build','--release','--locked','--bin','glint-compact','--target',$target)
    } finally {$env:RUSTFLAGS=$previousRustFlags}
    $dist=Join-Path $root 'dist'
    $name="GlintCompact-windows-$Architecture"
    $folder=Join-Path $dist $name
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    $targetRoot=if($env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR}else{Join-Path $root 'target'}
    Copy-Item -LiteralPath (Join-Path $targetRoot "$target\release\glint-compact.exe") -Destination (Join-Path $folder 'GlintCompact.exe') -Force
    Copy-Item -LiteralPath LICENSE,README.md,README.ja.md,CHANGELOG.md,CONTRIBUTING.md,UPSTREAM-README.md -Destination $folder -Force
    New-Item -ItemType Directory -Path (Join-Path $folder 'docs') -Force | Out-Null
    Copy-Item -LiteralPath docs\compact.png,docs\tray.png -Destination (Join-Path $folder 'docs') -Force
    $zip=Join-Path $dist "$name.zip"
    Compress-Archive -LiteralPath $folder -DestinationPath $zip -Force
    $hash=(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $name.zip" | Set-Content -LiteralPath (Join-Path $dist "$name.sha256") -Encoding ascii
    Write-Host "Created $zip"
} finally {Pop-Location}
