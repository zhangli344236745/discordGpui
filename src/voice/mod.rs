//! 语音引擎抽象。
//!
//! - 未启用 `voice-livekit` feature 时返回 `None`，调用方保持「仅信令」行为
//!   （加入/离开、参与者投影由后端维护）。
//! - 启用后，在独立线程里跑 tokio 运行时，用 LiveKit SDK 建立真实房间、
//!   发布麦克风/摄像头/屏幕，并把本端与远端画面解码成 BGRA 交给 UI。

use async_channel::{Receiver, Sender};

#[cfg_attr(all(feature = "voice-livekit", target_os = "macos"), allow(dead_code))]
pub mod mic_test;
#[cfg_attr(all(feature = "voice-livekit", target_os = "macos"), allow(dead_code))]
pub mod record;

pub use mic_test::MicCaptureSession;

pub mod vad;

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
pub mod mic;

/// 语音下载默认文件名：`voice-<消息ID前8位>.<扩展名>`。
///
/// 扩展名从 URL 路径推断，仅接受常见音频容器；无法识别时使用 `ogg`
///（客户端录制默认 Ogg Opus）。
pub fn download_filename(message_id: &str, url: &str) -> String {
    const EXTENSIONS: [&str; 6] = ["ogg", "opus", "m4a", "mp3", "wav", "webm"];
    let path = url
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .rsplit('/')
        .next()
        .unwrap_or("");
    let extension = path
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .filter(|ext| EXTENSIONS.contains(&ext.as_str()))
        .unwrap_or_else(|| "ogg".to_string());
    let stem: String = message_id
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .take(8)
        .collect();
    let stem = if stem.is_empty() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        format!("voice-{stamp}")
    } else {
        format!("voice-{stem}")
    };
    format!("{stem}.{extension}")
}

#[cfg(test)]
mod download_tests {
    use super::download_filename;

    #[test]
    fn prefers_known_audio_extension() {
        assert_eq!(
            download_filename("a1b2c3d4e5", "http://x/media/u/voice.ogg"),
            "voice-a1b2c3d4.ogg"
        );
        assert_eq!(
            download_filename("msg-9", "https://cdn/x/voice.opus?token=1"),
            "voice-msg9.opus"
        );
    }

    #[test]
    fn falls_back_to_ogg_and_timestamp() {
        assert_eq!(
            download_filename("", "http://x/media/u/clip.bin"),
            format!(
                "voice-{}.ogg",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|value| value.as_secs())
                    .unwrap_or(0)
            )
        );
        assert_eq!(
            download_filename("id", "http://x/media/u/noext"),
            "voice-id.ogg"
        );
    }
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
mod camera;
#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
mod screen;
#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
mod yuv;

/// 远端/本端视频帧（BGRA，供 UI 直接构造 RenderImage）。
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct VideoFrameData {
    pub identity: String,
    /// "camera" 或 "screen"
    pub kind: String,
    /// 是否本端画面（用于小窗预览与标注）。
    pub local: bool,
    pub width: u32,
    pub height: u32,
    pub bgra: std::sync::Arc<Vec<u8>>,
}

/// 音频处理开关：回声消除、噪音抑制、自动增益。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioProcessing {
    pub echo_cancellation: bool,
    pub noise_suppression: bool,
    pub auto_gain_control: bool,
}

impl Default for AudioProcessing {
    fn default() -> Self {
        Self {
            echo_cancellation: true,
            noise_suppression: true,
            auto_gain_control: true,
        }
    }
}

/// 当前生效的音频处理方式；`hardware=true` 表示使用系统硬件处理。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AudioProcessingInfo {
    pub echo_cancellation: bool,
    pub noise_suppression: bool,
    pub auto_gain_control: bool,
    pub echo_hardware: bool,
    pub noise_hardware: bool,
    pub gain_hardware: bool,
}

impl AudioProcessingInfo {
    pub fn echo_label(&self) -> &'static str {
        processing_label(self.echo_cancellation, self.echo_hardware)
    }

    pub fn noise_label(&self) -> &'static str {
        processing_label(self.noise_suppression, self.noise_hardware)
    }

    pub fn gain_label(&self) -> &'static str {
        processing_label(self.auto_gain_control, self.gain_hardware)
    }
}

fn processing_label(enabled: bool, hardware: bool) -> &'static str {
    if crate::i18n::is_en() {
        return match (enabled, hardware) {
            (false, _) => "Off",
            (true, true) => "Hardware",
            (true, false) => "Software",
        };
    }
    match (enabled, hardware) {
        (false, _) => "关闭",
        (true, true) => "硬件",
        (true, false) => "软件",
    }
}

/// 语音连接诊断快照，每 5 秒刷新一次。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoiceStats {
    /// 往返延迟（毫秒）。
    pub rtt_ms: u32,
    /// 接收端抖动（毫秒）。
    pub jitter_ms: u32,
    /// 音频丢包率（百分比，0–100）。
    pub loss_pct: f32,
    /// 上行码率（kbps）。
    pub up_kbps: u32,
    /// 下行码率（kbps）。
    pub down_kbps: u32,
}

/// 依据累计字节数与采样间隔计算码率（kbps）。
///
/// 首次采样、时间间隔过短或计数回退时返回 0，避免抖动。
#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct RateMeter {
    last: Option<(std::time::Instant, u64)>,
}

#[allow(dead_code)]
impl RateMeter {
    pub fn sample(&mut self, now: std::time::Instant, total_bytes: u64) -> u32 {
        let Some((previous_at, previous_bytes)) = self.last.replace((now, total_bytes)) else {
            return 0;
        };
        let elapsed = now.saturating_duration_since(previous_at).as_secs_f64();
        if elapsed < 0.5 || total_bytes < previous_bytes {
            return 0;
        }
        let kbps = (total_bytes - previous_bytes) as f64 * 8.0 / elapsed / 1000.0;
        kbps.clamp(0.0, 100_000.0).round() as u32
    }
}

/// 音频丢包率百分比；负值（统计未就绪）视为 0。
#[allow(dead_code)]
pub fn loss_percent(received: u64, lost: i64) -> f32 {
    let lost = lost.max(0) as u64;
    let total = received.saturating_add(lost);
    if total == 0 {
        0.0
    } else {
        (lost as f64 * 100.0 / total as f64) as f32
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub enum VoiceEvent {
    Connected,
    Disconnected(String),
    Reconnecting,
    Reconnected,
    ParticipantJoined(String),
    ParticipantLeft(String),
    MicUnavailable(String),
    CameraUnavailable(String),
    /// 摄像头已按实际分辨率开始发布。
    CameraStarted { width: u32, height: u32 },
    ScreenUnavailable(String),
    /// 码率档位因网络质量变化：low=true 表示已降档。
    QualityChanged { low: bool },
    /// 当前正在发言的参与者显示名。
    ActiveSpeakers(Vec<String>),
    /// 收到远端音板播放指令。
    Soundboard { name: String, url: String },
    /// 订阅到远端音频；`muted` 为当前本地静音状态。
    RemoteAudio { identity: String, muted: bool },
    /// 当前生效的音频处理方式（硬件优先）。
    AudioProcessing(AudioProcessingInfo),
    /// 连接质量诊断快照。
    Stats(VoiceStats),
    Failed(String),
}

/// 可用音频设备：`(id, name)`，按系统顺序。
#[derive(Clone, Debug, Default)]
pub struct DeviceList {
    pub recording: Vec<(String, String)>,
    pub playout: Vec<(String, String)>,
}

/// 可共享的屏幕目标（显示器或窗口）。
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenTarget {
    pub id: u32,
    pub kind: String,
    pub title: String,
    pub app: String,
    pub width: u32,
    pub height: u32,
}

/// 屏幕共享区域（归一化坐标，0–1）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenRegion {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl ScreenRegion {
    pub const MIN_SIZE: f32 = 0.02;

    /// 限制在画面内，并保证最小尺寸。
    pub fn clamped(self) -> Self {
        let x = self.x.clamp(0.0, 1.0 - Self::MIN_SIZE);
        let y = self.y.clamp(0.0, 1.0 - Self::MIN_SIZE);
        let width = self.width.clamp(Self::MIN_SIZE, 1.0 - x);
        let height = self.height.clamp(Self::MIN_SIZE, 1.0 - y);
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// 归一化面积，用于界面提示。
    pub fn fraction(self) -> f32 {
        let region = self.clamped();
        region.width * region.height
    }
}

/// 计算偶数对齐的像素裁剪矩形 `(x, y, width, height)`。
#[cfg_attr(
    not(all(feature = "voice-livekit", target_os = "macos")),
    allow(dead_code)
)]
pub fn crop_rect(
    width: u32,
    height: u32,
    region: Option<ScreenRegion>,
) -> (u32, u32, u32, u32) {
    let width = width.max(2) & !1;
    let height = height.max(2) & !1;
    let Some(region) = region else {
        return (0, 0, width, height);
    };
    let region = region.clamped();
    let mut x = ((region.x * width as f32) as u32) & !1;
    let mut y = ((region.y * height as f32) as u32) & !1;
    let mut w = ((region.width * width as f32) as u32) & !1;
    let mut h = ((region.height * height as f32) as u32) & !1;
    w = w.max(2);
    h = h.max(2);
    if x + w > width {
        x = width.saturating_sub(w) & !1;
    }
    if y + h > height {
        y = height.saturating_sub(h) & !1;
    }
    w = w.min(width - x).max(2);
    h = h.min(height - y).max(2);
    (x, y, w & !1, h & !1)
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub enum VoiceCommand {
    SetMic(bool),
    SetAudioProcessing(AudioProcessing),
    ListDevices {
        reply: Sender<DeviceList>,
    },
    SetRecordingDevice(String),
    SetPlayoutDevice(String),
    SetCamera(bool),
    /// 列出摄像头：`(uniqueID, 本地化名称)`。
    ListCameras {
        reply: Sender<Result<Vec<(String, String)>, String>>,
    },
    SetCameraDevice(String),
    SetCameraQuality(CameraQuality),
    /// 屏幕共享帧率与系统音频开关（下次开始共享时生效）。
    SetScreenSettings { fps: ScreenFps, share_audio: bool },
    /// 本地静音某个远端参与者的音频（不影响其他人）。
    SetRemoteMuted { identity: String, muted: bool },
    /// Deafen：禁用/恢复全部远端音频播放。
    SetDeafen(bool),
    /// true = 整屏共享（旧入口/回退），false = 停止。
    SetScreen(bool),
    /// 共享指定显示器或窗口，可附带裁剪区域。
    SetScreenTarget(ScreenTarget, Option<ScreenRegion>),
    /// 向房间广播并播放音板音效。
    PlaySoundboard { name: String, url: String },
    ListScreenTargets {
        reply: Sender<Result<Vec<ScreenTarget>, String>>,
    },
    Disconnect,
}

/// Deafen 与逐用户本地静音共同决定远端音频轨道是否禁用。
#[cfg(any(feature = "voice-livekit", test))]
fn remote_audio_muted(deafen: bool, local_muted: bool) -> bool {
    deafen || local_muted
}

pub struct VoiceHandle {
    pub commands: Sender<VoiceCommand>,
    pub events: Receiver<VoiceEvent>,
    // 无 voice-livekit 时没有解码器写入，保留字段让 UI 代码保持同一契约
    #[allow(dead_code)]
    pub frames: Receiver<VideoFrameData>,
}

/// 视频码率档位（无 voice-livekit 时仅测试使用）。
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoQuality {
    High,
    Low,
}

/// 摄像头采集画质：480p / 720p / 1080p。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraQuality {
    Low,
    Standard,
    High,
}

impl Default for CameraQuality {
    fn default() -> Self {
        Self::Standard
    }
}

impl CameraQuality {
    pub fn key(self) -> &'static str {
        match self {
            Self::Low => "480p",
            Self::Standard => "720p",
            Self::High => "1080p",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        match value {
            "480p" => Some(Self::Low),
            "720p" => Some(Self::Standard),
            "1080p" => Some(Self::High),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "480p · 30fps",
            Self::Standard => "720p · 30fps",
            Self::High => "1080p · 30fps",
        }
    }

    #[allow(dead_code)]
    pub fn dims(self) -> (u32, u32) {
        match self {
            Self::Low => (640, 480),
            Self::Standard => (1280, 720),
            Self::High => (1920, 1080),
        }
    }

    /// 传给原生采集层的预设编号。
    #[allow(dead_code)]
    pub fn preset(self) -> i32 {
        match self {
            Self::Low => 0,
            Self::Standard => 1,
            Self::High => 2,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Standard,
            Self::Standard => Self::High,
            Self::High => Self::Low,
        }
    }
}

/// 依据连续质量采样决定是否切换档位（纯函数，便于测试）。
///
/// - 连续 2 次 Poor/Lost 且当前为高档 → 降档；
/// - 连续 3 次 Excellent/Good 且当前为低档 → 升档；
/// - 距上次调整不足 10 秒 → 不变。
#[allow(dead_code)]
pub fn quality_transition(
    current: VideoQuality,
    poor_streak: u32,
    good_streak: u32,
    since_adjust: std::time::Duration,
) -> Option<VideoQuality> {
    const COOLDOWN: std::time::Duration = std::time::Duration::from_secs(10);
    if since_adjust < COOLDOWN {
        return None;
    }
    match current {
        VideoQuality::High if poor_streak >= 2 => Some(VideoQuality::Low),
        VideoQuality::Low if good_streak >= 3 => Some(VideoQuality::High),
        _ => None,
    }
}

/// 屏幕共享的目标码率：按缩放后的像素量、帧率与画质档位计算，并夹在合理区间。
#[allow(dead_code)]
pub fn screen_bitrate(width: u32, height: u32, quality: VideoQuality) -> u64 {
    let (w, h) = (width.max(2) as f64, height.max(2) as f64);
    let scale = (1280.0 / w).min(720.0 / h).min(1.0);
    let (scaled_w, scaled_h) = (w * scale, h * scale);
    let (fps, bpp, floor, ceiling) = match quality {
        VideoQuality::High => (10.0, 0.12, 600_000u64, 4_000_000u64),
        VideoQuality::Low => (8.0, 0.07, 300_000u64, 2_000_000u64),
    };
    ((scaled_w * scaled_h * fps * bpp) as u64).clamp(floor, ceiling)
}

/// 摄像头码率：按分辨率与码率档位计算，夹在合理区间。
#[allow(dead_code)]
pub fn camera_bitrate(width: u32, height: u32, quality: VideoQuality) -> u64 {
    let (fps, bpp, floor, ceiling) = match quality {
        VideoQuality::High => (30.0, 0.07, 400_000u64, 6_000_000u64),
        VideoQuality::Low => (20.0, 0.045, 250_000u64, 2_500_000u64),
    };
    ((width.max(2) as f64 * height.max(2) as f64 * fps * bpp) as u64).clamp(floor, ceiling)
}

/// 水平镜像 BGRA 画面（仅用于本端摄像头预览）。
#[allow(dead_code)]
pub fn mirror_bgra(buffer: &mut [u8], width: u32, height: u32) {
    let stride = width as usize * 4;
    if width == 0 || height == 0 || buffer.len() < stride * height as usize {
        return;
    }
    for row in 0..height as usize {
        let start = row * stride;
        for x in 0..width as usize / 2 {
            let left = start + x * 4;
            let right = start + (width as usize - 1 - x) * 4;
            for offset in 0..4 {
                buffer.swap(left + offset, right + offset);
            }
        }
    }
}

/// 屏幕共享帧率档位。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenFps {
    Low,
    Standard,
    High,
}

impl Default for ScreenFps {
    fn default() -> Self {
        Self::Standard
    }
}

impl ScreenFps {
    pub fn key(self) -> &'static str {
        match self {
            Self::Low => "10",
            Self::Standard => "15",
            Self::High => "30",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        match value {
            "10" => Some(Self::Low),
            "15" => Some(Self::Standard),
            "30" => Some(Self::High),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "10 fps",
            Self::Standard => "15 fps",
            Self::High => "30 fps",
        }
    }

    #[cfg_attr(
        not(all(feature = "voice-livekit", target_os = "macos")),
        allow(dead_code)
    )]
    pub fn value(self) -> u32 {
        match self {
            Self::Low => 10,
            Self::Standard => 15,
            Self::High => 30,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Standard,
            Self::Standard => Self::High,
            Self::High => Self::Low,
        }
    }
}

/// 加入语音前的本端摄像头预览帧（BGRA）。
#[derive(Clone, Debug)]
pub struct CameraPreviewFrame {
    pub width: u32,
    pub height: u32,
    pub bgra: std::sync::Arc<Vec<u8>>,
}

/// 仅预览的摄像头会话；Drop 时停止采集。
pub struct CameraPreview {
    #[cfg(all(feature = "voice-livekit", target_os = "macos"))]
    _session: camera::CameraSession,
    pub frames: Receiver<CameraPreviewFrame>,
    pub width: u32,
    pub height: u32,
}

/// 启动摄像头预览；不连接语音、不发布轨道。
pub fn start_camera_preview(
    device: Option<&str>,
    quality: CameraQuality,
) -> Result<CameraPreview, String> {
    #[cfg(all(feature = "voice-livekit", target_os = "macos"))]
    {
        let (session, frames, (width, height)) =
            camera::start_preview(device, quality.preset())?;
        return Ok(CameraPreview {
            _session: session,
            frames,
            width,
            height,
        });
    }
    #[cfg(not(all(feature = "voice-livekit", target_os = "macos")))]
    {
        let _ = (device, quality);
        Err("当前平台暂不支持摄像头预览".into())
    }
}

/// 当前构建是否包含真实音视频能力。
pub const fn supported() -> bool {
    cfg!(feature = "voice-livekit")
}

/// 建立语音会话；`url`/`token` 来自后端 `/voice/join`。
#[cfg(not(feature = "voice-livekit"))]
pub fn start(_url: String, _token: String) -> Option<VoiceHandle> {
    None
}

#[cfg(feature = "voice-livekit")]
pub fn start(url: String, token: String) -> Option<VoiceHandle> {
    let (command_tx, command_rx) = async_channel::unbounded();
    let (event_tx, event_rx) = async_channel::unbounded();
    let (frame_tx, frame_rx) = async_channel::bounded(4);

    std::thread::Builder::new()
        .name("discord-voice".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    let _ = event_tx.send_blocking(VoiceEvent::Failed(error.to_string()));
                    return;
                }
            };
            runtime.block_on(run(url, token, event_tx, command_rx, frame_tx));
        })
        .ok()?;

    Some(VoiceHandle {
        commands: command_tx,
        events: event_rx,
        frames: frame_rx,
    })
}

#[cfg(feature = "voice-livekit")]
fn video_encoding(
    kind: &str,
    quality: VideoQuality,
    dims: Option<(u32, u32)>,
    screen_fps: u32,
) -> livekit::options::VideoEncoding {
    if kind == "screen" {
        let (width, height) = dims.unwrap_or((1280, 720));
        let fps = if screen_fps > 0 {
            screen_fps as f64
        } else if quality == VideoQuality::High {
            15.0
        } else {
            10.0
        };
        return livekit::options::VideoEncoding {
            max_bitrate: screen_bitrate(width, height, quality),
            max_framerate: fps.min(30.0),
        };
    }
    let (width, height) = dims.unwrap_or((1280, 720));
    let fps = match quality {
        VideoQuality::High => 30.0,
        VideoQuality::Low => 20.0,
    };
    livekit::options::VideoEncoding {
        max_bitrate: camera_bitrate(width, height, quality),
        max_framerate: fps,
    }
}

#[cfg(feature = "voice-livekit")]
async fn publish_video(
    room: &livekit::prelude::Room,
    kind: &str,
    source: &livekit::webrtc::video_source::native::NativeVideoSource,
    quality: VideoQuality,
    dims: Option<(u32, u32)>,
    screen_fps: u32,
) -> Result<(livekit::prelude::LocalVideoTrack, livekit::prelude::TrackSid), String> {
    use livekit::prelude::*;
    use livekit::webrtc::prelude::RtcVideoSource;

    let track = LocalVideoTrack::create_video_track(kind, RtcVideoSource::Native(source.clone()));
    let options = TrackPublishOptions {
        source: if kind == "screen" {
            TrackSource::Screenshare
        } else {
            TrackSource::Camera
        },
        video_encoding: Some(video_encoding(kind, quality, dims, screen_fps)),
        // 屏幕共享单层直出高码率，避免订阅端先拿到模糊低层；摄像头保留 simulcast
        simulcast: kind != "screen",
        ..Default::default()
    };
    room.local_participant()
        .publish_track(LocalTrack::Video(track.clone()), options)
        .await
        .map(|publication| (track, publication.sid()))
        .map_err(|error| error.to_string())
}

/// 把一个视频轨道解码成 BGRA 帧流，按 ~15fps 节流后发给 UI。
#[cfg(feature = "voice-livekit")]
fn spawn_video_pump(
    rtc_track: livekit::webrtc::prelude::RtcVideoTrack,
    identity: String,
    kind: String,
    local: bool,
    mirror: bool,
    frames: Sender<VideoFrameData>,
) {
    use futures_util::StreamExt;
    use livekit::webrtc::native::yuv_helper;
    use livekit::webrtc::prelude::VideoBuffer;
    use livekit::webrtc::video_stream::native::NativeVideoStream;

    let mut stream = NativeVideoStream::new(rtc_track);
    tokio::spawn(async move {
        let mut last_sent = std::time::Instant::now()
            .checked_sub(std::time::Duration::from_secs(1))
            .unwrap_or_else(std::time::Instant::now);
        while let Some(frame) = stream.next().await {
            if last_sent.elapsed() < std::time::Duration::from_millis(66) {
                continue;
            }
            last_sent = std::time::Instant::now();
            let buffer = frame.buffer.to_i420();
            let (width, height) = (buffer.width(), buffer.height());
            if width == 0 || height == 0 {
                continue;
            }
            let (y, u, v) = buffer.data();
            let (stride_y, stride_u, stride_v) = buffer.strides();
            let mut bgra = vec![0u8; (width * height * 4) as usize];
            yuv_helper::i420_to_bgra(
                y,
                stride_y,
                u,
                stride_u,
                v,
                stride_v,
                &mut bgra,
                width * 4,
                width as i32,
                height as i32,
            );
            if mirror {
                mirror_bgra(&mut bgra, width, height);
            }
            let payload = VideoFrameData {
                identity: identity.clone(),
                kind: kind.clone(),
                local,
                width,
                height,
                bgra: std::sync::Arc::new(bgra),
            };
            if frames.send(payload).await.is_err() {
                break;
            }
        }
    });
}

// 采集会话只在 Drop 时停止；字段本身不需要读取。
#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
#[allow(dead_code)]
enum CaptureSession {
    Camera(camera::CameraSession),
    Screen(screen::ScreenSession),
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
async fn republish_videos(
    room: &livekit::prelude::Room,
    quality: VideoQuality,
    camera: &mut Option<LocalVideo>,
    screen: &mut Option<LocalVideo>,
    frames: &Sender<VideoFrameData>,
) {
    for slot in [camera.as_mut(), screen.as_mut()] {
        let Some(video) = slot else { continue };
        if video.quality == quality {
            continue;
        }
        let _ = room.local_participant().unpublish_track(&video.sid).await;
        match publish_video(room, video.kind, &video.source, quality, video.dims, video.fps).await {
            Ok((track, sid)) => {
                spawn_video_pump(
                    track.rtc_track(),
                    "你".into(),
                    video.kind.into(),
                    true,
                    video.kind == "camera",
                    frames.clone(),
                );
                video.track = track;
                video.sid = sid;
                video.quality = quality;
            }
            Err(error) => {
                eprintln!("[voice] republish {} failed: {error}", video.kind);
            }
        }
    }
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
fn fit_screen(width: u32, height: u32) -> (u32, u32) {
    let (w, h) = (width.max(2) as f64, height.max(2) as f64);
    let scale = (1280.0 / w).min(720.0 / h).min(1.0);
    let out_w = ((w * scale) as u32).max(2) & !1;
    let out_h = ((h * scale) as u32).max(2) & !1;
    (out_w, out_h)
}

/// 已发布的屏幕共享系统音频轨道。
#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
struct ScreenAudio {
    _track: livekit::prelude::LocalAudioTrack,
    sid: livekit::prelude::TrackSid,
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
async fn publish_screen_audio(
    room: &livekit::prelude::Room,
    source: livekit::webrtc::audio_source::native::NativeAudioSource,
) -> Result<ScreenAudio, String> {
    use livekit::prelude::*;
    use livekit::webrtc::audio_source::RtcAudioSource;

    let track = LocalAudioTrack::create_audio_track("screen-audio", RtcAudioSource::Native(source));
    let options = TrackPublishOptions {
        source: TrackSource::ScreenshareAudio,
        ..Default::default()
    };
    let publication = room
        .local_participant()
        .publish_track(LocalTrack::Audio(track.clone()), options)
        .await
        .map_err(|error| error.to_string())?;
    Ok(ScreenAudio {
        _track: track,
        sid: publication.sid(),
    })
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
async fn stop_screen(room: &livekit::prelude::Room, slot: &mut Option<LocalVideo>) {
    if let Some(mut video) = slot.take() {
        let _ = room.local_participant().unpublish_track(&video.sid).await;
        if let Some(audio) = video.audio.take() {
            let _ = room.local_participant().unpublish_track(&audio.sid).await;
            drop(audio);
        }
        drop(video);
        eprintln!("[voice] screen unpublished");
    }
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
async fn begin_screen(
    room: &livekit::prelude::Room,
    slot: &mut Option<LocalVideo>,
    target: Option<ScreenTarget>,
    region: Option<ScreenRegion>,
    quality: VideoQuality,
    fps: u32,
    share_audio: bool,
    frames: &Sender<VideoFrameData>,
) -> Result<(), String> {
    let dims = match &target {
        Some(target) => fit_screen(target.width, target.height),
        None => (1280, 720),
    };
    let capture = match &target {
        Some(target) => {
            screen::start_target(target, dims.0, dims.1, fps, share_audio, region)?
        }
        None => screen::start()?,
    };
    let screen::ScreenCapture {
        session,
        video: source,
        width,
        height,
        audio,
    } = capture;
    let dims = (width, height);
    eprintln!(
        "[voice] screen bitrate={}kbps dims={}x{} fps={}",
        screen_bitrate(dims.0, dims.1, quality) / 1000,
        dims.0,
        dims.1,
        fps
    );
    let (track, sid) =
        publish_video(room, "screen", &source, quality, Some(dims), fps).await?;
    eprintln!("[voice] screen published sid={sid}");
    spawn_video_pump(
        track.rtc_track(),
        "你".into(),
        "screen".into(),
        true,
        false,
        frames.clone(),
    );
    let mut screen_audio = None;
    if let Some((audio_source, receiver)) = audio {
        screen::spawn_audio_pump(audio_source.clone(), receiver);
        match publish_screen_audio(room, audio_source).await {
            Ok(audio) => {
                eprintln!("[voice] screen audio published sid={:?}", audio.sid);
                screen_audio = Some(audio);
            }
            Err(error) => eprintln!("[voice] screen audio publish failed: {error}"),
        }
    }
    *slot = Some(LocalVideo {
        kind: "screen",
        source,
        track,
        sid,
        quality,
        dims: Some(dims),
        fps,
        audio: screen_audio,
        _capture: CaptureSession::Screen(session),
    });
    Ok(())
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
async fn begin_camera(
    room: &livekit::prelude::Room,
    slot: &mut Option<LocalVideo>,
    device: Option<&str>,
    camera_quality: CameraQuality,
    quality: VideoQuality,
    frames: &Sender<VideoFrameData>,
    events: &Sender<VoiceEvent>,
) -> Result<(), String> {
    let (session, source, dims) = camera::start(device, camera_quality.preset())?;
    let (track, sid) = publish_video(room, "camera", &source, quality, Some(dims), 0).await?;
    eprintln!(
        "[voice] camera published sid={sid} dims={}x{} preset={}",
        dims.0,
        dims.1,
        camera_quality.key()
    );
    if dims != camera_quality.dims() {
        eprintln!(
            "[voice] camera preset {} unavailable, using {}x{}",
            camera_quality.key(),
            dims.0,
            dims.1
        );
    }
    let _ = events
        .send(VoiceEvent::CameraStarted {
            width: dims.0,
            height: dims.1,
        })
        .await;
    spawn_video_pump(
        track.rtc_track(),
        "你".into(),
        "camera".into(),
        true,
        true,
        frames.clone(),
    );
    *slot = Some(LocalVideo {
        kind: "camera",
        source,
        track,
        sid,
        quality,
        dims: Some(dims),
        fps: 0,
        audio: None,
        _capture: CaptureSession::Camera(session),
    });
    Ok(())
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
async fn stop_camera(room: &livekit::prelude::Room, slot: &mut Option<LocalVideo>) {
    if let Some(video) = slot.take() {
        let _ = room.local_participant().unpublish_track(&video.sid).await;
        drop(video);
        eprintln!("[voice] camera unpublished");
    }
}

#[cfg(all(feature = "voice-livekit", target_os = "macos"))]
struct LocalVideo {
    kind: &'static str,
    source: livekit::webrtc::video_source::native::NativeVideoSource,
    track: livekit::prelude::LocalVideoTrack,
    sid: livekit::prelude::TrackSid,
    quality: VideoQuality,
    /// 目标尺寸（用于码率计算）。
    dims: Option<(u32, u32)>,
    /// 屏幕共享帧率上限；摄像头为 0。
    fps: u32,
    /// 屏幕共享系统音频轨道。
    audio: Option<ScreenAudio>,
    _capture: CaptureSession,
}

#[cfg(feature = "voice-livekit")]
fn transport_totals(stats: &[livekit::webrtc::stats::RtcStats]) -> (u64, u64) {
    let (mut sent, mut received) = (0u64, 0u64);
    for item in stats {
        if let livekit::webrtc::stats::RtcStats::Transport(transport) = item {
            sent = sent.saturating_add(transport.transport.bytes_sent);
            received = received.saturating_add(transport.transport.bytes_received);
        }
    }
    (sent, received)
}

#[cfg(feature = "voice-livekit")]
fn summarize_stats(
    publisher: &[livekit::webrtc::stats::RtcStats],
    subscriber: &[livekit::webrtc::stats::RtcStats],
    up: &mut RateMeter,
    down: &mut RateMeter,
    now: std::time::Instant,
) -> VoiceStats {
    use livekit::webrtc::stats::RtcStats;

    let mut rtt_ms = 0f64;
    let mut jitter_ms = 0f64;
    let (mut received_packets, mut lost_packets) = (0u64, 0i64);
    for item in subscriber {
        match item {
            RtcStats::CandidatePair(pair) => {
                let value = pair.candidate_pair.current_round_trip_time;
                if value.is_finite() && value > 0.0 {
                    rtt_ms = rtt_ms.max(value * 1000.0);
                }
            }
            RtcStats::InboundRtp(inbound) if inbound.stream.kind == "audio" => {
                received_packets =
                    received_packets.saturating_add(inbound.received.packets_received);
                lost_packets = lost_packets.saturating_add(inbound.received.packets_lost.max(0));
                let value = inbound.received.jitter;
                if value.is_finite() {
                    jitter_ms = jitter_ms.max(value * 1000.0);
                }
            }
            _ => {}
        }
    }
    // 只在发布侧有流量时（例如房间里只有自己）也能显示延迟。
    if rtt_ms == 0.0 {
        for item in publisher {
            if let RtcStats::CandidatePair(pair) = item {
                let value = pair.candidate_pair.current_round_trip_time;
                if value.is_finite() && value > 0.0 {
                    rtt_ms = rtt_ms.max(value * 1000.0);
                }
            }
        }
    }

    let (sent_bytes, _) = transport_totals(publisher);
    let (_, received_bytes) = transport_totals(subscriber);
    VoiceStats {
        rtt_ms: rtt_ms.round().clamp(0.0, 60_000.0) as u32,
        jitter_ms: jitter_ms.round().clamp(0.0, 10_000.0) as u32,
        loss_pct: loss_percent(received_packets, lost_packets),
        up_kbps: up.sample(now, sent_bytes),
        down_kbps: down.sample(now, received_bytes),
    }
}

#[cfg(feature = "voice-livekit")]
async fn emit_audio_processing(events: &Sender<VoiceEvent>, audio: &livekit::PlatformAudio) {
    let aec = audio.active_aec_type();
    let ns = audio.active_ns_type();
    let agc = audio.active_agc_type();
    let _ = events
        .send(VoiceEvent::AudioProcessing(AudioProcessingInfo {
            echo_cancellation: aec != livekit::AudioProcessingType::None,
            noise_suppression: ns != livekit::AudioProcessingType::None,
            auto_gain_control: agc != livekit::AudioProcessingType::None,
            echo_hardware: aec == livekit::AudioProcessingType::Hardware,
            noise_hardware: ns == livekit::AudioProcessingType::Hardware,
            gain_hardware: agc == livekit::AudioProcessingType::Hardware,
        }))
        .await;
}

#[cfg(feature = "voice-livekit")]
async fn run(
    url: String,
    token: String,
    events: Sender<VoiceEvent>,
    commands: Receiver<VoiceCommand>,
    frames: Sender<VideoFrameData>,
) {
    use livekit::prelude::*;

    // 平台 ADM：负责麦克风采集与远端音频播放，drop 时自动释放。
    let audio = match PlatformAudio::new() {
        Ok(audio) => audio,
        Err(error) => {
            eprintln!("[voice] platform audio unavailable: {error}");
            let _ = events
                .send(VoiceEvent::Failed(format!("音频设备不可用：{error}")))
                .await;
            return;
        }
    };

    let (room, mut room_events) = match Room::connect(&url, &token, RoomOptions::default()).await {
        Ok(pair) => pair,
        Err(error) => {
            eprintln!("[voice] room connect failed: {error}");
            let _ = events
                .send(VoiceEvent::Failed(format!("连接语音房间失败：{error}")))
                .await;
            return;
        }
    };
    eprintln!("[voice] room connected");

    let track = LocalAudioTrack::create_audio_track("mic", audio.rtc_source());
    let options = TrackPublishOptions {
        source: TrackSource::Microphone,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    let mut camera: Option<LocalVideo> = None;
    #[cfg(target_os = "macos")]
    let mut camera_device: Option<String> = None;
    #[cfg(target_os = "macos")]
    let mut camera_quality = CameraQuality::Standard;
    #[cfg(target_os = "macos")]
    let mut screen: Option<LocalVideo> = None;
    #[cfg(target_os = "macos")]
    let mut screen_fps = ScreenFps::Standard;
    #[cfg(target_os = "macos")]
    let mut screen_audio_on = false;
    let mut quality = VideoQuality::High;
    let mut poor_streak = 0u32;
    let mut good_streak = 0u32;
    let mut last_adjust = std::time::Instant::now();
    let mut force_low_at = (std::env::var("DISCORD_VOICE_FORCE_LOW").ok().as_deref() == Some("1"))
        .then(|| tokio::time::Instant::now() + std::time::Duration::from_secs(6));
    let mut stats_tick = tokio::time::interval(std::time::Duration::from_secs(5));
    stats_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut up_meter = RateMeter::default();
    let mut down_meter = RateMeter::default();
    let mut remote_audio: std::collections::HashMap<String, RemoteAudioTrack> =
        std::collections::HashMap::new();
    let mut remote_mutes: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut deafen = false;

    let mic = match room
        .local_participant()
        .publish_track(LocalTrack::Audio(track.clone()), options)
        .await
    {
        Ok(publication) => {
            eprintln!("[voice] microphone published sid={:?}", publication.sid());
            let _ = events.send(VoiceEvent::Connected).await;
            Some(track)
        }
        Err(error) => {
            eprintln!("[voice] publish microphone failed: {error}");
            let _ = events
                .send(VoiceEvent::MicUnavailable(format!("麦克风发布失败：{error}")))
                .await;
            let _ = events.send(VoiceEvent::Connected).await;
            None
        }
    };
    emit_audio_processing(&events, &audio).await;

    loop {
        tokio::select! {
            command = commands.recv() => {
                match command {
                    Ok(VoiceCommand::SetMic(on)) => {
                        if let Some(track) = &mic {
                            if on { track.unmute() } else { track.mute() }
                        }
                    }
                    Ok(VoiceCommand::SetAudioProcessing(settings)) => {
                        let options = livekit::AudioProcessingOptions {
                            echo_cancellation: settings.echo_cancellation,
                            noise_suppression: settings.noise_suppression,
                            auto_gain_control: settings.auto_gain_control,
                            prefer_hardware_processing: true,
                            ..Default::default()
                        };
                        if let Err(error) = audio.configure_audio_processing(options) {
                            eprintln!("[voice] audio processing update failed: {error}");
                        }
                        emit_audio_processing(&events, &audio).await;
                    }
                    Ok(VoiceCommand::ListDevices { reply }) => {
                        let list = DeviceList {
                            recording: audio
                                .recording_devices()
                                .map(|device| (device.id.as_str().to_string(), device.name))
                                .collect(),
                            playout: audio
                                .playout_devices()
                                .map(|device| (device.id.as_str().to_string(), device.name))
                                .collect(),
                        };
                        let _ = reply.send(list).await;
                    }
                    Ok(VoiceCommand::SetRecordingDevice(id)) => {
                        let device = RecordingDeviceId::from_unchecked_guid(&id);
                        if let Err(error) = audio.set_recording_device(&device) {
                            eprintln!("[voice] set recording device failed: {error}");
                        }
                    }
                    Ok(VoiceCommand::SetPlayoutDevice(id)) => {
                        let device = PlayoutDeviceId::from_unchecked_guid(&id);
                        if let Err(error) = audio.set_playout_device(&device) {
                            eprintln!("[voice] set playout device failed: {error}");
                        }
                    }
                    Ok(VoiceCommand::SetCamera(on)) => {
                        #[cfg(target_os = "macos")]
                        if on && camera.is_none() {
                            if let Err(reason) = begin_camera(
                                &room,
                                &mut camera,
                                camera_device.as_deref(),
                                camera_quality,
                                quality,
                                &frames,
                                &events,
                            )
                            .await
                            {
                                eprintln!("[voice] camera start failed: {reason}");
                                let _ = events.send(VoiceEvent::CameraUnavailable(reason)).await;
                            }
                        } else if !on && camera.is_some() {
                            stop_camera(&room, &mut camera).await;
                        }
                        #[cfg(not(target_os = "macos"))]
                        let _ = on;
                    }
                    Ok(VoiceCommand::ListCameras { reply }) => {
                        #[cfg(target_os = "macos")]
                        {
                            let list = tokio::task::spawn_blocking(camera::list)
                                .await
                                .unwrap_or_default();
                            let _ = reply.send(Ok(list)).await;
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            let _ = reply
                                .send(Err("当前平台暂不支持摄像头枚举".into()))
                                .await;
                        }
                    }
                    Ok(VoiceCommand::SetCameraDevice(id)) => {
                        #[cfg(target_os = "macos")]
                        {
                            camera_device = Some(id);
                            if camera.is_some() {
                                stop_camera(&room, &mut camera).await;
                                if let Err(reason) = begin_camera(
                                    &room,
                                    &mut camera,
                                    camera_device.as_deref(),
                                    camera_quality,
                                    quality,
                                    &frames,
                                    &events,
                                )
                                .await
                                {
                                    eprintln!("[voice] camera switch failed: {reason}");
                                    let _ = events
                                        .send(VoiceEvent::CameraUnavailable(reason))
                                        .await;
                                }
                            }
                        }
                        #[cfg(not(target_os = "macos"))]
                        let _ = id;
                    }
                    Ok(VoiceCommand::SetCameraQuality(next_quality)) => {
                        #[cfg(target_os = "macos")]
                        {
                            camera_quality = next_quality;
                            if camera.is_some() {
                                stop_camera(&room, &mut camera).await;
                                if let Err(reason) = begin_camera(
                                    &room,
                                    &mut camera,
                                    camera_device.as_deref(),
                                    camera_quality,
                                    quality,
                                    &frames,
                                    &events,
                                )
                                .await
                                {
                                    eprintln!("[voice] camera quality failed: {reason}");
                                    let _ = events
                                        .send(VoiceEvent::CameraUnavailable(reason))
                                        .await;
                                }
                            }
                        }
                        #[cfg(not(target_os = "macos"))]
                        let _ = next_quality;
                    }
                    Ok(VoiceCommand::SetScreenSettings { fps, share_audio }) => {
                        #[cfg(target_os = "macos")]
                        {
                            screen_fps = fps;
                            screen_audio_on = share_audio;
                        }
                        #[cfg(not(target_os = "macos"))]
                        let _ = (fps, share_audio);
                    }
                    Ok(VoiceCommand::SetRemoteMuted { identity, muted }) => {
                        eprintln!("[voice] remote mute name={identity} muted={muted}");
                        if muted {
                            remote_mutes.insert(identity.clone());
                        } else {
                            remote_mutes.remove(&identity);
                        }
                        if let Some(track) = remote_audio.get(&identity) {
                            if remote_audio_muted(deafen, muted) {
                                track.disable();
                            } else {
                                track.enable();
                            }
                        }
                    }
                    Ok(VoiceCommand::SetDeafen(on)) => {
                        deafen = on;
                        eprintln!("[voice] deafen={deafen}");
                        for (identity, track) in &remote_audio {
                            let muted =
                                remote_audio_muted(deafen, remote_mutes.contains(identity));
                            if muted {
                                track.disable();
                            } else {
                                track.enable();
                            }
                        }
                    }
                    Ok(VoiceCommand::SetScreen(on)) => {
                        #[cfg(target_os = "macos")]
                        if on && screen.is_none() {
                            if let Err(reason) = begin_screen(
                                &room,
                                &mut screen,
                                None,
                                None,
                                quality,
                                screen_fps.value(),
                                screen_audio_on,
                                &frames,
                            )
                            .await
                            {
                                eprintln!("[voice] screen start failed: {reason}");
                                let _ = events.send(VoiceEvent::ScreenUnavailable(reason)).await;
                            }
                        } else if !on && screen.is_some() {
                            stop_screen(&room, &mut screen).await;
                        }
                        #[cfg(not(target_os = "macos"))]
                        let _ = on;
                    }
                    Ok(VoiceCommand::SetScreenTarget(target, region)) => {
                        #[cfg(target_os = "macos")]
                        {
                            if screen.is_some() {
                                stop_screen(&room, &mut screen).await;
                            }
                            if let Err(reason) = begin_screen(
                                &room,
                                &mut screen,
                                Some(target),
                                region,
                                quality,
                                screen_fps.value(),
                                screen_audio_on,
                                &frames,
                            )
                            .await
                            {
                                eprintln!("[voice] screen target failed: {reason}");
                                let _ = events.send(VoiceEvent::ScreenUnavailable(reason)).await;
                            }
                        }
                        #[cfg(not(target_os = "macos"))]
                        let _ = (target, region);
                    }
                    Ok(VoiceCommand::ListScreenTargets { reply }) => {
                        #[cfg(target_os = "macos")]
                        {
                            let result = tokio::task::spawn_blocking(screen::list_targets)
                                .await
                                .unwrap_or_else(|error| Err(error.to_string()));
                            let _ = reply.send(result).await;
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            let _ = reply.send(Err("当前平台不支持屏幕共享".into())).await;
                        }
                    }
                    Ok(VoiceCommand::PlaySoundboard { name, url }) => {
                        let payload = serde_json::json!({
                            "name": name,
                            "url": url,
                        })
                        .to_string()
                        .into_bytes();
                        let packet = livekit::prelude::DataPacket {
                            payload,
                            topic: Some("soundboard".into()),
                            reliable: true,
                            destination_identities: Vec::new(),
                        };
                        let _ = room.local_participant().publish_data(packet).await;
                    }
                    Ok(VoiceCommand::Disconnect) | Err(_) => {
                        let _ = room.close().await;
                        let _ = events.send(VoiceEvent::Disconnected("已离开".into())).await;
                        return;
                    }
                }
            }
            _ = tokio::time::sleep_until(force_low_at.unwrap_or_else(tokio::time::Instant::now)),
                if force_low_at.is_some() => {
                force_low_at = None;
                if quality != VideoQuality::Low {
                    quality = VideoQuality::Low;
                    last_adjust = std::time::Instant::now();
                    eprintln!("[voice] video quality -> low (forced)");
                    #[cfg(target_os = "macos")]
                    republish_videos(&room, VideoQuality::Low, &mut camera, &mut screen, &frames)
                        .await;
                    let _ = events
                        .send(VoiceEvent::QualityChanged { low: true })
                        .await;
                }
            }
            _ = stats_tick.tick() => {
                match room.get_stats().await {
                    Ok(stats) => {
                        let snapshot = summarize_stats(
                            &stats.publisher_stats,
                            &stats.subscriber_stats,
                            &mut up_meter,
                            &mut down_meter,
                            std::time::Instant::now(),
                        );
                        let _ = events.send(VoiceEvent::Stats(snapshot)).await;
                    }
                    Err(error) => eprintln!("[voice] stats unavailable: {error}"),
                }
            }
            event = room_events.recv() => {
                let Some(event) = event else {
                    let _ = events.send(VoiceEvent::Disconnected("连接已关闭".into())).await;
                    return;
                };
                match event {
                    RoomEvent::TrackSubscribed { track, publication, participant } => {
                        match track {
                            RemoteTrack::Video(video) => {
                                let kind = match publication.source() {
                                    TrackSource::Camera => "camera",
                                    TrackSource::Screenshare => "screen",
                                    _ => "video",
                                }
                                .to_string();
                                let identity = display_name(&participant);
                                eprintln!(
                                    "[voice] remote video subscribed kind={kind} name={} sid={}",
                                    publication.name(),
                                    publication.sid()
                                );
                                spawn_video_pump(
                                    video.rtc_track(),
                                    identity,
                                    kind,
                                    false,
                                    false,
                                    frames.clone(),
                                );
                            }
                            RemoteTrack::Audio(audio) => {
                                let identity = display_name(&participant);
                                let muted = remote_audio_muted(
                                    deafen,
                                    remote_mutes.contains(&identity),
                                );
                                if muted {
                                    audio.disable();
                                } else {
                                    audio.enable();
                                }
                                eprintln!(
                                    "[voice] remote audio subscribed name={identity} muted={muted}"
                                );
                                let _ = events
                                    .send(VoiceEvent::RemoteAudio {
                                        identity: identity.clone(),
                                        muted,
                                    })
                                    .await;
                                remote_audio.insert(identity, audio);
                            }
                        }
                    }
                    RoomEvent::DataReceived {
                        payload, topic, ..
                    } => {
                        if topic.as_deref() == Some("soundboard")
                            && let Ok(value) =
                                serde_json::from_slice::<serde_json::Value>(&payload)
                            && let (Some(name), Some(url)) = (
                                value.get("name").and_then(|item| item.as_str()),
                                value.get("url").and_then(|item| item.as_str()),
                            )
                        {
                            let _ = events
                                .send(VoiceEvent::Soundboard {
                                    name: name.to_string(),
                                    url: url.to_string(),
                                })
                                .await;
                        }
                    }
                    RoomEvent::ActiveSpeakersChanged { speakers } => {
                        let names: Vec<String> = speakers
                            .iter()
                            .map(|participant| {
                                let name = participant.name();
                                if name.is_empty() {
                                    participant.identity().to_string()
                                } else {
                                    name
                                }
                            })
                            .collect();
                        let _ = events.send(VoiceEvent::ActiveSpeakers(names)).await;
                    }
                    RoomEvent::ParticipantConnected(participant) => {
                        let name = display_name(&participant);
                        let _ = events.send(VoiceEvent::ParticipantJoined(name)).await;
                    }
                    RoomEvent::ParticipantDisconnected(participant) => {
                        let name = display_name(&participant);
                        remote_audio.remove(&name);
                        let _ = events.send(VoiceEvent::ParticipantLeft(name)).await;
                    }
                    RoomEvent::ConnectionQualityChanged { quality: sample, participant } => {
                        if matches!(participant, Participant::Local(_)) {
                            match sample {
                                ConnectionQuality::Poor | ConnectionQuality::Lost => {
                                    poor_streak += 1;
                                    good_streak = 0;
                                }
                                ConnectionQuality::Good | ConnectionQuality::Excellent => {
                                    good_streak += 1;
                                    poor_streak = 0;
                                }
                            }
                            if let Some(next) = quality_transition(
                                quality,
                                poor_streak,
                                good_streak,
                                last_adjust.elapsed(),
                            ) {
                                quality = next;
                                last_adjust = std::time::Instant::now();
                                poor_streak = 0;
                                good_streak = 0;
                                eprintln!(
                                    "[voice] video quality -> {:?}",
                                    if next == VideoQuality::Low { "low" } else { "high" }
                                );
                                #[cfg(target_os = "macos")]
                                republish_videos(
                                    &room,
                                    next,
                                    &mut camera,
                                    &mut screen,
                                    &frames,
                                )
                                .await;
                                let _ = events
                                    .send(VoiceEvent::QualityChanged {
                                        low: next == VideoQuality::Low,
                                    })
                                    .await;
                            }
                        }
                    }
                    RoomEvent::ConnectionStateChanged(state) => match state {
                        ConnectionState::Reconnecting => {
                            let _ = events.send(VoiceEvent::Reconnecting).await;
                        }
                        ConnectionState::Connected => {
                            let _ = events.send(VoiceEvent::Reconnected).await;
                        }
                        ConnectionState::Disconnected => {
                            let _ = events
                                .send(VoiceEvent::Disconnected("连接已断开".into()))
                                .await;
                            return;
                        }
                    },
                    _ => {}
                }
            }
        }
    }
}

#[cfg(feature = "voice-livekit")]
fn display_name(participant: &livekit::prelude::RemoteParticipant) -> String {
    let name = participant.name();
    if name.is_empty() {
        participant.identity().to_string()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CameraQuality, RateMeter, ScreenFps, ScreenRegion, VideoQuality, camera_bitrate, crop_rect,
        loss_percent, mirror_bgra, quality_transition,
    };

    #[test]
    fn screen_region_clamps_to_frame() {
        let region = ScreenRegion {
            x: 0.9,
            y: 0.9,
            width: 0.5,
            height: 0.5,
        }
        .clamped();
        assert!(region.x + region.width <= 1.001);
        assert!(region.y + region.height <= 1.001);
        assert!(region.width >= ScreenRegion::MIN_SIZE);
    }

    #[test]
    fn crop_rect_is_even_and_inside_frame() {
        assert_eq!(crop_rect(1280, 720, None), (0, 0, 1280, 720));
        assert_eq!(
            crop_rect(
                1280,
                720,
                Some(ScreenRegion {
                    x: 0.25,
                    y: 0.25,
                    width: 0.5,
                    height: 0.5,
                })
            ),
            (320, 180, 640, 360)
        );
        let (x, y, w, h) = crop_rect(
            1281,
            721,
            Some(ScreenRegion {
                x: 0.9,
                y: 0.9,
                width: 0.9,
                height: 0.9,
            }),
        );
        assert_eq!(x % 2, 0);
        assert_eq!(y % 2, 0);
        assert_eq!(w % 2, 0);
        assert_eq!(h % 2, 0);
        assert!(x + w <= 1280);
        assert!(y + h <= 720);
    }
    use std::time::{Duration, Instant};

    #[test]
    fn screen_fps_roundtrips_and_cycles() {
        assert_eq!(ScreenFps::from_key("10"), Some(ScreenFps::Low));
        assert_eq!(ScreenFps::from_key("30"), Some(ScreenFps::High));
        assert_eq!(ScreenFps::from_key("24"), None);
        assert_eq!(ScreenFps::default(), ScreenFps::Standard);
        assert_eq!(ScreenFps::Standard.value(), 15);
        assert_eq!(ScreenFps::High.next(), ScreenFps::Low);
    }

    #[test]
    fn camera_quality_roundtrips_and_cycles() {
        assert_eq!(
            CameraQuality::from_key("1080p"),
            Some(CameraQuality::High)
        );
        assert_eq!(CameraQuality::from_key("4k"), None);
        assert_eq!(CameraQuality::default(), CameraQuality::Standard);
        assert_eq!(CameraQuality::Standard.dims(), (1280, 720));
        assert_eq!(CameraQuality::High.dims(), (1920, 1080));
        assert_eq!(CameraQuality::High.preset(), 2);
        assert_eq!(CameraQuality::High.next(), CameraQuality::Low);
    }

    #[test]
    fn camera_bitrate_scales_with_resolution() {
        let sd = camera_bitrate(640, 480, VideoQuality::High);
        let hd = camera_bitrate(1280, 720, VideoQuality::High);
        let fhd = camera_bitrate(1920, 1080, VideoQuality::High);
        assert!(sd < hd && hd < fhd);
        assert_eq!(camera_bitrate(16, 16, VideoQuality::High), 400_000);
        assert!(camera_bitrate(1920, 1080, VideoQuality::Low) < fhd);
    }

    #[test]
    fn mirror_bgra_flips_pixels_and_handles_odd_width() {
        let mut buffer = vec![1, 2, 3, 4, 5, 6, 7, 8];
        mirror_bgra(&mut buffer, 2, 1);
        assert_eq!(buffer, vec![5, 6, 7, 8, 1, 2, 3, 4]);

        let mut odd = vec![1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0];
        mirror_bgra(&mut odd, 3, 1);
        assert_eq!(odd, vec![3, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0]);

        let mut short = vec![1, 2, 3];
        mirror_bgra(&mut short, 2, 2);
        assert_eq!(short, vec![1, 2, 3]);
    }

    #[test]
    fn loss_percent_handles_empty_and_negative_counts() {
        assert_eq!(loss_percent(0, 0), 0.0);
        assert_eq!(loss_percent(100, 0), 0.0);
        assert_eq!(loss_percent(100, -8), 0.0);
        assert!((loss_percent(99, 1) - 1.0).abs() < 0.001);
        assert!((loss_percent(0, 3) - 100.0).abs() < 0.001);
    }

    #[test]
    fn rate_meter_reports_kbps_between_samples() {
        let base = Instant::now();
        let mut meter = RateMeter::default();
        assert_eq!(meter.sample(base, 0), 0);
        // 1 秒内 100000 字节 = 800 kbps
        assert_eq!(meter.sample(base + Duration::from_secs(1), 100_000), 800);
        // 计数回退时不输出异常峰值
        assert_eq!(meter.sample(base + Duration::from_secs(2), 50_000), 0);
        // 间隔过短时返回 0
        assert_eq!(
            meter.sample(base + Duration::from_millis(2200), 90_000),
            0
        );
    }

    #[test]
    fn degrades_after_two_poor_samples() {
        assert_eq!(
            quality_transition(VideoQuality::High, 2, 0, Duration::from_secs(30)),
            Some(VideoQuality::Low)
        );
        assert_eq!(
            quality_transition(VideoQuality::High, 1, 0, Duration::from_secs(30)),
            None
        );
    }

    #[test]
    fn recovers_after_three_good_samples() {
        assert_eq!(
            quality_transition(VideoQuality::Low, 0, 3, Duration::from_secs(30)),
            Some(VideoQuality::High)
        );
        assert_eq!(
            quality_transition(VideoQuality::Low, 0, 2, Duration::from_secs(30)),
            None
        );
    }

    #[test]
    fn screen_bitrate_scales_with_size_and_quality() {
        let small = super::screen_bitrate(640, 360, VideoQuality::High);
        let large = super::screen_bitrate(1920, 1080, VideoQuality::High);
        assert!(large > small, "large={large} small={small}");
        assert!(small >= 600_000 && large <= 4_000_000);
        let low = super::screen_bitrate(1920, 1080, VideoQuality::Low);
        assert!(low < large, "low={low} high={large}");
        // 极小窗口也夹在下限
        assert_eq!(super::screen_bitrate(16, 16, VideoQuality::Low), 300_000);
    }

    #[test]
    fn respects_cooldown() {
        assert_eq!(
            quality_transition(VideoQuality::High, 5, 0, Duration::from_secs(3)),
            None
        );
    }

    #[test]
    fn deafen_mutes_remote_audio_and_preserves_local_mute() {
        assert!(super::remote_audio_muted(true, false));
        assert!(super::remote_audio_muted(true, true));
        assert!(super::remote_audio_muted(false, true));
        assert!(!super::remote_audio_muted(false, false));
    }
}
