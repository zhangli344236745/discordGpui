//! 语音频道本地会话记录：加入时间与停留时长。
//!
//! 记录只保存在本机内存，最多 30 条；按当前服务器与频道过滤展示。

use gpui_kit::*;

use crate::app::{
    DiscordApp, VoiceHistoryRange, VoiceHistoryScope, VoiceHistorySort,
};
use crate::ui::filter_chip;
use crate::data::VoiceHistoryRecord;
use crate::ui::theme::palette;
use crate::ui::ico;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

fn relative_time(at: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(at);
    let delta = now.saturating_sub(at);
    if crate::i18n::is_en() {
        if delta < 60 {
            "just now".into()
        } else if delta < 3600 {
            format!("{} min ago", delta / 60)
        } else if delta < 86_400 {
            format!("{} h ago", delta / 3600)
        } else {
            format!("{} d ago", delta / 86_400)
        }
    } else if delta < 60 {
        "刚刚".into()
    } else if delta < 3600 {
        format!("{} 分钟前", delta / 60)
    } else if delta < 86_400 {
        format!("{} 小时前", delta / 3600)
    } else {
        format!("{} 天前", delta / 86_400)
    }
}

fn duration_label(seconds: u64) -> String {
    if crate::i18n::is_en() {
        if seconds < 60 {
            format!("{seconds}s")
        } else if seconds < 3600 {
            format!("{}m {}s", seconds / 60, seconds % 60)
        } else {
            format!("{}h {}m", seconds / 3600, seconds % 3600 / 60)
        }
    } else if seconds < 60 {
        format!("{seconds} 秒")
    } else if seconds < 3600 {
        format!("{} 分 {} 秒", seconds / 60, seconds % 60)
    } else {
        format!("{} 小时 {} 分", seconds / 3600, seconds % 3600 / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::duration_label;

    #[test]
    fn formats_voice_session_duration() {
        assert_eq!(duration_label(8), "8 秒");
        assert_eq!(duration_label(125), "2 分 5 秒");
        assert_eq!(duration_label(3_900), "1 小时 5 分");
    }
}

fn row(record: &VoiceHistoryRecord, index: usize, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let target = record.clone();
    h_flex()
        .gap_2()
        .px_2()
        .py_2()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            div()
                .w(px(26.))
                .h(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .text_color(rgb(palette::text_dim()))
                .child(ico(IconName::PhoneCall, Size::XSmall)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("已离开语音")),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!(
                            "{} 加入 · 停留 {}",
                            relative_time(record.joined_at),
                            duration_label(record.duration_secs)
                        )),
                ),
        )
        .child(
            div()
                .px_1()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .hover(|el| el.text_color(rgb(palette::danger())))
                .child("×")
                .id(format!("voice-history-remove-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remove_voice_history(target.clone(), cx);
                })),
        )
}

/// 渲染语音记录面板；未打开时返回空元素。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_voice_history {
        return div().into_any_element();
    }
    let is_voice_like = matches!(
        app.channel_kind(&app.active_channel),
        Some(crate::data::ChannelKind::Voice) | Some(crate::data::ChannelKind::Stage)
    );
    if !is_voice_like {
        return div().into_any_element();
    }

    let records = app.active_voice_history();
    let connected_here = app
        .voice_channel
        .as_ref()
        .map(|(server_index, channel)| {
            *server_index == app.active_server && channel == &app.active_channel
        })
        .unwrap_or(false);
    let elapsed = app
        .voice_joined_at
        .filter(|_| connected_here)
        .map(|started| duration_label(started.elapsed().as_secs()));

    let has_current = elapsed.is_some();
    let mut list = v_flex().gap_1().max_h(px(360.));
    if let Some(elapsed) = elapsed {
        list = list.child(
            h_flex()
                .gap_2()
                .px_2()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    div()
                        .w(px(26.))
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_color(rgb(palette::success()))
                        .child(ico(IconName::PhoneCall, Size::XSmall)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgb(palette::success()))
                                .child(crate::i18n::t("进行中")),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(if crate::i18n::is_en() {
                                    format!("Joined {elapsed}")
                                } else {
                                    format!("已加入 {elapsed}")
                                }),
                        ),
                ),
        );
    }
    if records.is_empty() && !has_current {
        list = list.child(
            div()
                .px_2()
                .py_4()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("还没有语音记录；加入语音频道后会自动记录。")),
        );
    }
    for (index, record) in records.iter().enumerate() {
        list = list.child(row(record, index, cx));
    }
    if let Some(note) = &app.voice_history_notice {
        list = list.child(
            div()
                .px_2()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(note.clone()),
        );
    }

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
                .id("voice-history-backdrop")
                .on_click(cx.listener(|this, _, _, cx| this.toggle_voice_history(cx))),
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
                .child(
                    v_flex()
                        .w(px(440.))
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
                                    v_flex()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_size(px(15.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette::text_primary()))
                                                .child(if crate::i18n::is_en() {
                                                    format!(
                                                        "Voice history · {}",
                                                        app.active_channel
                                                    )
                                                } else {
                                                    format!(
                                                        "语音记录 · {}",
                                                        app.active_channel
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::text_dim()))
                                                .child(crate::i18n::t("保存在本机账号快照中，最多 30 条")),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(
                                            div()
                                                .id("voice-history-export")
                                                .px_2()
                                                .py_1()
                                                .rounded(px(4.))
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::text_secondary()))
                                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                                .child(crate::i18n::t("导出 CSV"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.export_voice_history_csv(cx)
                                                })),
                                        )
                                        .when(app.confirm_clear_voice_history, |el| {
                                            el.child(
                                                div()
                                                    .id("voice-history-clear-cancel")
                                                    .px_2()
                                                    .py_1()
                                                    .rounded(px(4.))
                                                    .text_size(px(11.))
                                                    .text_color(rgb(palette::text_secondary()))
                                                    .hover(|el| {
                                                        el.bg(rgb(palette::bg_toolbar_hover()))
                                                    })
                                                    .child(crate::i18n::t("取消"))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.cancel_clear_voice_history(cx)
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .id("voice-history-clear-confirm")
                                                    .px_2()
                                                    .py_1()
                                                    .rounded(px(4.))
                                                    .bg(rgb(palette::danger()))
                                                    .text_size(px(11.))
                                                    .text_color(rgb(palette::WHITE))
                                                    .hover(|el| el.opacity(0.9))
                                                    .child(crate::i18n::t("确认清空"))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.clear_voice_history(cx)
                                                    })),
                                            )
                                        })
                                        .when(!app.confirm_clear_voice_history, |el| {
                                            el.child(
                                                div()
                                                    .id("voice-history-clear")
                                                    .px_2()
                                                    .py_1()
                                                    .rounded(px(4.))
                                                    .text_size(px(11.))
                                                    .text_color(rgb(palette::text_secondary()))
                                                    .hover(|el| {
                                                        el.bg(rgb(palette::danger()))
                                                            .text_color(rgb(palette::WHITE))
                                                    })
                                                    .child(crate::i18n::t("清空"))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.request_clear_voice_history(cx)
                                                    })),
                                            )
                                        })
                                        .child(
                                            div()
                                                .id("voice-history-close")
                                                .px_2()
                                                .py_1()
                                                .rounded(px(4.))
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::text_secondary()))
                                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                                .child(crate::i18n::t("关闭"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.toggle_voice_history(cx)
                                                })),
                                        ),
                                ),
                        )
                        .child(
                            <Input as Sizable>::with_size(
                                Input::new(&app.voice_history_search),
                                Size::Small,
                            )
                            .w_full(),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .px_1()
                                .flex_wrap()
                                .children(VoiceHistoryRange::ALL.into_iter().map(|range| {
                                    filter_chip(
                                        crate::i18n::t(range.label()),
                                        app.voice_history_range == range,
                                        format!("voice-range-{}", range.label()),
                                        Box::new(move |this, _, cx| {
                                            this.set_voice_history_range(range, cx)
                                        }),
                                        cx,
                                    )
                                }))
                                .child(filter_chip(
                                    crate::i18n::t("全部频道"),
                                    app.voice_history_scope == VoiceHistoryScope::All,
                                    "voice-scope-all",
                                    Box::new(|this, _, cx| {
                                        this.set_voice_history_scope(
                                            VoiceHistoryScope::All,
                                            cx,
                                        )
                                    }),
                                    cx,
                                ))
                                .child(filter_chip(
                                    crate::i18n::t("当前频道"),
                                    app.voice_history_scope == VoiceHistoryScope::Current,
                                    "voice-scope-current",
                                    Box::new(|this, _, cx| {
                                        this.set_voice_history_scope(
                                            VoiceHistoryScope::Current,
                                            cx,
                                        )
                                    }),
                                    cx,
                                ))
                                .children(VoiceHistorySort::ALL.into_iter().map(|sort| {
                                    filter_chip(
                                        crate::i18n::t(sort.label()),
                                        app.voice_history_sort == sort,
                                        format!("voice-sort-{}", sort.label()),
                                        Box::new(move |this, _, cx| {
                                            this.set_voice_history_sort(sort, cx)
                                        }),
                                        cx,
                                    )
                                })),
                        )
                        .child(list),
                ),
        )
        .into_any_element()
}
