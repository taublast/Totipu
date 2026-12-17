# Render marketing art from game source and assemble an offline review folder.
$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot/../.."
$oldOutput=$env:PLAY_OUT
try {
    $dest=Join-Path $PWD 'target/google-play'
    New-Item -ItemType Directory -Path $dest -Force | Out-Null
    $env:PLAY_OUT=$dest
    cargo test --locked --release play_store_art
    if($LASTEXITCODE){throw 'Store art rendering failed'}
    foreach ($name in 'listings','Review.html','Console.md','release-notes.txt') {
        Copy-Item -LiteralPath "$PSScriptRoot/$name" -Destination $dest -Recurse -Force
    }
    Copy-Item -LiteralPath 'web/privacy' -Destination $dest -Recurse -Force
    Write-Host "$dest/Review.html"
} finally {
    $env:PLAY_OUT=$oldOutput
    Pop-Location
}
