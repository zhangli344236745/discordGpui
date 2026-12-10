# Design

- 使用 cargo JSON 诊断，避免依赖文本格式。
- 仅对 target name 为 `discord-gpui` 的编译消息判定，忽略依赖告警。
- 同时检查普通构建与测试目标，防止测试代码告警漏网。
- 本地与 CI 共用同一脚本。
