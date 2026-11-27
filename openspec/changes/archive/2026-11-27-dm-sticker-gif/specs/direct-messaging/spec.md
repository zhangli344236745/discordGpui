# Spec Delta

## ADDED Requirements

### Requirement: 私信贴纸与 GIF

系统 SHALL 允许私信消息引用目录中的贴纸或 GIF，校验后写入 payload；未知 id MUST 返回 404，
附件与贴纸/GIF MUST 互斥。

#### Scenario: 发送贴纸

- **WHEN** 用户向私信发送 `sticker_id=laugh`
- **THEN** 返回 `type=sticker`，`payload.sticker.url` 指向该贴纸

#### Scenario: 发送 GIF

- **WHEN** 用户向私信发送 `gif_id=party`
- **THEN** 返回 `type=gif`，`payload.gif.title` 为「庆祝」

#### Scenario: 未知 id

- **WHEN** 贴纸 id 不在目录中
- **THEN** 返回 404，不创建消息

#### Scenario: 内容互斥

- **WHEN** 同时提交附件与贴纸
- **THEN** 返回 400 `VALIDATION_ERROR`
