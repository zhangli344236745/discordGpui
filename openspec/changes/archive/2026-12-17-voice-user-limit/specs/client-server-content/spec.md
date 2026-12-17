# Spec Delta

## ADDED Requirements

### Requirement: 语音频道人数上限界面

客户端 SHALL 展示并允许有权限的管理员编辑语音/Stage 频道人数上限。

#### Scenario: 频道菜单编辑

- **WHEN** 管理员右键语音/Stage 频道并点击「设置人数上限」
- **THEN** 打开弹层预填当前上限，可输入 0–99 并保存

#### Scenario: 非法输入

- **WHEN** 输入非整数或超出 0–99
- **THEN** 弹层保持打开并显示提示

#### Scenario: 保存失败回滚

- **WHEN** 保存人数上限的请求失败
- **THEN** 恢复原来的本地上限并提示错误

#### Scenario: 频道行展示

- **WHEN** 语音/Stage 频道人数上限大于 0
- **THEN** 侧栏与收藏行在该频道旁显示人数上限标签
