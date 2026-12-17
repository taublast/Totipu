# Build a local ARM64 APK or unsigned Google Play bundle (-PlayBundle).
param([switch]$Install, [string]$Serial, [switch]$Offline, [switch]$PlayBundle)
if ($PlayBundle -and $Install) { throw 'Use -Install with local APKs only' }
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
$oldNdk = $env:ANDROID_NDK_HOME
try {
    if (-not $env:ANDROID_HOME) { throw 'Set ANDROID_HOME to Android SDK directory' }
    if (-not $env:JAVA_HOME) { throw 'Set JAVA_HOME to JDK 17 directory' }
    $env:ANDROID_NDK_HOME = Join-Path $env:ANDROID_HOME 'ndk/26.1.10909125'
    if (-not (Test-Path $env:ANDROID_NDK_HOME)) { throw 'Install NDK 26.1.10909125' }
    $flags = @()
    if ($Offline) { $flags += '--offline' }
    cargo ndk -t arm64-v8a --platform 26 -o target/android/lib build --release --locked --manifest-path android/Cargo.toml --target-dir target @flags
    if ($LASTEXITCODE) { throw 'Native build failed' }
    if ($PlayBundle) {
        & ./android/gradlew.bat -p android --project-cache-dir "$PSScriptRoot/target/android/gradle-cache" @flags -PplayBundle -q bundleRelease
        if ($LASTEXITCODE) { throw 'Play bundle packaging failed' }
        $bundle = Join-Path $PSScriptRoot 'target/android/Totipu-unsigned.aab'
        Copy-Item target/android/gradle/outputs/bundle/release/totipu-release.aab $bundle -Force
        Write-Host "$bundle requires upload-key signing before submission."
        return
    }
    & ./android/gradlew.bat -p android --project-cache-dir "$PSScriptRoot/target/android/gradle-cache" @flags -q assembleRelease
    if ($LASTEXITCODE) { throw 'APK packaging failed' }
    $apk = Join-Path $PSScriptRoot 'target/android/Totipu.apk'
    Copy-Item target/android/gradle/outputs/apk/release/totipu-release.apk $apk -Force
    Write-Host $apk
    if ($Install) {
        $device = @()
        if ($Serial) { $device = @('-s', $Serial) }
        adb @device install -r $apk
        if ($LASTEXITCODE) { throw 'Installation failed' }
        adb @device shell am start -W -n net.drawnui.totipu/.TotipuActivity
        if ($LASTEXITCODE) { throw 'Launch failed' }
    }
} finally {
    $env:ANDROID_NDK_HOME = $oldNdk
    Pop-Location
}
