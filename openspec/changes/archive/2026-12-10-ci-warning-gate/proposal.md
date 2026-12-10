# Proposal

## Why

编译告警清理后没有回归门禁，后续改动可能重新引入告警；CI 需要自动阻止。

## What Changes

- 新增 `scripts/check-warnings.sh`：
  - 解析 `cargo check` 与 `cargo test --no-run` 的 JSON 诊断；
  - 只检查 `discord-gpui` 目标；
  - 有 warning 时打印并返回非零。
- macOS 客户端 CI 在 Check 后新增 Warnings 步骤。
- 清理测试模块遗留的未使用导入。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：CI 零告警门禁。

## Impact

- **CI**：`.github/workflows/ci.yml`。
- **脚本**：`scripts/check-warnings.sh`。
- **客户端**：`src/i18n.rs` 测试导入。
- **验证**：脚本本地通过、`cargo test`、`client-e2e.sh`、`openspec validate --all --strict`。
