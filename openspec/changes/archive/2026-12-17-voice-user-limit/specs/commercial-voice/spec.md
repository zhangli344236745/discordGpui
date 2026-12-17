# Spec Delta

## ADDED Requirements

### Requirement: 语音频道人数上限

服务端 SHALL 支持语音/Stage 频道设置 0–99 的人数上限并在加入时校验。

#### Scenario: 设置与清空

- **WHEN** 管理员 PATCH 语音或 Stage 频道的 `user_limit`（0–99）
- **THEN** 保存并返回新的 `user_limit`；0 表示不限制

#### Scenario: 非语音频道拒绝

- **WHEN** 对文字/论坛频道设置非零 `user_limit`，或创建时对非语音频道传入非零上限
- **THEN** 返回 400

#### Scenario: 超出范围

- **WHEN** `user_limit` 小于 0 或大于 99
- **THEN** 返回 422

#### Scenario: 满员拒绝

- **WHEN** 房间当前参与人数达到上限且新用户请求加入
- **THEN** 返回 409 `CONFLICT`，不创建参与者记录

#### Scenario: 重连不占新名额

- **WHEN** 已在房间内的成员再次请求加入以刷新 token
- **THEN** 即使房间已满也成功返回

#### Scenario: 离开后释放名额

- **WHEN** 已满房间中的成员离开
- **THEN** 其他成员可以加入
