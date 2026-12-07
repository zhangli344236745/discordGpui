# Design

## 裁剪

`ffmpeg -y -loglevel quiet -i <source> -ss <seconds> -vn -c:a libopus -b:a 96k <target>`

- `-ss` 作为输出选项，解码到目标时间点，避免关键帧误差；
- Opus 输出控制临时文件体积；
- 目标路径按 URL + 起始毫秒哈希，重复定位可复用。

## 播放

- 裁剪成功：播放临时文件，不再传 `-ss`；
- 失败：回退直接 ffplay + `-ss`；
- 播放结束后删除临时文件；
- 倍速仍由 ffplay atempo 处理。

## 取舍

- 每次定位重新解码到目标位置，长音频会有短暂延迟；
- 不内置音频解码器；
- 不保证跨平台样本对齐，依赖 ffmpeg 版本。
