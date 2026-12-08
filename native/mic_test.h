#ifndef DGPUI_MIC_TEST_H
#define DGPUI_MIC_TEST_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/// 实时电平回调：0–100。
typedef void (*dgpu_mic_level_cb)(int level);

typedef struct dgpu_mic_t {
  void *engine;
  void *file;
} dgpu_mic_t;

/// 启动麦克风测试：采集到 path（WAV），并回调实时电平。
/// 失败返回 NULL 并写入 err。
dgpu_mic_t *dgpu_mic_start(const char *path,
                           dgpu_mic_level_cb callback,
                           char *err,
                           size_t err_len);

/// 停止采集并关闭输出文件。
void dgpu_mic_stop(dgpu_mic_t *handle);

#ifdef __cplusplus
}
#endif

#endif
