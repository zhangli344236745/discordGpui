use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::DiscordApp;
use super::command_picker;
use crate::data::Attachment;
use crate::ui::theme::palette;
use crate::ui::{
    avatar,
    chat::{attachment_picker, emoji_picker, gif_picker, poll_composer, schedule_dialog, sticker_picker},
    ico,
};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};

/// 待发送附件条：显示文件名与大小，可一键移除。
fn attachment_chip(attachment: &Attachment, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let name = attachment.name.clone();
    let size = attachment.size;
    let is_image = attachment.is_image();

    h_flex()
        .w_full()
        .gap_2()
        .p_2()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .child(
            div()
                .w(px(32.))
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_composer()))
                .text_color(if is_image {
                    rgb(palette::accent())
                } else {
                    rgb(palette::text_secondary())
                })
                .child(ico(
                    if is_image {
                        IconName::FileImage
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
                        .text_size(px(12.5))
                        .text_color(rgb(palette::text_primary()))
                        .child(name),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if crate::i18n::is_en() {
                            format!("{size} · pending")
                        } else {
                            format!("{size} · 待发送")
                        }),
                ),
        )
        .child(
            div()
                .w(px(22.))
                .h(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_toolbar_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(ico(IconName::X, Size::XSmall))
                .id("composer-clear-attachment")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.clear_attachment(cx);
                })),
        )
}

/// 消息输入区：附件条 + 输入框 + 表情/发送按钮 + 表情与附件弹层。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    // 输入框 placeholder 由 app.reset_session 在切换会话时统一更新。
    let mut wrapper = v_flex().mx_4().mb_6().gap_2().relative();

    if app.command_query.is_some() {
        wrapper = wrapper.child(command_picker::render(app, cx));
    }
    if app.show_schedule {
        wrapper = wrapper.child(schedule_dialog::render(app, cx));
    }
    if !app.upload_jobs.is_empty() {
        let mut panel = v_flex()
            .gap_2()
            .p_2()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()));
        for (index, job) in app.upload_jobs.iter().enumerate() {
            let sent = job.sent.load(std::sync::atomic::Ordering::Relaxed);
            let ratio = if job.total == 0 {
                0.0
            } else {
                (sent as f32 / job.total as f32).clamp(0.0, 1.0)
            };
            let cancelled = job.cancel.load(std::sync::atomic::Ordering::Relaxed);
            let flag = job.cancel.clone();
            panel = panel.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(11.5))
                                            .text_color(rgb(palette::text_secondary()))
                                            .child(job.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(format!("{:.0}%", ratio * 100.0)),
                                    ),
                            )
                            .child(
                                div()
                                    .h(px(4.))
                                    .w_full()
                                    .rounded_full()
                                    .bg(rgb(palette::bg_composer()))
                                    .child(
                                        div()
                                            .h(px(4.))
                                            .w(relative(ratio))
                                            .rounded_full()
                                            .bg(rgb(palette::accent())),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .px_1()
                            .text_size(px(10.5))
                            .text_color(if cancelled {
                                rgb(palette::text_dim())
                            } else {
                                rgb(palette::danger())
                            })
                            .hover(|el| el.text_color(rgb(palette::text_primary())))
                            .id(format!("upload-cancel-{index}"))
                            .on_click(move |_, _, _| {
                                flag.store(true, std::sync::atomic::Ordering::Relaxed);
                            })
                            .child(if cancelled {
                                crate::i18n::t("取消中…")
                            } else {
                                crate::i18n::t("取消")
                            }),
                    ),
            );
        }
        wrapper = wrapper.child(panel);
    }
    if !app.attachment_drafts.is_empty() {
        let mut chips = v_flex().gap_2();
        for attachment in &app.attachment_drafts {
            chips = chips.child(attachment_chip(attachment, cx));
        }
        wrapper = wrapper.child(chips);
    }

    if app.voice_recorder.is_some() {
        wrapper = wrapper.child(
            h_flex()
                .w_full()
                .h(px(40.))
                .px_3()
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(ico(IconName::Mic, Size::XSmall).text_color(rgb(palette::danger())))
                .child({
                    let mut bars = h_flex().flex_1().gap_0p5().items_end().h(px(22.));
                    if app.voice_record_levels.is_empty() {
                        for _ in 0..24 {
                            bars = bars.child(
                                div()
                                    .w(px(2.))
                                    .h(px(4.))
                                    .rounded_full()
                                    .bg(rgb(palette::text_dim())),
                            );
                        }
                    } else {
                        for level in &app.voice_record_levels {
                            bars = bars.child(
                                div()
                                    .w(px(2.))
                                    .h(px(3. + (*level as f32 / 100.0) * 19.))
                                    .rounded_full()
                                    .bg(rgb(palette::danger())),
                            );
                        }
                    }
                    bars
                })
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(format!(
                            "{:02}:{:02} / 10:00",
                            app.voice_record_seconds / 60,
                            app.voice_record_seconds % 60
                        )),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(if app.voice_record_is_speaking() {
                            palette::success()
                        } else {
                            palette::text_dim()
                        }))
                        .child(crate::i18n::t(if app.voice_record_is_speaking() {
                            "检测到语音"
                        } else {
                            "环境安静"
                        })),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .text_size(px(11.))
                        .text_color(rgb(palette::danger()))
                        .id("voice-record-cancel")
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_voice_recording(cx)))
                        .child(crate::i18n::t("取消")),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::WHITE))
                        .id("voice-record-stop")
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_voice_message(cx)))
                        .child(crate::i18n::t("停止")),
                ),
        );
    }
    if let Some(preview) = &app.voice_preview {
        let mut bars = h_flex().flex_1().gap_0p5().items_end().h(px(24.));
        if preview.waveform.is_empty() {
            for _ in 0..24 {
                bars = bars.child(
                    div()
                        .w(px(2.))
                        .h(px(6.))
                        .rounded_full()
                        .bg(rgb(palette::text_dim())),
                );
            }
        } else {
            for value in &preview.waveform {
                bars = bars.child(
                    div()
                        .w(px(2.))
                        .h(px(4. + (*value as f32 / 100.0) * 20.))
                        .rounded_full()
                        .bg(rgb(palette::accent())),
                );
            }
        }
        wrapper = wrapper.child(
            h_flex()
                .w_full()
                .h(px(40.))
                .px_3()
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    div()
                        .w(px(26.))
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(palette::accent()))
                        .text_color(rgb(palette::WHITE))
                        .id("voice-preview-play")
                        .on_click(cx.listener(|this, _, _, _| this.play_voice_preview()))
                        .child(ico(IconName::Play, Size::XSmall)),
                )
                .child(bars)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(format!(
                            "{:02}:{:02}",
                            preview.duration_ms / 60000,
                            (preview.duration_ms / 1000) % 60
                        )),
                )
                .when(!preview.voice_detected, |el| {
                    el.child(
                        div()
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(4.))
                            .bg(rgb(palette::danger()))
                            .text_size(px(10.))
                            .text_color(rgb(palette::WHITE))
                            .child(crate::i18n::t("未检测到语音")),
                    )
                })
                .child(
                    div()
                        .px_1()
                        .text_size(px(11.))
                        .text_color(rgb(palette::danger()))
                        .id("voice-preview-discard")
                        .on_click(cx.listener(|this, _, _, cx| this.discard_voice_preview(cx)))
                        .child(crate::i18n::t("删除")),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::WHITE))
                        .id("voice-preview-send")
                        .on_click(cx.listener(|this, _, _, cx| this.send_voice_preview(cx)))
                        .child(crate::i18n::t("发送")),
                ),
        );
    }

    if let Some(upload) = &app.voice_upload {
        let sent = upload.sent.load(std::sync::atomic::Ordering::Relaxed);
        let ratio = if upload.total == 0 {
            0.0
        } else {
            (sent as f32 / upload.total as f32).clamp(0.0, 1.0)
        };
        wrapper = wrapper.child(
            h_flex()
                .w_full()
                .h(px(36.))
                .px_3()
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    div()
                        .flex_1()
                        .h(px(4.))
                        .rounded_full()
                        .bg(rgb(palette::bg_composer()))
                        .child(
                            div()
                                .h(px(4.))
                                .w(relative(ratio))
                                .rounded_full()
                                .bg(rgb(palette::accent())),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(if crate::i18n::is_en() {
                            format!("Uploading voice {:.0}%", ratio * 100.0)
                        } else {
                            format!("上传语音 {:.0}%", ratio * 100.0)
                        }),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::danger()))
                        .id("voice-upload-cancel")
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_voice_upload(cx)))
                        .child(crate::i18n::t("取消")),
                ),
        );
    }

    wrapper = wrapper.child(
        h_flex()
            .min_h(px(44.))
            .rounded(px(8.))
            .bg(rgb(palette::bg_composer()))
            .items_center()
            .px_2()
            .gap_2()
            .child(
                div()
                    .w(px(24.))
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(if app.show_attachment_picker {
                        rgb(palette::text_primary())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::text_primary())))
                    .text_color(rgb(palette::bg_composer()))
                    .child(ico(IconName::Plus, Size::XSmall))
                    .id("composer-attach")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_attachment_picker(cx);
                    })),
            )
            .child(
                div()
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(if app.voice_recorder.is_some() {
                        rgb(palette::danger())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(ico(
                        if app.voice_recorder.is_some() {
                            IconName::Square
                        } else {
                            IconName::Mic
                        },
                        Size::Small,
                    ))
                    .id("composer-voice")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_voice_message(cx);
                    })),
            )
            .child(<Input as Sizable>::with_size(Input::new(&app.composer), Size::Large).flex_1())
            // 礼物按钮直达「礼物」贴纸包，贴纸按钮打开当前包。
            .child(
                div()
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(if app.show_sticker_picker && app.sticker_pack == "礼物" {
                        rgb(palette::accent())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(ico(IconName::Gift, Size::Small))
                    .id("composer-gift")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_sticker_picker(Some("礼物"), cx);
                    })),
            )
            // GIF 按钮：打开带搜索与分类的 GIF 弹层。
            .child(
                div()
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(if app.show_gif_picker {
                        rgb(palette::accent())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(ico(IconName::ImagePlay, Size::Small))
                    .id("composer-gif")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_gif_picker(cx);
                    })),
            )
            // 投票按钮：打开投票创建弹层，发起后发送一条带投票卡的消息。
            .child(
                div()
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(if app.show_poll_composer {
                        rgb(palette::accent())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(ico(IconName::ChartBar, Size::Small))
                    .id("composer-poll")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_poll_composer(cx);
                    })),
            )
            .child(
                div()
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(if app.show_schedule {
                        rgb(palette::accent())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(ico(IconName::Clock, Size::Small))
                    .id("composer-schedule")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_schedule_dialog(cx);
                    })),
            )
            .child(
                div()
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(if app.show_sticker_picker {
                        rgb(palette::text_primary())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(ico(IconName::Sticker, Size::Small))
                    .id("composer-sticker")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_sticker_picker(None, cx);
                    })),
            )
            .child(
                div()
                    .w(px(28.))
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(if app.emoji_picker_open && app.emoji_target.is_none() {
                        rgb(palette::text_primary())
                    } else {
                        rgb(palette::text_secondary())
                    })
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(ico(IconName::FaceSlightlySmiling, Size::Small))
                    .id("composer-emoji")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_emoji_picker(None);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .w(px(32.))
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::accent()))
                    .text_color(rgb(palette::WHITE))
                    .child(ico(IconName::Send, Size::Small))
                    .id("composer-send")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.send_message(window, cx);
                    })),
            ),
    );

    if let Some(reply) = app.reply_to.as_ref() {
        wrapper = wrapper.child(
            h_flex()
                .h(px(30.))
                .px_3()
                .gap_2()
                .rounded_t(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(
                    div()
                        .child(ico(IconName::Reply, Size::XSmall))
                        .child(if crate::i18n::is_en() {
                            format!("Replying to @{author}: {excerpt}", author = reply.author, excerpt = reply.excerpt)
                        } else {
                            format!("回复 @{author}：{excerpt}", author = reply.author, excerpt = reply.excerpt)
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_end()
                        .hover(|el| el.text_color(rgb(palette::text_primary())))
                        .child(crate::i18n::t("取消"))
                        .id("composer-cancel-reply")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cancel_reply();
                            cx.notify();
                        })),
                ),
        );
    }

    if app.emoji_picker_open {
        wrapper = wrapper.child(emoji_picker::render(app, cx));
    }

    if app.show_attachment_picker {
        wrapper = wrapper.child(attachment_picker::render(app, cx));
    }

    if app.show_sticker_picker {
        wrapper = wrapper.child(sticker_picker::render(app, cx));
    }

    if app.show_gif_picker {
        wrapper = wrapper.child(gif_picker::render(app, cx));
    }

    if app.show_poll_composer {
        wrapper = wrapper.child(poll_composer::render(app, cx));
    }

    if !app.mention_candidates.is_empty() {
        wrapper = wrapper.child(mention_overlay(app, cx));
    }

    if !app.emoji_candidates.is_empty() {
        wrapper = wrapper.child(emoji_suggest_overlay(app, cx));
    }

    wrapper
}

/// @提及候选浮层：绝对定位在输入框上方，列出匹配成员，点击插入。
fn mention_overlay(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let prefix = app.mention_prefix.clone().unwrap_or_default();
    let mut list = v_flex()
        .id("mention-list")
        .max_h(px(220.))
        .overflow_y_scroll()
        .p_1()
        .gap_1();

    for (index, name) in app.mention_candidates.iter().enumerate() {
        let name = *name;
        let info = app.profile_info(name);
        let short = name.chars().next().unwrap_or('?');
        let role = info.role;
        list = list.child(
            h_flex()
                .h(px(38.))
                .px_2()
                .gap_2()
                .rounded(px(4.))
                .items_center()
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .id(format!("mention-option-{index}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_mention(name, window, cx);
                }))
                .child(avatar(short, info.color, px(24.), false))
                .child(
                    v_flex()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(palette::text_primary()))
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(role),
                        ),
                ),
        );
    }

    v_flex()
        .absolute()
        .left(px(12.))
        .right(px(12.))
        .bottom(px(76.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            div()
                .px_3()
                .pt_2()
                .pb_1()
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette::text_muted()))
                .child(if prefix.is_empty() {
                    crate::i18n::t("选择一个成员").to_string()
                } else if crate::i18n::is_en() {
                    format!("Members matching \"@{prefix}\"")
                } else {
                    format!("匹配 \"@{prefix}\" 的成员")
                }),
        )
        .child(list)
}


/// `:前缀` 自定义表情候选浮层。
fn emoji_suggest_overlay(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let mut list = v_flex().id("emoji-suggest-list").p_1().gap_1();
    for (index, name) in app.emoji_candidates.iter().enumerate() {
        let picked = name.clone();
        let emoji = app
            .active_server_emojis()
            .iter()
            .find(|emoji| &emoji.name == name)
            .cloned();
        let icon: AnyElement = emoji
            .as_ref()
            .and_then(|emoji| app.emoji_images.get(&emoji.url))
            .map(|render| {
                img(ImageSource::Render(render.clone()))
                    .w(px(20.))
                    .h(px(20.))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            })
            .unwrap_or_else(|| {
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(format!(":{name}:"))
                    .into_any_element()
            });
        list = list.child(
            h_flex()
                .h(px(34.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(4.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .id(format!("emoji-suggest-{index}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_emoji_autocomplete(picked.clone(), window, cx);
                }))
                .child(icon)
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(format!(":{name}:")),
                ),
        );
    }
    v_flex()
        .absolute()
        .left(px(12.))
        .right(px(12.))
        .bottom(px(76.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(list)
}
