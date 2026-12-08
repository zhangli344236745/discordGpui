#ifndef DGPUI_CAMERA_CAPTURE_H
#define DGPUI_CAMERA_CAPTURE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// NV12 帧回调：Y 平面 + UV 交织平面 + 尺寸/步长。
/// 回调在采集队列上调用，数据仅在调用期间有效。
typedef void (*dgpu_frame_cb)(const uint8_t *y,
                              const uint8_t *uv,
                              int width,
                              int height,
                              int stride_y,
                              int stride_uv);

typedef struct dgpu_camera_t {
  void *session;
  void *delegate;
} dgpu_camera_t;

/// 摄像头信息：id 为 AVFoundation uniqueID，name 为本地化名称。
#define DGPUI_CAMERA_ID_MAX 256
typedef struct dgpu_camera_info {
  char id[DGPUI_CAMERA_ID_MAX];
  char name[DGPUI_CAMERA_ID_MAX];
} dgpu_camera_info;

/// 枚举摄像头，返回写入数量（最多 max 个）。
int dgpu_camera_list(dgpu_camera_info *out, int max);

/// 启动指定摄像头；device_id 为空时使用系统默认。
/// preset：0=480p，1=720p，2=1080p；失败返回 NULL 并写入 err。
/// out_width/out_height 返回实际生效的采集分辨率（预设不可用时为回退值）。
dgpu_camera_t *dgpu_camera_start_device(const char *device_id,
                                        int preset,
                                        dgpu_frame_cb callback,
                                        int *out_width,
                                        int *out_height,
                                        char *err,
                                        size_t err_len);

/// 停止并释放。
void dgpu_camera_stop(dgpu_camera_t *handle);

#ifdef __cplusplus
}
#endif

#endif
