//! macOS 摄像头采集：AVFoundation（native/camera_capture.mm）→ I420 → LiveKit 视频源。

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::{Mutex, OnceLock};

use async_channel::{Receiver, Sender};
use livekit::webrtc::prelude::*;
use livekit::webrtc::video_source::native::NativeVideoSource;

use super::CameraPreviewFrame;

#[repr(C)]
struct NativeCameraHandle {
    session: *mut c_void,
    delegate: *mut c_void,
}

type FrameCallback = extern "C" fn(*const u8, *const u8, c_int, c_int, c_int, c_int);

const CAMERA_NAME_MAX: usize = 256;

#[repr(C)]
struct NativeCameraInfo {
    id: [c_char; CAMERA_NAME_MAX],
    name: [c_char; CAMERA_NAME_MAX],
}

unsafe extern "C" {
    fn dgpu_camera_list(out: *mut NativeCameraInfo, max: c_int) -> c_int;
    fn dgpu_camera_start_device(
        device_id: *const c_char,
        preset: c_int,
        callback: FrameCallback,
        out_width: *mut c_int,
        out_height: *mut c_int,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut NativeCameraHandle;
    fn dgpu_camera_stop(handle: *mut NativeCameraHandle);
}

fn c_buffer_to_string(buffer: &[c_char]) -> String {
    let bytes: Vec<u8> = buffer
        .iter()
        .take_while(|value| **value != 0)
        .map(|value| *value as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// 采集句柄：Drop 时停止会话。
pub struct CameraSession {
    handle: *mut NativeCameraHandle,
}

// 句柄只在语音线程创建与释放；AVFoundation 内部保证队列安全。
unsafe impl Send for CameraSession {}

impl Drop for CameraSession {
    fn drop(&mut self) {
        clear_preview();
        unsafe { dgpu_camera_stop(self.handle) };
    }
}

/// 全局帧目标：C 回调没有 userdata，这里只支持单路摄像头。
static SINK: OnceLock<Mutex<Option<NativeVideoSource>>> = OnceLock::new();

fn sink() -> &'static Mutex<Option<NativeVideoSource>> {
    SINK.get_or_init(|| Mutex::new(None))
}

/// 预览输出：不影响发布链路；同一时间只支持一个摄像头会话。
static PREVIEW: OnceLock<Mutex<Option<Sender<CameraPreviewFrame>>>> = OnceLock::new();
static PREVIEW_LAST: OnceLock<Mutex<Option<std::time::Instant>>> = OnceLock::new();

fn preview_sender() -> &'static Mutex<Option<Sender<CameraPreviewFrame>>> {
    PREVIEW.get_or_init(|| Mutex::new(None))
}

fn preview_last() -> &'static Mutex<Option<std::time::Instant>> {
    PREVIEW_LAST.get_or_init(|| Mutex::new(None))
}

fn clear_preview() {
    if let Ok(mut guard) = preview_sender().lock() {
        *guard = None;
    }
    if let Ok(mut guard) = preview_last().lock() {
        *guard = None;
    }
}

fn emit_preview(y: &[u8], uv: &[u8], width: usize, height: usize, stride_y: usize, stride_uv: usize) {
    let sender = preview_sender()
        .lock()
        .ok()
        .and_then(|guard| guard.clone());
    let Some(sender) = sender else {
        return;
    };
    use std::sync::atomic::{AtomicBool, Ordering};
    static LOGGED: AtomicBool = AtomicBool::new(false);
    if !LOGGED.swap(true, Ordering::Relaxed) {
        eprintln!("[voice] camera preview first frame {width}x{height}");
    }
    if let Ok(mut last) = preview_last().lock() {
        if let Some(previous) = *last
            && previous.elapsed() < std::time::Duration::from_millis(66)
        {
            return;
        }
        *last = Some(std::time::Instant::now());
    }

    let buffer = super::yuv::nv12_to_i420(y, uv, width, height, stride_y, stride_uv);
    let (y_plane, u_plane, v_plane) = buffer.data();
    let (sy, su, sv) = buffer.strides();
    let mut bgra = vec![0u8; width * height * 4];
    livekit::webrtc::native::yuv_helper::i420_to_bgra(
        y_plane,
        sy,
        u_plane,
        su,
        v_plane,
        sv,
        &mut bgra,
        (width * 4) as u32,
        width as i32,
        height as i32,
    );
    // 本端预览水平镜像，和正式语音预览保持一致。
    super::mirror_bgra(&mut bgra, width as u32, height as u32);
    let _ = sender.try_send(CameraPreviewFrame {
        width: width as u32,
        height: height as u32,
        bgra: std::sync::Arc::new(bgra),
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
    let (w, h) = (width as usize, height as usize);
    log_first_frame("camera", w, h);
    let sy = stride_y.max(0) as usize;
    let suv = stride_uv.max(0) as usize;
    let y_slice = unsafe { std::slice::from_raw_parts(y, sy * h) };
    let uv_slice = unsafe { std::slice::from_raw_parts(uv, suv * h.div_ceil(2)) };
    emit_preview(y_slice, uv_slice, w, h, sy, suv);
    let Some(source) = sink().lock().ok().and_then(|guard| guard.clone()) else {
        return;
    };

    let (w32, h32) = (w as u32, h as u32);
    let buffer = I420Buffer::new(w32, h32);
    unsafe {
        // I420Buffer 没有可变访问器；底层内存由本进程独占，且写入期间无其他引用。
        let (dst_y, dst_u, dst_v) = buffer.data();
        let y_src = y_slice;
        let uv_src = uv_slice;

        let dst_y_ptr = dst_y.as_ptr() as *mut u8;
        let dst_u_ptr = dst_u.as_ptr() as *mut u8;
        let dst_v_ptr = dst_v.as_ptr() as *mut u8;
        let stride_dst_y = w;
        let stride_dst_uv = w.div_ceil(2);

        for row in 0..h {
            std::ptr::copy_nonoverlapping(
                y_src.as_ptr().add(row * stride_y as usize),
                dst_y_ptr.add(row * stride_dst_y),
                w,
            );
        }
        for row in 0..h.div_ceil(2) {
            for col in 0..w.div_ceil(2) {
                let uv_offset = row * stride_uv as usize + col * 2;
                *dst_u_ptr.add(row * stride_dst_uv + col) = *uv_src.get_unchecked(uv_offset);
                *dst_v_ptr.add(row * stride_dst_uv + col) =
                    *uv_src.get_unchecked(uv_offset + 1);
            }
        }
    }

    let frame = VideoFrame::new(VideoRotation::VideoRotation0, buffer);
    source.capture_frame(&frame);
}

fn log_first_frame(kind: &str, width: usize, height: usize) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static LOGGED: AtomicBool = AtomicBool::new(false);
    if !LOGGED.swap(true, Ordering::Relaxed) {
        eprintln!("[voice] {kind} capture first frame {width}x{height}");
    }
}

/// 枚举可用摄像头：`(uniqueID, 本地化名称)`。
pub fn list() -> Vec<(String, String)> {
    let mut items: Vec<NativeCameraInfo> = (0..16)
        .map(|_| NativeCameraInfo {
            id: [0; CAMERA_NAME_MAX],
            name: [0; CAMERA_NAME_MAX],
        })
        .collect();
    let count = unsafe { dgpu_camera_list(items.as_mut_ptr(), items.len() as c_int) };
    items
        .into_iter()
        .take(count.max(0) as usize)
        .map(|item| {
            (
                c_buffer_to_string(&item.id),
                c_buffer_to_string(&item.name),
            )
        })
        .filter(|(id, _)| !id.is_empty())
        .collect()
}

fn start_native(
    device_id: Option<&str>,
    preset: i32,
) -> Result<(*mut NativeCameraHandle, (u32, u32)), String> {
    let device = device_id
        .filter(|value| !value.is_empty())
        .and_then(|value| CString::new(value).ok());
    let device_ptr = device
        .as_ref()
        .map(|value| value.as_ptr())
        .unwrap_or(std::ptr::null());

    let mut width = 0i32;
    let mut height = 0i32;
    let mut err = [0i8; 256];
    let handle = unsafe {
        dgpu_camera_start_device(
            device_ptr,
            preset,
            on_frame,
            &mut width,
            &mut height,
            err.as_mut_ptr(),
            err.len(),
        )
    };
    if handle.is_null() {
        let message = unsafe { CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .to_string();
        return Err(if message.is_empty() {
            "摄像头启动失败".to_string()
        } else {
            message
        });
    }
    let dims = (width.max(2) as u32, height.max(2) as u32);
    Ok((handle, dims))
}

/// 启动指定摄像头；`preset` 0=480p、1=720p、2=1080p。
pub fn start(
    device_id: Option<&str>,
    preset: i32,
) -> Result<(CameraSession, NativeVideoSource, (u32, u32)), String> {
    let (handle, dims) = start_native(device_id, preset)?;
    let (width, height) = dims;
    let source = NativeVideoSource::new(VideoResolution { width, height }, false);
    if let Ok(mut guard) = sink().lock() {
        *guard = Some(source.clone());
    }
    Ok((CameraSession { handle }, source, dims))
}

/// 启动仅预览会话：不建立 LiveKit 视频源，帧通过通道交给 UI。
pub fn start_preview(
    device_id: Option<&str>,
    preset: i32,
) -> Result<(CameraSession, Receiver<CameraPreviewFrame>, (u32, u32)), String> {
    clear_preview();
    let (sender, receiver) = async_channel::bounded(2);
    if let Ok(mut guard) = preview_sender().lock() {
        *guard = Some(sender);
    }
    match start_native(device_id, preset) {
        Ok((handle, dims)) => Ok((CameraSession { handle }, receiver, dims)),
        Err(error) => {
            clear_preview();
            Err(error)
        }
    }
}
