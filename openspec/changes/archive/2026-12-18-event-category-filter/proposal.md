# Proposal

## Why

日程面板只支持按状态、搜索词筛选，活动数量多时无法只看社区/语音/游戏等某一分类；分类标签在创建表单也未接入英文翻译。

## What Changes

- 日程面板新增分类筛选 chip 行：全部分类 / 各活动分类；与状态筛选、搜索词叠加生效，并隐藏当前分类无结果的空态。
- 状态计数（即将开始/进行中/已结束/我报名的/我签到的/我发起的）按当前分类范围重新统计。
- 切换服务器、演示重置时清除分类筛选；分类名称接入中英文翻译（创建表单同步）。
- 更新 OpenSpec 与 roadmap，并补充纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：日程活动按分类筛选与分类计数。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
