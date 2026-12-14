# Spec Delta

## ADDED Requirements

### Requirement: 服务器菜单文件夹快捷切换

客户端 SHALL 在服务器菜单中提供文件夹快捷切换。

#### Scenario: 查看归属

- **WHEN** 打开服务器菜单
- **THEN** 当前服务器所属文件夹高亮，未分组时「未分组」高亮

#### Scenario: 移动到文件夹

- **WHEN** 点击某个文件夹芯片
- **THEN** 当前服务器立即加入该文件夹

#### Scenario: 移出

- **WHEN** 点击「未分组」
- **THEN** 当前服务器移出所在文件夹

#### Scenario: 没有文件夹

- **WHEN** 还没有创建文件夹
- **THEN** 菜单显示创建提示

#### Scenario: 同步失败

- **WHEN** 移动请求失败
- **THEN** 恢复原归属并在菜单内提示
