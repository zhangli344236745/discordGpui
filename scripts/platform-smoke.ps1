# Windows 目标平台冒烟：可执行文件、媒体依赖、配置目录与后端连通性。
param([string]$Binary = "target\release\discord-gpui.exe")

$ErrorActionPreference = "Stop"
$Fail = 0

function Pass($text) { Write-Host "PASS $text" }
function Fail($text) { Write-Host "FAIL $text"; $script:Fail = 1 }
function Warn($text) { Write-Host "WARN $text" }

Write-Host "platform-smoke: Windows $([System.Environment]::OSVersion.VersionString)"
Write-Host "binary: $Binary"

if (Test-Path $Binary) { Pass "binary exists" } else { Fail "binary missing" }

foreach ($tool in @("ffmpeg", "ffplay")) {
    if (Get-Command $tool -ErrorAction SilentlyContinue) { Pass "$tool available" }
    else { Warn "$tool missing: voice messages/playback may be unavailable" }
}

$ConfigDir = Join-Path $env:APPDATA "discord-gpui"
try {
    New-Item -ItemType Directory -Force -Path $ConfigDir | Out-Null
    $Probe = Join-Path $ConfigDir ".smoke-write"
    Set-Content -Path $Probe -Value "ok"
    Remove-Item $Probe -Force
    Pass "config directory writable: $ConfigDir"
} catch {
    Fail "config directory not writable: $ConfigDir"
}

try {
    $Health = Invoke-WebRequest -UseBasicParsing -TimeoutSec 2 http://127.0.0.1:8080/api/v1/health
    if ($Health.StatusCode -eq 200) { Pass "backend health reachable" }
} catch {
    Warn "backend not reachable at 127.0.0.1:8080 (expected if not started)"
}

Write-Host ""
Write-Host "Manual checklist (platform owner):"
Write-Host "  - launch app and sign in with a real session"
Write-Host "  - microphone capture + mic test playback"
Write-Host "  - camera preview and video call"
Write-Host "  - screen share (system audio where supported)"
Write-Host "  - desktop notification click-through"
Write-Host "  - update check / installer launch"
Write-Host ""

exit $Fail
