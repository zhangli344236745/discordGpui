# Spec Delta

## ADDED Requirements

### Requirement: 共享控件文案翻译

客户端 SHALL 在共享菜单与表单/按钮控件内部翻译静态文案。

#### Scenario: 右键菜单

- **WHEN** 界面语言为 English
- **THEN** 频道/服务器/成员菜单项显示英文

#### Scenario: 设置表单

- **WHEN** 界面语言为 English
- **THEN** 表单标题与提示显示英文

#### Scenario: 设置按钮

- **WHEN** 界面语言为 English
- **THEN** 保存/导出/退出等按钮显示英文

#### Scenario: 动态内容

- **WHEN** 菜单项是好友分组名等用户内容
- **THEN** 原样显示，不参与翻译
