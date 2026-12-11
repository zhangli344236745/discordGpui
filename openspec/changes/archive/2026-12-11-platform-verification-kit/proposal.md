# Proposal

## Why

Windows/Linux 实机验收是当前主要外部阻塞项；缺少统一脚本与清单，平台验收容易漏项或口径不一。

## What Changes

- 新增 `scripts/platform-smoke.sh` 与 `scripts/platform-smoke.ps1`：
  - 检查可执行文件、媒体工具、配置目录与后端健康；
  - Linux 额外检查共享库。
- 新增 `docs/platform-verification.md`：
  - 自动化命令；
  - 人工验收表；
  - 记录模板与当前状态。
- 不新增业务代码或接口。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：目标平台验收工具与清单。

## Impact

- **脚本**：`scripts/platform-smoke.sh`、`scripts/platform-smoke.ps1`。
- **文档**：`docs/platform-verification.md`。
- **验证**：脚本语法与本地运行、`cargo test`、`client-e2e.sh`、`openspec validate --all --strict`。
