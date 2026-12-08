//! macOS 屏幕采集：CGDisplayStream（native/screen_capture.mm）→ I420 → LiveKit 视频源。

use std::borrow::Cow;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::{Mutex, OnceLock};

use async_channel::{Receiver, Sender};
use livekit::webrtc::audio_frame::AudioFrame;
use livekit::webrtc::audio_source::AudioSourceOptions;
use livekit::webrtc::audio_source::native::NativeAudioSource;
use livekit::webrtc::prelude::*;
use livekit::webrtc::video_source::native::NativeVideoSource;

use super::yuv::nv12_to_i420;

#[repr(C)]
struct NativeScreenHandle {
    stream: *mut c_void,
}

type FrameCallback = extern "C" fn(*const u8, *const u8, c_int, c_int, c_int, c_int);
type AudioCallback = extern "C" fn(*const i16, c_int, c_int, c_int);

unsafe extern "C" {
    fn dgpu_screen_list_json(err: *mut c_char, err_len: usize) -> *mut c_char;
    #[allow(clippy::too_many_arguments)]
    fn dgpu_screen_start_target(
        target_id: u32,
        is_window: c_int,
        max_width: c_int,
        max_height: c_int,
        fps: c_int,
        audio_callback: Option<AudioCallback>,
        out_audio: *mut c_int,
        callback: FrameCallback,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut NativeScreenHandle;
    fn dgpu_free_string(value: *mut c_char);
    fn dgpu_screen_start(
        callback: FrameCallback,
        max_width: c_int,
        max_height: c_int,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut NativeScreenHandle;
    fn dgpu_screen_stop(handle: *mut NativeScreenHandle);
}

pub struct ScreenSession {
    handle: *mut NativeScreenHandle,
}

unsafe impl Send for ScreenSession {}

impl Drop for ScreenSession {
    fn drop(&mut self) {
        clear_audio_sender();
        unsafe { dgpu_screen_stop(self.handle) };
    }
}

/// 一次屏幕共享的采集结果：视频源 + 可选系统音频。
pub struct ScreenCapture {
    pub session: ScreenSession,
    pub video: NativeVideoSource,
    pub width: u32,
    pub height: u32,
    /// `(音频源, PCM 接收端)`；仅系统音频采集成功时存在。
    pub audio: Option<(NativeAudioSource, Receiver<Vec<i16>>)>,
}

static SINK: OnceLock<Mutex<Option<NativeVideoSource>>> = OnceLock::new();

fn sink() -> &'static Mutex<Option<NativeVideoSource>> {
    SINK.get_or_init(|| Mutex::new(None))
}

/// 系统音频回调 → 异步通道；屏幕会话结束时清空发送端。
static AUDIO_TX: OnceLock<Mutex<Option<Sender<Vec<i16>>>>> = OnceLock::new();

fn audio_sender() -> &'static Mutex<Option<Sender<Vec<i16>>>> {
    AUDIO_TX.get_or_init(|| Mutex::new(None))
}

fn clear_audio_sender() {
    if let Ok(mut guard) = audio_sender().lock() {
        *guard = None;
    }
}

extern "C" fn on_audio(
    samples: *const i16,
    frames: c_int,
    channels: c_int,
    sample_rate: c_int,
) {
    if samples.is_null()
        || frames <= 0
        || channels != 2
        || sample_rate != 48_000
    {
        return;
    }
    use std::sync::atomic::{AtomicBool, Ordering};
    static LOGGED: AtomicBool = AtomicBool::new(false);
    if !LOGGED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "[voice] screen audio first frame {frames}x{channels}@{sample_rate}Hz"
        );
    }
    let count = frames as usize * channels as usize;
    let data = unsafe { std::slice::from_raw_parts(samples, count) }.to_vec();
    if let Some(sender) = audio_sender().lock().ok().and_then(|guard| guard.clone()) {
        let _ = sender.try_send(data);
    }
}

/// 把 PCM 切成 10ms 帧，写入 LiveKit 原生音频源。
pub fn spawn_audio_pump(source: NativeAudioSource, receiver: Receiver<Vec<i16>>) {
    const SAMPLE_RATE: u32 = 48_000;
    const CHANNELS: usize = 2;
    const FRAME_SAMPLES: usize = 480 * CHANNELS;
    tokio::spawn(async move {
        let mut carry: Vec<i16> = Vec::new();
        while let Ok(mut samples) = receiver.recv().await {
            carry.append(&mut samples);
            while carry.len() >= FRAME_SAMPLES {
                let chunk: Vec<i16> = carry.drain(..FRAME_SAMPLES).collect();
                let frame = AudioFrame {
                    data: Cow::Owned(chunk),
                    sample_rate: SAMPLE_RATE,
                    num_channels: CHANNELS as u32,
                    samples_per_channel: 480,
                };
                let _ = source.capture_frame(&frame).await;
            }
        }
    });
}

extern "C" fn on_frame(
    y: *const u8,
    uv: *const u8,
    width: c_int,
    height: c_int,
    stride_y: c_int,
    stride_uv: c_int,
) {
    if y.is_null() || uv.is_null() || width <= 0 || height <= 0 {
        return;
    }
    let Some(source) = sink().lock().ok().and_then(|guard| guard.clone()) else {
        return;
    };
    let (w, h) = (width as usize, height as usize);
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static LOGGED: AtomicBool = AtomicBool::new(false);
        if !LOGGED.swap(true, Ordering::Relaxed) {
            eprintln!("[voice] screen capture first frame {w}x{h}");
        }
    }
    let (sy, suv) = (stride_y.max(0) as usize, stride_uv.max(0) as usize);
    let y_slice = unsafe { std::slice::from_raw_parts(y, sy * h) };
    let uv_slice = unsafe { std::slice::from_raw_parts(uv, suv * h.div_ceil(2)) };
    let buffer = nv12_to_i420(y_slice, uv_slice, w, h, sy, suv);
    let frame = VideoFrame::new(VideoRotation::VideoRotation0, buffer);
    source.capture_frame(&frame);
}

/// 启动主屏采集（最大 1280x720，无系统音频）。
pub fn start() -> Result<ScreenCapture, String> {
    clear_audio_sender();
    let source = NativeVideoSource::new(
        VideoResolution {
            width: 1280,
            height: 720,
        },
        false,
    );
    if let Ok(mut guard) = sink().lock() {
        *guard = Some(source.clone());
    }

    let mut err = [0i8; 256];
    let handle = unsafe { dgpu_screen_start(on_frame, 1280, 720, err.as_mut_ptr(), err.len()) };
    if handle.is_null() {
        if let Ok(mut guard) = sink().lock() {
            *guard = None;
        }
        let message = unsafe { CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .to_string();
        return Err(if message.is_empty() {
            "屏幕采集启动失败".to_string()
        } else {
            message
        });
    }
    Ok(ScreenCapture {
        session: ScreenSession { handle },
        video: source,
        width: 1280,
        height: 720,
        audio: None,
    })
}


/// 枚举可共享的显示器与窗口。
pub fn list_targets() -> Result<Vec<super::ScreenTarget>, String> {
    let mut err = [0i8; 256];
    let raw = unsafe { dgpu_screen_list_json(err.as_mut_ptr(), err.len()) };
    if raw.is_null() {
        let message = unsafe { CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .to_string();
        return Err(if message.is_empty() {
            "无法枚举共享目标".to_string()
        } else {
            message
        });
    }
    let json = unsafe { CStr::from_ptr(raw) }
        .to_string_lossy()
        .to_string();
    unsafe { dgpu_free_string(raw) };

    let items: serde_json::Value =
        serde_json::from_str(&json).map_err(|error| format!("解析共享目标失败：{error}"))?;
    let mut targets = Vec::new();
    for item in items.as_array().into_iter().flatten() {
        let Some(id) = item.get("id").and_then(|value| value.as_u64()) else {
            continue;
        };
        targets.push(super::ScreenTarget {
            id: id as u32,
            kind: item
                .get("kind")
                .and_then(|value| value.as_str())
                .unwrap_or("display")
                .to_string(),
            title: item
                .get("title")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            app: item
                .get("app")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            width: item
                .get("width")
                .and_then(|value| value.as_u64())
                .unwrap_or(0) as u32,
            height: item
                .get("height")
                .and_then(|value| value.as_u64())
                .unwrap_or(0) as u32,
        });
    }
    Ok(targets)
}

/// 按指定显示器/窗口启动共享。
///
/// `max_width`/`max_height` 为缩放后的目标尺寸；`fps` 为采集帧率；
/// `share_audio` 为 true 时尝试采集系统音频，失败会回退为纯视频。
pub fn start_target(
    target: &super::ScreenTarget,
    max_width: u32,
    max_height: u32,
    fps: u32,
    share_audio: bool,
) -> Result<ScreenCapture, String> {
    let (width, height) = (
        max_width.clamp(2, 4096),
        max_height.clamp(2, 4096),
    );
    let source = NativeVideoSource::new(VideoResolution { width, height }, false);
    if let Ok(mut guard) = sink().lock() {
        *guard = Some(source.clone());
    }

    let (audio_tx, audio_rx) = async_channel::bounded(32);
    if share_audio {
        if let Ok(mut guard) = audio_sender().lock() {
            *guard = Some(audio_tx);
        }
    } else {
        clear_audio_sender();
    }

    let mut err = [0i8; 256];
    let mut out_audio = 0;
    let handle = unsafe {
        dgpu_screen_start_target(
            target.id,
            i32::from(target.kind == "window"),
            width as c_int,
            height as c_int,
            fps as c_int,
            share_audio.then_some(on_audio),
            &mut out_audio,
            on_frame,
            err.as_mut_ptr(),
            err.len(),
        )
    };
    if handle.is_null() {
        clear_audio_sender();
        if let Ok(mut guard) = sink().lock() {
            *guard = None;
        }
        let message = unsafe { CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .to_string();
        return Err(if message.is_empty() {
            "屏幕共享启动失败".to_string()
        } else {
            message
        });
    }

    let audio = if share_audio && out_audio != 0 {
        let audio_source = NativeAudioSource::new(AudioSourceOptions::default(), 48_000, 2, 0);
        Some((audio_source, audio_rx))
    } else {
        clear_audio_sender();
        None
    };
    Ok(ScreenCapture {
        session: ScreenSession { handle },
        video: source,
        width,
        height,
        audio,
    })
}
