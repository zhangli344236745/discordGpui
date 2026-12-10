#!/usr/bin/env bash
# 检查 discord-gpui 自身的编译告警：cargo check 与测试目标均不得出现 warning。
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

check_target() {
  cargo "$@" --message-format=json 2>/dev/null | python3 -c '
import json
import sys

warnings = []
for line in sys.stdin:
    line = line.strip()
    if not line.startswith("{"):
        continue
    try:
        message = json.loads(line)
    except json.JSONDecodeError:
        continue
    if message.get("reason") != "compiler-message":
        continue
    target = message.get("target") or {}
    if target.get("name") != "discord-gpui":
        continue
    payload = message.get("message") or {}
    if payload.get("level") != "warning":
        continue
    warnings.append(payload.get("rendered") or payload.get("message", ""))

if warnings:
    sys.stdout.write("".join(warnings))
    raise SystemExit(1)
'
}

check_target check
check_target test --no-run
echo "cargo warnings: none"
