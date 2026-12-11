#!/usr/bin/env bash
# 目标平台冒烟：检查可执行文件、媒体依赖、配置目录与后端连通性。
# 用法：scripts/platform-smoke.sh [二进制路径]
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${1:-$ROOT/target/release/discord-gpui}"
FAIL=0

say() { printf '%s\n' "$*"; }
ok() { printf 'PASS %s\n' "$*"; }
bad() { printf 'FAIL %s\n' "$*"; FAIL=1; }
warn() { printf 'WARN %s\n' "$*"; }

say "platform-smoke: $(uname -s) $(uname -m)"
say "binary: $BIN"

if [ -x "$BIN" ]; then
  ok "binary executable"
else
  bad "binary missing or not executable"
fi

if command -v file >/dev/null 2>&1 && [ -e "$BIN" ]; then
  file "$BIN"
fi

for tool in ffmpeg ffplay; do
  if command -v "$tool" >/dev/null 2>&1; then
    ok "$tool available"
  else
    warn "$tool missing: voice messages/playback may be unavailable"
  fi
done

CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/discord-gpui"
if mkdir -p "$CONFIG_DIR" 2>/dev/null && touch "$CONFIG_DIR/.smoke-write" 2>/dev/null; then
  rm -f "$CONFIG_DIR/.smoke-write"
  ok "config directory writable: $CONFIG_DIR"
else
  bad "config directory not writable: $CONFIG_DIR"
fi

if command -v curl >/dev/null 2>&1; then
  if curl --max-time 2 -fsS http://127.0.0.1:8080/api/v1/health >/dev/null 2>&1; then
    ok "backend health reachable"
  else
    warn "backend not reachable at 127.0.0.1:8080 (expected if not started)"
  fi
fi

if [ "$(uname -s)" = "Linux" ] && command -v ldd >/dev/null 2>&1 && [ -x "$BIN" ]; then
  if ldd "$BIN" 2>&1 | grep -q "not found"; then
    bad "missing shared libraries (see ldd output)"
    ldd "$BIN" | grep "not found" || true
  else
    ok "shared libraries resolved"
  fi
fi

say ""
say "Manual checklist (platform owner):"
say "  - launch app and sign in with a real session"
say "  - microphone capture + mic test playback"
say "  - camera preview and video call"
say "  - screen share (system audio where supported)"
say "  - desktop notification click-through"
say "  - update check / installer launch"
say ""

exit "$FAIL"
