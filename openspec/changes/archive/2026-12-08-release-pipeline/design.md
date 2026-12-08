# Design

## 触发

- `workflow_dispatch`：手动构建，可选 voice；
- `push tags v*`：构建并发布 Release。

## 平台

- linux：ubuntu-22.04，安装 xkbcommon/wayland/x11/fontconfig/alsa 依赖，调用 release-linux.sh；
- windows：windows-latest，调用 release-windows.ps1；
- macos：macos-14，调用 release-macos.sh。

## 产物

artifacts 上传后，publish job 合并并创建 GitHub Release。

## 限制

- 默认 `VOICE=0`，因为 libwebrtc 需要目标平台预编译缓存；
- 不覆盖代码签名/公证密钥，正式发布需在仓库 secrets 配置；
- 实机安装与音视频验收仍需人工。
