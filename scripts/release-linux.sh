#!/usr/bin/env bash
# Linux 发布产物：release 二进制 + .desktop + 图标 + tar.gz + 更新清单。
#
# 用法：scripts/release-linux.sh [输出目录]
# 环境变量：
#   VOICE=0|1         是否带 voice-livekit，默认 0（需目标平台可构建）
#   RELEASE_BASE_URL  下载地址前缀
#   RELEASE_NOTES     版本说明
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-$ROOT/dist-linux}"
VOICE="${VOICE:-0}"
ARCH="$(uname -m)"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
VERSION="${VERSION:-0.1.0}"
APP_DIR="$OUT_DIR/discord-gpui-$VERSION-linux-$ARCH"
BIN="$ROOT/target/release/discord-gpui"

cd "$ROOT"
echo "==> 构建 Linux（arch=${ARCH}, voice=${VOICE}）"
if [ "$VOICE" = "1" ]; then
  cargo build --release --features voice-livekit
else
  cargo build --release
fi
[ -x "$BIN" ] || { echo "missing $BIN" >&2; exit 1; }

rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/bin" "$APP_DIR/share/applications" \
  "$APP_DIR/share/icons/hicolor/scalable/apps"
cp "$BIN" "$APP_DIR/bin/discord-gpui"
cp "$ROOT/assets/discord-gpui.svg" \
  "$APP_DIR/share/icons/hicolor/scalable/apps/discord-gpui.svg"
cat >"$APP_DIR/share/applications/discord-gpui.desktop" <<DESKTOP
[Desktop Entry]
Name=Discord GPUI
Comment=Discord-style community client
Exec=discord-gpui
Icon=discord-gpui
Terminal=false
Type=Application
Categories=Network;InstantMessaging;
DESKTOP
cat >"$APP_DIR/README.txt" <<'README'
运行：./bin/discord-gpui
安装：将 bin/discord-gpui 复制到 PATH，图标与 .desktop 放到对应 share 目录。
README

ARCHIVE="$OUT_DIR/discord-gpui-$VERSION-linux-$ARCH.tar.gz"
tar -C "$OUT_DIR" -czf "$ARCHIVE" "$(basename "$APP_DIR")"
SHA256="$(sha256sum "$ARCHIVE" 2>/dev/null | awk '{print $1}' || shasum -a 256 "$ARCHIVE" | awk '{print $1}')"
SIZE="$(stat -c%s "$ARCHIVE" 2>/dev/null || stat -f%z "$ARCHIVE")"
FILE_NAME="$(basename "$ARCHIVE")"
if [ -n "${RELEASE_BASE_URL:-}" ]; then
  DOWNLOAD_URL="${RELEASE_BASE_URL%/}/$FILE_NAME"
else
  DOWNLOAD_URL="$FILE_NAME"
fi

RELEASE_VERSION="$VERSION" RELEASE_NOTES="${RELEASE_NOTES:-}" \
RELEASE_ARTIFACT_URL="$DOWNLOAD_URL" RELEASE_SHA="$SHA256" RELEASE_SIZE="$SIZE" \
RELEASE_ARCH="$ARCH" python3 - "$OUT_DIR/releases.json" <<'PY'
import json
import os
import sys
from datetime import UTC, datetime

manifest = {
    "version": os.environ["RELEASE_VERSION"],
    "notes": os.environ.get("RELEASE_NOTES", ""),
    "published_at": datetime.now(UTC).isoformat().replace("+00:00", "Z"),
    "minimum_os": "Linux",
    "platforms": {
        f"linux-{os.environ['RELEASE_ARCH']}": {
            "url": os.environ["RELEASE_ARTIFACT_URL"],
            "sha256": os.environ["RELEASE_SHA"],
            "size": int(os.environ["RELEASE_SIZE"]),
        }
    },
}
with open(sys.argv[1], "w", encoding="utf-8") as handle:
    json.dump(manifest, handle, ensure_ascii=False, indent=2)
    handle.write("\n")
PY
echo "==> 完成"
echo "tar.gz: $ARCHIVE"
echo "manifest: $OUT_DIR/releases.json"
echo "sha256: $SHA256"
