//! 麦克风测试会话：macOS 走原生进程内采集，其他平台回退 ffmpeg。

use std::path::PathBuf;
use std::time::Instant;

use async_channel::Receiver;

#[cfg(not(all(feature = "voice-livekit", target_os = "macos")))]
use crate::voice::record::Recorder;

pub struct MicCaptureSession {
    #[cfg(all(feature = "voice-livekit", target_os = "macos"))]
    native: crate::voice::mic::MicSession,
    #[cfg(not(all(feature = "voice-livekit", target_os = "macos")))]
    recorder: Recorder,
    path: PathBuf,
    started: Instant,
}

impl MicCaptureSession {
    /// 开始麦克风测试；返回会话与实时电平通道。
    pub fn start() -> Result<(Self, Receiver<u8>), String> {
        Self::start_with_gain(100)
    }

    /// 开始录音并指定 ffmpeg 回退路径的输入增益；原生采集在 WAV 转码时应用。
    pub fn start_with_gain(_gain: u8) -> Result<(Self, Receiver<u8>), String> {
        #[cfg(all(feature = "voice-livekit", target_os = "macos"))]
        {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_millis())
                .unwrap_or_default();
            let path = std::env::temp_dir().join(format!("dgpui-mictest-{stamp}.wav"));
            let (native, levels) = crate::voice::mic::start(&path)?;
            return Ok((
                Self {
                    native,
                    path,
                    started: Instant::now(),
                },
                levels,
            ));
        }
        #[cfg(not(all(feature = "voice-livekit", target_os = "macos")))]
        {
            let recorder = Recorder::start_with_gain(_gain)?;
            let levels = recorder.levels();
            let path = recorder.path().to_path_buf();
            Ok((
                Self {
                    recorder,
                    path,
                    started: Instant::now(),
                },
                levels,
            ))
        }
    }

    pub fn path(&self) -> &std::path::PathBuf {
        &self.path
    }

    pub fn stop(self) -> Result<(PathBuf, u32), String> {
        let duration = self.started.elapsed().as_millis().min(600_000) as u32;
        #[cfg(not(all(feature = "voice-livekit", target_os = "macos")))]
        let _ = duration;
        #[cfg(all(feature = "voice-livekit", target_os = "macos"))]
        {
            self.native.stop();
            if duration < 300 {
                let _ = std::fs::remove_file(&self.path);
                return Err("录音太短".into());
            }
            let size = std::fs::metadata(&self.path)
                .map(|meta| meta.len())
                .unwrap_or(0);
            if size < 100 {
                let _ = std::fs::remove_file(&self.path);
                return Err("没有录到声音；请检查麦克风权限与输入设备".into());
            }
            Ok((self.path, duration))
        }
        #[cfg(not(all(feature = "voice-livekit", target_os = "macos")))]
        {
            self.recorder.stop()
        }
    }
}
