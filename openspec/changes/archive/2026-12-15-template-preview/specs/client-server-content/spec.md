# Spec Delta

## ADDED Requirements

### Requirement: 模板码预览

客户端 SHALL 在新建服务器弹层预览模板码对应结构。

#### Scenario: 触发预览

- **WHEN** 输入模板码并点「预览模板」或按 Enter
- **THEN** 展示分类与频道结构

#### Scenario: 修改模板码

- **WHEN** 模板码变化
- **THEN** 清空旧预览

#### Scenario: 无效码

- **WHEN** 模板码不存在或已删除
- **THEN** 显示错误提示且不展示旧预览

#### Scenario: 离线

- **WHEN** 离线点击预览
- **THEN** 提示需要联网
