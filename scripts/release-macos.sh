#!/usr/bin/env bash
# macOS 发布产物：release 构建 + .app bundle + 可选 strip / DMG + zip。
#
# 用法：
#   scripts/release-macos.sh [输出目录]
#
# 环境变量：
#   VOICE=1|0        是否带真实音视频（voice-livekit），默认 1
#   STRIP=1|0        是否 strip -x 减小体积，默认 1
#   DMG=1|0          是否额外生成压缩 DMG，默认 0
#   SIGN_IDENTITY    codesign 身份；默认 "-"（ad-hoc），正式分发可填 "Developer ID Application: ..."
#   AUTO_DOWNLOAD=1  webrtc 缓存缺失时自动下载（转发给 build-voice.sh）
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-$ROOT/dist}"
APP_NAME="Discord GPUI"
BUNDLE_ID="workbuddy.discord-gpui"
VOICE="${VOICE:-1}"
STRIP="${STRIP:-1}"
DMG="${DMG:-0}"
SIGN_IDENTITY="${SIGN_IDENTITY:--}"
ARCH="$(uname -m)"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
VERSION="${VERSION:-0.1.0}"

cd "$ROOT"

echo "==> 构建（arch=${ARCH}, voice=${VOICE}）"
if [ "$VOICE" = "1" ]; then
  AUTO_DOWNLOAD="${AUTO_DOWNLOAD:-0}" "$ROOT/scripts/build-voice.sh" --release
else
  cargo build --release
fi
BIN="$ROOT/target/release/discord-gpui"
[ -x "$BIN" ] || { echo "missing $BIN" >&2; exit 1; }

APP_ROOT="$OUT_DIR/$APP_NAME.app"
CONTENTS="$APP_ROOT/Contents"
rm -rf "$APP_ROOT"
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Resources"
cp "$BIN" "$CONTENTS/MacOS/discord-gpui"

if [ "$STRIP" = "1" ]; then
  echo "==> strip -x"
  strip -x "$CONTENTS/MacOS/discord-gpui"
fi

cat >"$CONTENTS/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$APP_NAME</string>
  <key>CFBundleDisplayName</key><string>$APP_NAME</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleExecutable</key><string>discord-gpui</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.social-networking</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>语音频道与私信通话需要使用麦克风。</string>
  <key>NSCameraUsageDescription</key><string>视频通话需要使用摄像头。</string>
  <key>NSLocalNetworkUsageDescription</key><string>连接本地开发服务器需要访问本地网络。</string>
  <key>NSAppTransportSecurity</key>
  <dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict>
</plist>
PLIST

echo "==> 签名（${SIGN_IDENTITY}）"
if [ "$SIGN_IDENTITY" = "-" ]; then
  codesign --force --deep --sign - "$APP_ROOT" >/dev/null 2>&1 \
    || echo "codesign skipped (无签名环境)"
else
  codesign --force --deep --options runtime --timestamp --sign "$SIGN_IDENTITY" "$APP_ROOT"
fi

STAMP="$(date -u +%Y%m%d%H%M%S)"
SUFFIX=""
[ "$VOICE" = "1" ] && SUFFIX="-voice"
ZIP="$OUT_DIR/discord-gpui-macos-$ARCH$SUFFIX-$STAMP.zip"
ditto -c -k --keepParent "$APP_ROOT" "$ZIP" 2>/dev/null || zip -r -q "$ZIP" "$APP_ROOT"

DMG_PATH=""
if [ "$DMG" = "1" ]; then
  echo "==> DMG"
  DMG_PATH="$OUT_DIR/discord-gpui-macos-$ARCH$SUFFIX-$STAMP.dmg"
  hdiutil create -volname "$APP_NAME" -srcfolder "$APP_ROOT" -ov -format UDZO "$DMG_PATH" >/dev/null
fi

echo "==> 完成"
echo "bundle: $APP_ROOT ($(du -sh "$APP_ROOT" | awk '{print $1}'))"
echo "archive: $ZIP ($(ls -lh "$ZIP" | awk '{print $5}'))"
if [ -n "$DMG_PATH" ]; then
  echo "dmg: $DMG_PATH ($(ls -lh "$DMG_PATH" | awk '{print $5}'))"
fi
echo "架构: $ARCH / 语音: $VOICE / strip: $STRIP / 版本: $VERSION"
echo "验证：全新环境解压后双击启动 → 登录页可登录（DISCORD_API_BASE 指向后端）。"
