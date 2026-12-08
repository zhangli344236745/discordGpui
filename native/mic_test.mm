//! 原生麦克风测试（AVAudioEngine）。
//!
//! 与 ffmpeg 子进程不同，本模块在应用进程内采集，直接使用应用自己的麦克风授权。

#import <AVFAudio/AVFAudio.h>
#import <AVFoundation/AVFoundation.h>
#import <Foundation/Foundation.h>

#include <math.h>
#include <stdlib.h>
#include <string.h>

#include "mic_test.h"

static void dgpu_mic_set_error(char *err, size_t err_len, NSString *message) {
  if (err == NULL || err_len == 0) {
    return;
  }
  const char *text = message.UTF8String;
  if (text == NULL) {
    err[0] = '\0';
    return;
  }
  strncpy(err, text, err_len - 1);
  err[err_len - 1] = '\0';
}

dgpu_mic_t *dgpu_mic_start(const char *path,
                           dgpu_mic_level_cb callback,
                           char *err,
                           size_t err_len) {
  if (path == NULL || path[0] == '\0') {
    dgpu_mic_set_error(err, err_len, @"输出路径为空");
    return NULL;
  }

  // 权限：首次会弹系统授权框；调用方在后台线程启动。
  AVAuthorizationStatus status = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
  if (status == AVAuthorizationStatusNotDetermined) {
    dispatch_semaphore_t semaphore = dispatch_semaphore_create(0);
    [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio
                             completionHandler:^(BOOL granted) {
                               (void)granted;
                               dispatch_semaphore_signal(semaphore);
                             }];
    dispatch_semaphore_wait(semaphore, dispatch_time(DISPATCH_TIME_NOW, (int64_t)(8 * NSEC_PER_SEC)));
    status = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
  }
  if (status != AVAuthorizationStatusAuthorized) {
    dgpu_mic_set_error(err, err_len, @"麦克风权限未授权");
    return NULL;
  }

  AVAudioEngine *engine = [[AVAudioEngine alloc] init];
  AVAudioInputNode *input = engine.inputNode;
  AVAudioFormat *format = [input inputFormatForBus:0];
  if (format == nil || format.sampleRate <= 0) {
    dgpu_mic_set_error(err, err_len, @"没有可用的麦克风输入");
    return NULL;
  }

  NSString *output = [NSString stringWithUTF8String:path];
  NSURL *url = [NSURL fileURLWithPath:output];
  NSDictionary *settings = @{
    AVFormatIDKey : @(kAudioFormatLinearPCM),
    AVSampleRateKey : @(format.sampleRate),
    AVNumberOfChannelsKey : @(format.channelCount),
    AVLinearPCMBitDepthKey : @16,
    AVLinearPCMIsFloatKey : @NO,
    AVLinearPCMIsBigEndianKey : @NO,
    AVLinearPCMIsNonInterleaved : @NO,
  };
  NSError *file_error = nil;
  AVAudioFile *file = [[AVAudioFile alloc] initForWriting:url
                                                 settings:settings
                                             commonFormat:AVAudioPCMFormatFloat32
                                              interleaved:NO
                                                    error:&file_error];
  if (file == nil) {
    dgpu_mic_set_error(err, err_len, file_error.localizedDescription ?: @"无法创建录音文件");
    return NULL;
  }

  [input installTapOnBus:0
              bufferSize:4800
                  format:format
                   block:^(AVAudioPCMBuffer *buffer, AVAudioTime *when) {
                     (void)when;
                     if (buffer == nil || buffer.frameLength == 0) {
                       return;
                     }
                     if (callback != NULL) {
                       float sum = 0.0f;
                       size_t count = 0;
                       if (buffer.floatChannelData != NULL) {
                         AVAudioChannelCount channels = buffer.format.channelCount;
                         for (AVAudioChannelCount channel = 0; channel < channels; channel++) {
                           const float *samples = buffer.floatChannelData[channel];
                           for (AVAudioFrameCount index = 0; index < buffer.frameLength; index++) {
                             float sample = samples[index];
                             sum += sample * sample;
                             count += 1;
                           }
                         }
                       }
                       int level = 0;
                       if (count > 0) {
                         float rms = sqrtf(sum / (float)count);
                         level = (int)(rms * 140.0f);
                         if (level < 0) {
                           level = 0;
                         } else if (level > 100) {
                           level = 100;
                         }
                       }
                       callback(level);
                     }
                     if (file != nil) {
                       NSError *write_error = nil;
                       if (![file writeFromBuffer:buffer error:&write_error]) {
                         NSLog(@"[dgpui] mic write failed: %@", write_error.localizedDescription);
                       }
                     }
                   }];

  [engine prepare];
  NSError *start_error = nil;
  if (![engine startAndReturnError:&start_error]) {
    [input removeTapOnBus:0];
    dgpu_mic_set_error(err, err_len, start_error.localizedDescription ?: @"麦克风启动失败");
    return NULL;
  }

  dgpu_mic_t *handle = (dgpu_mic_t *)calloc(1, sizeof(dgpu_mic_t));
  handle->engine = (__bridge_retained void *)engine;
  handle->file = (__bridge_retained void *)file;
  return handle;
}

void dgpu_mic_stop(dgpu_mic_t *handle) {
  if (handle == NULL) {
    return;
  }
  AVAudioEngine *engine = (__bridge_transfer AVAudioEngine *)handle->engine;
  AVAudioFile *file = (__bridge_transfer AVAudioFile *)handle->file;
  [engine.inputNode removeTapOnBus:0];
  [engine stop];
  // 显式释放，确保 WAV 尾部写盘。
  (void)file;
  free(handle);
}
