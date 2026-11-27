# Spec Delta

## ADDED Requirements

### Requirement: 正文链接可点击

客户端 SHALL 在消息正文中识别 http(s) URL 并允许点击打开系统浏览器；识别边界 MUST 不把中文标点
或后续文本算进链接。

#### Scenario: 中文句子中的链接

- **WHEN** 消息为「看 https://example.com/a?b=1。然后」
- **THEN** 链接只包含 `https://example.com/a?b=1`，可点击打开

#### Scenario: 尾部标点

- **WHEN** 链接后紧跟英文句号/逗号
- **THEN** 标点不包含在 URL 内

#### Scenario: 非 http(s)

- **WHEN** 文本包含 `file://` 或普通单词
- **THEN** 按普通文本显示，不触发打开

#### Scenario: 与表情/提及共存

- **WHEN** 链接内部含 `:` 或 `@`
- **THEN** 整段 URL 优先消费，不拆成表情或提及
