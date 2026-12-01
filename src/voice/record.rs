//! 语音消息录制：macOS 上用 ffmpeg 采集默认输入并编码为 m4a。

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Instant;

/// 根据平台或 `DGPUI_VOICE_INPUT` 生成 ffmpeg 输入参数。
/// 覆盖格式：`avfoundation|:0`、`dshow|audio=Microphone`、`pulse|default`、`alsa|default`。
pub fn input_args_for(platform: &str, override_spec: Option<&str>) -> Result<Vec<String>, String> {
    if let Some(spec) = override_spec.filter(|value| !value.trim().is_empty()) {
        let Some((format, device)) = spec.split_once('|') else {
            return Err("DGPUI_VOICE_INPUT 需为 格式|设备".into());
        };
        if format.trim().is_empty() || device.trim().is_empty() {
            return Err("DGPUI_VOICE_INPUT 需为 格式|设备".into());
        }
        return Ok(vec![
            "-f".into(),
            format.trim().into(),
            "-i".into(),
            device.trim().into(),
        ]);
    }
    let (format, device) = match platform {
        "macos" => ("avfoundation", ":0"),
        "windows" => ("dshow", "audio=Microphone"),
        _ => ("pulse", "default"),
    };
    Ok(vec![
        "-f".into(),
        format.into(),
        "-i".into(),
        device.into(),
    ])
}

pub struct Recorder {
    child: Child,
    path: PathBuf,
    started: Instant,
}

impl Recorder {
    pub fn start() -> Result<Self, String> {
        let override_spec = std::env::var("DGPUI_VOICE_INPUT").ok();
        let input = input_args_for(std::env::consts::OS, override_spec.as_deref())?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_millis())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!("dgpui-voice-{stamp}.m4a"));
        let mut command = Command::new("ffmpeg");
        command.args(["-y", "-loglevel", "error"]);
        command.args(&input);
        command.args([
            "-t",
            "300",
            "-c:a",
            "aac",
            "-b:a",
            "64k",
        ]);
        command
            .arg(&path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = command
            .spawn()
            .map_err(|error| format!("无法启动录音：{error}"))?;
        Ok(Self {
            child,
            path,
            started: Instant::now(),
        })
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


#[cfg(test)]
mod tests {
    use super::input_args_for;

    #[test]
    fn platform_defaults() {
        assert_eq!(input_args_for("macos", None).unwrap()[1], "avfoundation");
        assert_eq!(input_args_for("windows", None).unwrap()[1], "dshow");
        assert_eq!(input_args_for("linux", None).unwrap()[1], "pulse");
    }

    #[test]
    fn override_spec_parses() {
        let args = input_args_for("linux", Some("alsa|default")).unwrap();
        assert_eq!(args, vec!["-f", "alsa", "-i", "default"]);
        assert!(input_args_for("linux", Some("bad")).is_err());
    }
}
