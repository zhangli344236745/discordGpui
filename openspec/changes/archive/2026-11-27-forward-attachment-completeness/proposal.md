# Proposal

## Why

转发接口此前只复制正文，附件、投票、贴纸/GIF 都会在转发后丢失；审计把「转发内容完整性」列为 P2。
用户转发一张带图消息时，接收方只能看到一行文字，属于明显的内容缺失。

## What Changes

- 频道→频道转发时：
  - 复制来源消息的全部附件文件到 `forward/{id}{suffix}`，并新建 `Attachment` 行绑定到转发消息；
    缩略图一并复制，源附件缺失时跳过该附件而不是失败。
  - 深拷贝投票（题目、选项、多选、结束状态），**不复制任何选票**，转发出去是一份新投票。
  - 保留 `payload` 中的 `sticker` / `gif`（当前仅演示数据使用），并写入
    `forward_attachment_count` 便于客户端/排查。
- 私信来源→频道转发同样复制其可见内容（私信暂无附件模型）。
- 频道→私信目标：私信当前没有附件模型，本轮仍只转发正文/贴纸/GIF，文档明确限制。

**BREAKING**：无。`payload` 只增加可选字段；附件是新增记录，不影响原消息。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：转发时附件复制与独立性。
- `content-tools`：投票转发语义（新投票、零票）。

## Impact

- **后端**：`server/app/api/v1/messages.py`（附件/投票复制辅助函数与转发分支）。
- **测试**：`server/tests/test_content.py` 新增转发附件与投票用例。
- **文档**：`docs/functional-gaps.md`。
- **客户端**：无需改动；转发消息的附件沿用现有附件卡片渲染。
- **验证**：`pytest`、`ruff`、`openspec validate --strict`。
