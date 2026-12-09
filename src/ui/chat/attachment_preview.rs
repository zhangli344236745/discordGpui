//! 附件预览弹层：点击消息里的附件卡打开，图片与文件都给出放大的详情视图。
//! Demo 没有真实文件，预览区是带图标的占位块；「复制文件名」用剪贴板模拟下载。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::ico;

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

/// 弹层主体：遮罩 + 居中卡片（头部 / 预览区 / 底部操作）。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let Some(attachment) = app.attachment_preview.clone() else {
        return div().into_any_element();
    };
    let name = attachment.name.clone();
    let size = attachment.size;
    let is_image = attachment.is_image();
    let url = attachment.url.clone();
    let image = if is_image && !url.is_empty() {
        app.ensure_image(&url, cx)
    } else {
        None
    };
    let preview: AnyElement = if let Some(render) = image {
        img(ImageSource::Render(render))
            .max_w_full()
            .max_h(px(320.))
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    } else if is_image && !url.is_empty() {
        v_flex()
            .gap_2()
            .items_center()
            .child(ico(IconName::Image, Size::Size(px(64.))))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(crate::i18n::t("正在加载图片…")),
            )
            .into_any_element()
    } else {
        v_flex()
            .gap_2()
            .items_center()
            .child(
                div()
                    .w(px(132.))
                    .h(px(132.))
                    .rounded_full()
                    .bg(rgb(palette::bg_rail()))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(palette::text_dim()))
                    .child(ico(
                        if is_image {
                            IconName::Image
                        } else {
                            IconName::FileText
                        },
                        Size::Size(px(72.)),
                    )),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(if url.is_empty() {
                        "这是本地演示附件，没有可访问的文件地址"
                    } else {
                        "该文件没有内嵌预览，可在浏览器打开"
                    }),
            )
            .into_any_element()
    };

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(0x000000cc))
        .id("attachment-preview-backdrop")
        .on_click(cx.listener(|this, _, _, cx| {
            this.close_attachment_preview(cx);
        }))
        .child(
            v_flex()
                .id("attachment-preview-card")
                .w(px(560.))
                .overflow_hidden()
                .rounded(px(10.))
                .bg(rgb(palette::bg_chat()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .shadow_lg()
                .child(
                    h_flex()
                        .px_4()
                        .h(px(52.))
                        .gap_3()
                        .items_center()
                        .border_b_1()
                        .border_color(rgb(palette::border_default()))
                        .child(
                            div()
                                .w(px(30.))
                                .h(px(30.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.))
                                .bg(rgb(palette::bg_channel_hover()))
                                .text_color(rgb(palette::text_secondary()))
                                .child(ico(
                                    if is_image {
                                        IconName::Image
                                    } else {
                                        IconName::FileText
                                    },
                                    Size::Small,
                                )),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_muted()))
                                        .child(format!(
                                            "{} · {size}",
                                            if is_image { "图片" } else { "文件" }
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .w(px(28.))
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .text_color(rgb(palette::text_muted()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(ico(IconName::X, Size::Small))
                                .id("attachment-preview-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_attachment_preview(cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .h(px(320.))
                        .w_full()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .overflow_hidden()
                        .bg(rgb(palette::bg_attachment_preview()))
                        .child(preview)
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(format!("{name} · {size}")),
                        )
                        .when(app.attachment_notice.is_some(), |el| {
                            el.child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(app.attachment_notice.clone().unwrap_or_default()),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .px_4()
                        .h(px(56.))
                        .gap_3()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(crate::i18n::t("点击预览外的区域或 X 关闭")),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .when(!url.is_empty(), |el| {
                                    el.child(
                                        div()
                                            .h(px(34.))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .rounded(px(4.))
                                            .border_1()
                                            .border_color(rgb(palette::border_default()))
                                            .text_size(px(12.))
                                            .text_color(rgb(palette::text_secondary()))
                                            .hover(|el| {
                                                el.text_color(rgb(palette::text_primary()))
                                            })
                                            .id("attachment-preview-save")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.save_attachment_to_disk(cx);
                                            }))
                                            .child(crate::i18n::t("保存到本地")),
                                    )
                                    .child(
                                        div()
                                            .h(px(34.))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .rounded(px(4.))
                                            .border_1()
                                            .border_color(rgb(palette::border_default()))
                                            .text_size(px(12.))
                                            .text_color(rgb(palette::text_secondary()))
                                            .hover(|el| {
                                                el.text_color(rgb(palette::text_primary()))
                                            })
                                            .id("attachment-preview-copy")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.copy_attachment_link(cx);
                                            }))
                                            .child(crate::i18n::t("复制链接")),
                                    )
                                })
                                .child({
                                    let url = url.clone();
                                    div()
                                        .h(px(34.))
                                        .px_4()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .rounded(px(4.))
                                        .bg(rgb(palette::accent()))
                                        .text_color(rgb(palette::WHITE))
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .hover(|el| el.bg(rgb(palette::accent_hover())))
                                        .id("attachment-preview-download")
                                        .child(ico(
                                            if url.is_empty() {
                                                IconName::Copy
                                            } else {
                                                IconName::ExternalLink
                                            },
                                            Size::XSmall,
                                        ))
                                        .child(if url.is_empty() {
                                            "复制文件名"
                                        } else {
                                            "打开原文件"
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if url.is_empty() {
                                                this.copy_attachment_name(cx);
                                            } else {
                                                super::messages::open_external(&url);
                                                this.close_attachment_preview(cx);
                                            }
                                        }))
                                }),
                        ),
                ),
        )
        .into_any_element()
}
