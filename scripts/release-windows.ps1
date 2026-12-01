# Windows 发布产物：release exe + zip + 更新清单。
# 用法：pwsh scripts/release-windows.ps1 [-OutDir dist-windows] [-Voice 0|1]
param(
  [string]$OutDir = "dist-windows",
  [string]$Voice = "0"
)
$ErrorActionPreference = "Stop"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$VersionLine = Select-String -Path (Join-Path $Root "Cargo.toml") -Pattern '^version = "(.*)"' | Select-Object -First 1
$Version = if ($VersionLine) { $VersionLine.Matches[0].Groups[1].Value } else { "0.1.0" }
$Arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "aarch64" } else { "x86_64" }
$Out = Join-Path $Root $OutDir
$AppDir = Join-Path $Out "discord-gpui-$Version-windows-$Arch"

Push-Location $Root
try {
  Write-Host "==> 构建 Windows（arch=$Arch, voice=$Voice）"
  if ($Voice -eq "1") {
    cargo build --release --features voice-livekit
  } else {
    cargo build --release
  }
  $Bin = Join-Path $Root "target/release/discord-gpui.exe"
  if (!(Test-Path $Bin)) { throw "missing $Bin" }

  if (Test-Path $AppDir) { Remove-Item -Recurse -Force $AppDir }
  New-Item -ItemType Directory -Force -Path $AppDir | Out-Null
  Copy-Item $Bin (Join-Path $AppDir "discord-gpui.exe")
  @"
运行：discord-gpui.exe
说明：离线/演示模式可用；配置 DISCORD_API_BASE 指向后端。
"@ | Set-Content (Join-Path $AppDir "README.txt") -Encoding UTF8

  $Archive = Join-Path $Out "discord-gpui-$Version-windows-$Arch.zip"
  if (Test-Path $Archive) { Remove-Item $Archive -Force }
  Compress-Archive -Path $AppDir -DestinationPath $Archive
  $Hash = (Get-FileHash $Archive -Algorithm SHA256).Hash.ToLower()
  $Size = (Get-Item $Archive).Length
  $Base = $env:RELEASE_BASE_URL
  $File = Split-Path $Archive -Leaf
  $Url = if ($Base) { "$($Base.TrimEnd('/'))/$File" } else { $File }
  $Manifest = @{
    version = $Version
    notes = if ($env:RELEASE_NOTES) { $env:RELEASE_NOTES } else { "" }
    published_at = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    minimum_os = "Windows 10"
    platforms = @{
      "windows-$Arch" = @{ url = $Url; sha256 = $Hash; size = $Size }
    }
  }
  $Manifest | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $Out "releases.json") -Encoding UTF8
  Write-Host "==> 完成"
  Write-Host "zip: $Archive"
  Write-Host "manifest: $(Join-Path $Out 'releases.json')"
  Write-Host "sha256: $Hash"
} finally {
  Pop-Location
}
