# Proposal

## Why

开启隐藏原文后，想连续核对多条消息原文只能逐条点击；也缺少恢复全部隐藏的入口。

## What Changes

- 语言设置新增「全部展开原文」与「全部收起原文」。
- 全部展开作用于本次运行已加载的频道、私信、群组译文消息。
- 全部收起清空所有临时展开键。
- 新到达消息保持默认隐藏原文。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：译文原文批量展开/收起。

## Impact

- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
