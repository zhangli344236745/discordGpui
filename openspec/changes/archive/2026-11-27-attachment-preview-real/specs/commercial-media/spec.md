# Spec Delta

## ADDED Requirements

### Requirement: 附件真实预览

附件预览弹层 SHALL 使用附件 URL 展示原图或文件信息；有 URL 时 MUST 支持打开与复制链接，
无 URL 的本地演示附件 MUST 明确提示而不是伪装下载。

#### Scenario: 图片附件

- **WHEN** 打开带 `url` 的图片附件
- **THEN** 弹层显示原图（等比、最大高度 320px），并提供「打开原文件」「复制链接」

#### Scenario: 文件附件

- **WHEN** 打开非图片附件
- **THEN** 显示文件图标与说明，可打开原文件或复制链接

#### Scenario: 本地演示附件

- **WHEN** 附件 URL 为空
- **THEN** 显示「没有可访问的文件地址」，按钮回退为复制文件名

#### Scenario: 加载中

- **WHEN** 图片尚未加载完成
- **THEN** 显示加载提示，完成后自动替换为图片
