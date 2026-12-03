# Spec Delta

## ADDED Requirements

### Requirement: 语音消息自动转录

语音消息 SHALL 支持通过可配置 STT 服务转写为文字，并缓存结果。

#### Scenario: 已配置服务

- **WHEN** 用户点击语音卡片的「转写」
- **THEN** 服务端调用 STT 并返回文本，卡片显示转录内容

#### Scenario: 缓存命中

- **WHEN** 同一语音再次转写
- **THEN** 直接返回已缓存文本，不重复调用外部服务

#### Scenario: 未配置

- **WHEN** 缺少 `STT_BASE_URL` 或 `STT_API_KEY`
- **THEN** 返回 501，客户端提示未配置转录服务

#### Scenario: 非语音

- **WHEN** 对非语音消息请求转写
- **THEN** 返回 400

#### Scenario: 越权

- **WHEN** 用户无权限访问该消息
- **THEN** 返回 404

#### Scenario: 实时同步

- **WHEN** 转录成功
- **THEN** 频道/私信/群组收到对应消息更新事件

#### Scenario: 私信与群组

- **WHEN** 对私信或群组语音转写
- **THEN** 与频道行为一致
