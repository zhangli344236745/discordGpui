# Proposal

## Why

CI 覆盖后端、客户端编译与测试，但缺少 OpenSpec 规格门禁；迁移回滚只降到固定旧版本，不能证明全链可回滚；本地也没有与 CI 等价的一键门禁。

## What Changes

- CI 新增 `specs` job：`openspec validate --all --strict`。
- 迁移检查改为 `upgrade head → downgrade base → upgrade head`。
- 新增 `scripts/ci-local.sh`：后端 ruff/pytest、迁移全链、OpenSpec、cargo check/告警/cargo test。
- `--full` 追加真实音视频构建与 `client-e2e.sh`。
- 更新运维文档与 README。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-deployment`：质量门禁与本地等价检查。

## Impact

- **CI**：`.github/workflows/ci.yml`。
- **脚本**：`scripts/ci-local.sh`。
- **文档**：`docs/operations.md`、`README.md`。
- **验证**：`scripts/ci-local.sh --full` 全量通过、YAML 解析通过、`bash -n` 通过、`openspec validate --all --strict`。
