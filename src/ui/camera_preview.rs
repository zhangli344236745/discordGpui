//! 加入语音前的摄像头预览：设备、画质与权限检查。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;

use gpui_kit::component::{h_flex, v_flex};

/// 渲染预览弹层；未打开时返回空元素。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.camera_preview_open {
        return div().into_any_element();
    }
    let (width, height) = app.camera_preview_size.unwrap_or((16, 9));
    let preview_w: f32 = 560.0;
    let preview_h = (preview_w * height as f32 / width.max(1) as f32).clamp(240.0, 420.0);
    let resolution = app
        .camera_preview_size
        .map(|(width, height)| format!("{width}×{height}"))
        .unwrap_or_else(|| "等待画面".into());

    let mut stage = div()
        .relative()
        .w(px(preview_w))
        .h(px(preview_h))
        .rounded(px(6.))
        .overflow_hidden()
        .bg(rgb(palette::bg_rail()));
    if let Some(frame) = app.camera_preview_image.clone() {
        stage = stage.child(
            img(ImageSource::Render(frame))
                .w_full()
                .h_full()
                .object_fit(ObjectFit::Cover),
        );
    } else {
        stage = stage.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.))
                .text_color(rgb(palette::text_dim()))
                .child(app.camera_preview_note.clone().unwrap_or_else(|| "正在打开摄像头…".into())),
        );
    }

    let mut card = v_flex()
        .w(px(600.))
        .gap_3()
        .p_4()
        .rounded(px(10.))
        .bg(rgb(palette::bg_chat()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("摄像头预览")),
                )
                .child(
                    div()
                        .id("camera-preview-close")
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(crate::i18n::t("关闭"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.stop_camera_preview(cx)
                        })),
                ),
        )
        .child(stage)
        .child(
            h_flex()
                .gap_4()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(if crate::i18n::is_en() {
                    format!("Device: {}", app.camera_device_label())
                } else {
                    format!("设备：{}", app.camera_device_label())
                })
                .child(if crate::i18n::is_en() {
                    format!("Quality: {}", app.voice_camera_quality.label())
                } else {
                    format!("画质：{}", app.voice_camera_quality.label())
                })
                .child(if crate::i18n::is_en() {
                    format!("Resolution: {resolution}")
                } else {
                    format!("分辨率：{resolution}")
                }),
        );

    if let Some(note) = &app.camera_preview_note
        && app.camera_preview_image.is_some()
    {
        card = card.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::danger()))
                .child(note.clone()),
        );
    }

    card = card.child(
        h_flex()
            .justify_end()
            .gap_2()
            .child(
                div()
                    .id("camera-preview-device")
                    .px_3()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_sidebar()))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(crate::i18n::t("切换摄像头"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cycle_camera_device(cx)
                    })),
            )
            .child(
                div()
                    .id("camera-preview-quality")
                    .px_3()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_sidebar()))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(crate::i18n::t("切换画质"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cycle_camera_quality(cx)
                    })),
            ),
    );

    v_flex()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .bg(rgba(0x00000099))
                .id("camera-preview-backdrop")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.stop_camera_preview(cx)
                })),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(card),
        )
        .into_any_element()
}
