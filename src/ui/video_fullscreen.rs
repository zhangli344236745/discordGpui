//! 聚焦画面的全屏覆盖层：覆盖整个应用窗口，保留本端摄像头画中画。
//!
//! 进入方式：聚焦任意画面后按 `F`，或点击语音房间里的「全屏」。
//! 退出：`Esc`、`F` 或右上角「还原」。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;

use gpui_kit::component::h_flex;
use gpui_kit::prelude::FluentBuilder as _;

/// 渲染全屏视频层；没有聚焦画面时返回空元素。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let Some(tile) = app.focused_video_tile() else {
        return div().into_any_element();
    };
    let label = format!(
        "{} · {}",
        if tile.local {
            "你".to_string()
        } else {
            tile.identity.clone()
        },
        if tile.kind == "screen" {
            "屏幕"
        } else {
            "摄像头"
        }
    );
    let focused_key = (tile.identity.clone(), tile.kind.clone());
    let local_camera = app.local_camera_tile().filter(|candidate| {
        candidate.identity != focused_key.0 || candidate.kind != focused_key.1
    });

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(rgb(palette::bg_rail()))
        .id("video-fullscreen")
        .child(
            img(ImageSource::Render(tile.frame.clone()))
                .w_full()
                .h_full()
                .object_fit(ObjectFit::Contain),
        )
        .child(
            h_flex()
                .absolute()
                .top(px(12.))
                .left(px(16.))
                .right(px(16.))
                .items_center()
                .justify_between()
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgba(0x000000AA))
                        .text_size(px(12.))
                        .text_color(rgb(palette::WHITE))
                        .child(label),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded(px(4.))
                                .bg(rgba(0x000000AA))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(crate::i18n::t("F / Esc 退出")),
                        )
                        .child(
                            div()
                                .id("video-fullscreen-close")
                                .px_3()
                                .py_1()
                                .rounded(px(4.))
                                .bg(rgb(palette::accent()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::WHITE))
                                .hover(|el| el.bg(rgb(palette::accent_hover())))
                                .child(crate::i18n::t("还原"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_video_fullscreen(cx);
                                })),
                        ),
                ),
        )
        .when(local_camera.is_some(), |el| {
            let local = local_camera.clone().unwrap_or_else(|| tile.clone());
            let key = (local.identity.clone(), local.kind.clone());
            el.child(
                div()
                    .id("video-fullscreen-pip")
                    .absolute()
                    .right(px(16.))
                    .bottom(px(16.))
                    .w(px(180.))
                    .h(px(101.))
                    .rounded(px(6.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(palette::text_primary()))
                    .child(
                        img(ImageSource::Render(local.frame.clone()))
                            .w_full()
                            .h_full()
                            .object_fit(ObjectFit::Cover),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(6.))
                            .bottom(px(6.))
                            .px_1p5()
                            .py_0p5()
                            .rounded(px(3.))
                            .bg(rgba(0x000000AA))
                            .text_size(px(9.))
                            .text_color(rgb(palette::WHITE))
                            .child(crate::i18n::t("你")),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_video_focus(&key.0, &key.1, cx);
                    })),
            )
        })
        .into_any_element()
}
