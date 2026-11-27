# Spec Delta

## ADDED Requirements

### Requirement: 附件保存到本地

附件预览 SHALL 支持把附件下载并保存到用户选择的位置；下载中 MUST 显示状态，失败 MUST 提示且可重试。

#### Scenario: 保存成功

- **WHEN** 用户在图片/文件预览中点击「保存到本地」并选择路径
- **THEN** 文件写入该路径，预览显示「已保存到 …」

#### Scenario: 下载失败

- **WHEN** 附件 URL 请求失败
- **THEN** 显示失败提示，预览保持打开，可再次点击

#### Scenario: 取消保存

- **WHEN** 下载完成后用户在保存对话框取消
- **THEN** 不写文件，不显示错误

#### Scenario: 本地演示附件

- **WHEN** 附件 URL 为空
- **THEN** 不显示保存按钮，并提示没有可下载地址
