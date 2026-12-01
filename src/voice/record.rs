//! 语音消息录制：macOS 上用 ffmpeg 采集默认输入并编码为 m4a。

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Instant;

pub struct Recorder {
    child: Child,
    path: PathBuf,
    started: Instant,
}

impl Recorder {
    pub fn start() -> Result<Self, String> {
        #[cfg(target_os = "macos")]
        {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_millis())
                .unwrap_or_default();
            let path = std::env::temp_dir().join(format!("dgpui-voice-{stamp}.m4a"));
            let child = Command::new("ffmpeg")
                .args([
                    "-y",
                    "-loglevel",
                    "error",
                    "-f",
                    "avfoundation",
                    "-i",
                    ":0",
                    "-t",
                    "60",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "64k",
                ])
                .arg(&path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|error| format!("无法启动录音：{error}"))?;
            Ok(Self {
                child,
                path,
                started: Instant::now(),
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            Err("当前平台暂不支持语音消息录制".into())
        }
    }

    pub fn stop(mut self) -> Result<(PathBuf, u32), String> {
        let duration = self.started.elapsed().as_millis().min(60_000) as u32;
        let _ = self.child.kill();
        let _ = self.child.wait();
        let failed = self.child.try_wait().ok().flatten().is_none();
        let size = std::fs::metadata(&self.path).map(|meta| meta.len()).unwrap_or(0);
        if size == 0 {
            return Err(if failed {
                "录音失败，请检查麦克风权限".into()
            } else {
                "没有录到声音".into()
            });
        }
        if duration < 400 {
            return Err("录音太短".into());
        }
        Ok((self.path, duration))
    }
}
