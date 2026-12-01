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
                    "300",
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
        let duration = self.started.elapsed().as_millis().min(300_000) as u32;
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


/// 从音频文件计算 32 段 0-100 波形（RMS，按最大值归一化）。
pub fn waveform(path: &std::path::Path, buckets: usize) -> Vec<u8> {
    let buckets = buckets.clamp(8, 64);
    let output = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-i",
            path.to_str().unwrap_or_default(),
            "-f",
            "s16le",
            "-ac",
            "1",
            "-ar",
            "8000",
            "-",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() || output.stdout.len() < 4 {
        return Vec::new();
    }
    let samples: Vec<i16> = output
        .stdout
        .chunks_exact(2)
        .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();
    if samples.is_empty() {
        return Vec::new();
    }
    let per = samples.len().div_ceil(buckets);
    let mut peaks = Vec::with_capacity(buckets);
    for chunk in samples.chunks(per) {
        let sum: f64 = chunk
            .iter()
            .map(|sample| (*sample as f64) * (*sample as f64))
            .sum();
        peaks.push((sum / chunk.len() as f64).sqrt());
    }
    let max = peaks.iter().cloned().fold(0.0_f64, f64::max);
    if max <= 0.0 {
        return vec![0; peaks.len()];
    }
    peaks
        .into_iter()
        .map(|value| ((value / max) * 100.0).round().clamp(0.0, 100.0) as u8)
        .collect()
}
