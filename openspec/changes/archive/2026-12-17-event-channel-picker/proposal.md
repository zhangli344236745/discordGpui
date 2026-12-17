# Proposal

## Why

创建活动表单的「落地频道」写死为「一般 / 闲聊 / 技术闲聊」三项循环，只适用于离线演示服务器；在线服务器频道名不同或无这些频道时，创建出的活动无法绑定真实频道，活动频道名也会丢失。

## What Changes

- 新增当前服务器可选落地频道列表：按分类顺序取真实频道（排除论坛），保留频道类型。
- 默认落地频道优先选择第一个语音/Stage 频道，否则选择第一个可用频道；打开创建表单、切换服务器或创建前自动校正为有效频道。
- 创建表单的频道选择按钮展示真实频道类型图标与名称，点击在当前服务器频道间循环；无可用频道时禁止创建并提示。
- 客户端创建活动前校验落地频道属于当前服务器；在线创建确保 `channel_id` 对应真实频道，本地创建写入真实频道名。
- 补充纯函数单元测试，更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：活动创建使用当前服务器的真实频道列表选择落地频道。

## Impact

- **服务端**：无接口变更（创建接口已校验 `channel_id` 归属服务器）。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
