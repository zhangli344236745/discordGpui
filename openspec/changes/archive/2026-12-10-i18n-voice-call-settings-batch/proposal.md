# Proposal

## Why

语音/视频、通话、屏幕共享、日程与部分设置页仍有无参数或条件式中文模板未接入翻译；英文界面会混入「正在呼叫」「设备：」「听众」等中文。

## What Changes

- 通话与视频：
  - 私信呼叫中、摄像头关闭、语音/视频通话标题；
  - 摄像头设备/画质/分辨率；
  - Stage 听众数；
  - 屏幕选择分组、选区提示。
- 日程与帮助：
  - 日程开始/持续、日程列表标题；
  - 帮助中心文档计数。
- 创建频道与设置：
  - 创建频道模板分类/频道数、创建说明；
  - 邀请使用次数/人数、邀请上限「不限」。
- 补充英文词条与回归测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：语音/通话与设置页动态文案英文化。

## Impact

- **客户端**：`src/ui/dm_call_panel.rs`、`camera_preview.rs`、`stage.rs`、`screen_picker.rs`、`screen_region_picker.rs`、`events_panel.rs`、`help_center.rs`、`create_dialog.rs`、`server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
