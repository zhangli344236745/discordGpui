# Proposal

## Why

当前客户端只能检查版本并打开下载页，用户仍需手动下载、挂载、拖入应用；桌面产品需要更顺滑的更新体验。

## What Changes

- 客户端在「检查更新」后提供「下载并安装」。
- 下载更新包并流式计算 sha256，与发布清单比对；不匹配立即删除。
- macOS 支持 DMG/ZIP：
  - 挂载/解压后找到 `.app`；
  - 备份当前 bundle，复制新版本；
  - 复制失败回滚；
  - 提示重启客户端生效。
- 非 macOS 或包格式不支持时提示手动下载。
- 继续保留 `releases.json` 与版本检查接口。

**BREAKING**：无。新增可选自动安装行为。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-deployment`：客户端下载、校验与自动安装更新。

## Impact

- **客户端**：新增 `update.rs`、设置页下载并安装按钮、sha2 依赖。
- **验证**：cargo test、build-voice、client-e2e。
