# Design

- 使用 GitHub 托管 runner，与 release 分离：PR/push 只做编译检查，不产出安装包。
- Linux 依赖沿用 release 列表，并补充：
  - `libxcb-shape0-dev`、`libxcb-xfixes0-dev`；
  - `libvulkan-dev`、`libgl1-mesa-dev`。
- Windows 不需要额外系统包，直接 `cargo check`。
- `fail-fast: false`，两个平台都跑完再汇报。
- 不启用 voice-livekit：macOS 专属采集代码不在 Linux/Windows 编译范围，保持发布默认。

## 取舍

- 编译通过不等于实机可用；键鼠、通知、音频设备仍需目标平台验收。
- 不在 CI 中运行 GUI e2e，避免无显示环境不稳定。
