#!/usr/bin/env bash
# 本地质量门禁：与 .github/workflows/ci.yml 对齐，提交前一次跑完。
# 用法：./scripts/ci-local.sh [--full]
#   --full 额外执行真实音视频构建与客户端 e2e（较慢，需要 macOS 图形环境）。
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
FULL=0
if [ "${1:-}" = "--full" ]; then
  FULL=1
fi

step() {
  printf '\n==> %s\n' "$*"
}

SERVER="$ROOT/server"
if [ -x "$SERVER/.venv/bin/ruff" ]; then
  RUFF="$SERVER/.venv/bin/ruff"
  PYTEST="$SERVER/.venv/bin/pytest"
  ALEMBIC="$SERVER/.venv/bin/alembic"
else
  RUFF="uv run ruff"
  PYTEST="uv run pytest"
  ALEMBIC="uv run alembic"
fi

run_server() {
  local command="$1"
  shift
  if [[ "$command" == */* ]]; then
    (cd "$SERVER" && "$command" "$@")
  else
    (cd "$SERVER" && $command "$@")
  fi
}

step "后端 ruff"
run_server "$RUFF" check app tests

step "后端 pytest"
run_server "$PYTEST" -q

step "迁移全链回滚（sqlite 临时库）"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
export DATABASE_URL="sqlite+aiosqlite:///$TMP_DIR/ci.db"
run_server "$ALEMBIC" upgrade head
run_server "$ALEMBIC" downgrade base
run_server "$ALEMBIC" upgrade head
unset DATABASE_URL

step "OpenSpec 严格校验"
(
  cd "$ROOT"
  env -u http_proxy -u https_proxy -u HTTP_PROXY -u HTTPS_PROXY \
    npx --yes @fission-ai/openspec@2.2.0 validate --all --strict
)

step "cargo check"
(cd "$ROOT" && cargo check --quiet)

step "客户端告警门禁"
"$ROOT/scripts/check-warnings.sh"

step "cargo test"
(cd "$ROOT" && cargo test --quiet)

if [ "$FULL" = "1" ]; then
  step "真实音视频构建"
  "$ROOT/scripts/build-voice.sh"
  step "客户端 e2e"
  (cd "$ROOT" && SKIP_BUILD=1 ./scripts/client-e2e.sh)
fi

printf '\n全部质量门禁通过。\n'
