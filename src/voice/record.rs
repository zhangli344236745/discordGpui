//! 语音消息录制：macOS 上用 ffmpeg 采集默认输入并编码为 m4a。

use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use async_channel::Receiver;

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
    levels: Receiver<u8>,
    stderr: std::sync::Arc<std::sync::Mutex<String>>,
}

impl Drop for Recorder {
    /// 异常路径（关设置、切换页面）也要结束 ffmpeg，避免后台持续录音。
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 一段 16-bit PCM 的 0–100 音量。
pub fn level_from_pcm(bytes: &[u8]) -> u8 {
    if bytes.len() < 2 {
        return 0;
    }
    let mut sum = 0.0_f64;
    let mut count = 0usize;
    for chunk in bytes.chunks_exact(2) {
        let sample = i16::from_le_bytes([chunk[0], chunk[1]]) as f64;
        sum += sample * sample;
        count += 1;
    }
    if count == 0 {
        return 0;
    }
    ((sum / count as f64).sqrt() / 32768.0 * 140.0).clamp(0.0, 100.0) as u8
}

/// 语音消息录制滤镜链；把输入音量（0–100）转换为输出增益。
pub fn recording_filter(gain_percent: u8) -> String {
    let gain = gain_percent.min(100) as f32 / 100.0;
    format!("highpass=f=80,lowpass=f=8000,afftdn=nf=-25,dynaudnorm=f=150:g=15,volume={gain:.2}")
}

impl Recorder {
    #[cfg(test)]
    pub fn start() -> Result<Self, String> {
        Self::start_with_gain(100)
    }

    pub fn start_with_gain(gain_percent: u8) -> Result<Self, String> {
        let override_spec = std::env::var("DGPUI_VOICE_INPUT").ok();
        let input = input_args_for(std::env::consts::OS, override_spec.as_deref())?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_millis())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!("dgpui-voice-{stamp}.ogg"));
        let mut command = Command::new("ffmpeg");
        command.args(["-y", "-loglevel", "error"]);
        command.args(&input);
        let filter = recording_filter(gain_percent);
        command.args([
            "-t",
            "600",
            "-map",
            "0:a",
            "-af",
            filter.as_str(),
            "-c:a",
            "libopus",
            "-b:a",
            "64k",
            "-vbr",
            "on",
        ]);
        command.arg(&path);
        command.args([
            "-t",
            "600",
            "-map",
            "0:a",
            "-af",
            filter.as_str(),
            "-f",
            "s16le",
            "-ac",
            "1",
            "-ar",
            "8000",
            "-",
        ]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command
            .spawn()
            .map_err(|error| format!("无法启动录音：{error}"))?;
        let stderr_text = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        if let Some(mut stderr) = child.stderr.take() {
            let sink = stderr_text.clone();
            std::thread::Builder::new()
                .name("dgpui-voice-stderr".into())
                .spawn(move || {
                    use std::io::BufRead;
                    let reader = std::io::BufReader::new(&mut stderr);
                    for line in reader.lines().map_while(Result::ok) {
                        if let Ok(mut guard) = sink.lock() {
                            *guard = line;
                        }
                    }
                })
                .ok();
        }
        let (tx, rx) = async_channel::bounded(64);
        if let Some(mut stdout) = child.stdout.take() {
            std::thread::Builder::new()
                .name("dgpui-voice-levels".into())
                .spawn(move || {
                    let mut buffer = [0u8; 3200];
                    loop {
                        match stdout.read(&mut buffer) {
                            Ok(0) | Err(_) => return,
                            Ok(read) => {
                                let _ = tx.try_send(level_from_pcm(&buffer[..read]));
                            }
                        }
                    }
                })
                .ok();
        }
        Ok(Self {
            child,
            path,
            started: Instant::now(),
            levels: rx,
            stderr: stderr_text,
        })
    }

    pub fn levels(&self) -> Receiver<u8> {
        self.levels.clone()
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn stop(mut self) -> Result<(PathBuf, u32), String> {
        let duration = self.started.elapsed().as_millis().min(600_000) as u32;
        let _ = self.child.kill();
        let _ = self.child.wait();
        let failed = self.child.try_wait().ok().flatten().is_none();
        let size = std::fs::metadata(&self.path).map(|meta| meta.len()).unwrap_or(0);
        if size == 0 {
            let detail = self
                .stderr
                .lock()
                .ok()
                .map(|guard| guard.trim().to_string())
                .unwrap_or_default();
            let base = if failed {
                "录音失败，请检查麦克风权限"
            } else {
                "没有录到声音；请检查麦克风权限与输入设备"
            };
            return Err(if detail.is_empty() {
                base.into()
            } else {
                format!("{base}：{detail}")
            });
        }
        if duration < 400 {
            return Err("录音太短".into());
        }
        Ok((self.path.clone(), duration))
    }
}


/// 把原生采集的 WAV 转成上传用 Ogg Opus。
///
/// ffmpeg 只读文件，不访问麦克风，因此不受子进程 TCC 限制。
#[cfg(test)]
pub fn wav_to_ogg(wav: &std::path::Path) -> Result<PathBuf, String> {
    wav_to_ogg_with_gain(wav, 100)
}

pub fn wav_to_ogg_with_gain(
    wav: &std::path::Path,
    gain_percent: u8,
) -> Result<PathBuf, String> {
    let ogg = wav.with_extension("ogg");
    let _ = std::fs::remove_file(&ogg);
    let gain = gain_percent.min(100) as f32 / 100.0;
    let status = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(wav)
        .args(["-af", &format!("volume={gain:.2}")])
        .args(["-c:a", "libopus", "-b:a", "64k", "-vbr", "on"])
        .arg(&ogg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("无法启动音频转换：{error}"))?;
    if !status.success() {
        let _ = std::fs::remove_file(&ogg);
        return Err("音频转换失败".into());
    }
    let size = std::fs::metadata(&ogg).map(|meta| meta.len()).unwrap_or(0);
    if size == 0 {
        let _ = std::fs::remove_file(&ogg);
        return Err("音频转换结果为空".into());
    }
    let _ = std::fs::remove_file(wav);
    Ok(ogg)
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
    fn recording_filter_scales_input_gain() {
        assert!(super::recording_filter(80).ends_with("volume=0.80"));
        assert!(super::recording_filter(100).ends_with("volume=1.00"));
        assert!(super::recording_filter(200).ends_with("volume=1.00"));
        assert!(super::recording_filter(0).ends_with("volume=0.00"));
    }

    #[test]
    fn pcm_levels() {
        assert_eq!(super::level_from_pcm(&[]), 0);
        assert_eq!(super::level_from_pcm(&[0, 0, 0, 0]), 0);
        assert!(super::level_from_pcm(&[0x00, 0x40, 0x00, 0x40]) > 50);
    }

    #[test]
    #[ignore = "需要麦克风与 ffmpeg"]
    fn recorder_smoke() {
        let recorder = super::Recorder::start().expect("start recorder");
        std::thread::sleep(std::time::Duration::from_secs(2));
        let (path, duration) = recorder.stop().expect("stop recorder");
        assert!(duration >= 400);
        assert!(std::fs::metadata(&path).unwrap().len() > 0);
    }

    #[test]
    #[ignore = "需要 ffmpeg"]
    fn wav_to_ogg_smoke() {
        let wav = std::env::temp_dir().join(format!(
            "dgpui-wav-{}.wav",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_millis())
                .unwrap_or_default()
        ));
        let generated = std::process::Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "lavfi", "-i"])
            .arg("sine=frequency=440:duration=1")
            .args(["-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le"])
            .arg(&wav)
            .status()
            .expect("generate wav");
        assert!(generated.success());
        let ogg = super::wav_to_ogg(&wav).expect("convert");
        assert!(std::fs::metadata(&ogg).unwrap().len() > 0);
        assert!(!wav.exists());
        let _ = std::fs::remove_file(ogg);
    }

    #[test]
    fn override_spec_parses() {
        let args = input_args_for("linux", Some("alsa|default")).unwrap();
        assert_eq!(args, vec!["-f", "alsa", "-i", "default"]);
        assert!(input_args_for("linux", Some("bad")).is_err());
    }
}
