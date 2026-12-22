//! 通话记录面板：私信列表右上入口打开，展示最近 30 条本地记录。

use gpui_kit::*;

use crate::app::{
    CallHistorySort, CallMode, CallOutcomeFilter, CallRange, DiscordApp,
};
use crate::ui::filter_chip;
use crate::data::CallRecord;
use crate::ui::theme::palette;
use crate::ui::{avatar, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

/// 相对时间：刚刚 / N 分钟前 / N 小时前 / N 天前。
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

fn outcome_color(outcome: &str) -> u32 {
    match outcome {
        "connected" => palette::success(),
        "missed" => palette::danger(),
        _ => palette::text_dim(),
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

fn row(record: &CallRecord, index: usize, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let friend = record.friend.clone();
    let mode = if record.video {
        CallMode::Video
    } else {
        CallMode::Voice
    };
    let is_group = record.kind == "group";
    let mut label = format!(
        "{} · {}",
        crate::i18n::t(if record.video { "视频" } else { "语音" }),
        record.outcome_label()
    );
    if is_group {
        label = format!("{} · {label}", crate::i18n::t("群组"));
    }
    if record.duration_secs > 0 {
        label = format!("{label} · {}", duration_label(record.duration_secs));
    }
    let color = outcome_color(&record.outcome);
    let time = relative_time(record.at);
    let incoming = record.incoming;
    let group_id = record.group_id.clone();
    let remove_target = record.clone();

    h_flex()
        .gap_1()
        .px_2()
        .py_2()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap_2()
                .items_center()
                .id(format!("call-history-{index}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(group_id) = group_id.clone() {
                        this.open_group(group_id, window, cx);
                    } else {
                        this.start_dm_call(friend.clone(), mode, cx);
                    }
                    this.show_call_history = false;
                    cx.notify();
                }))
                .child(avatar(
                    record.friend.chars().next().unwrap_or('?'),
                    record.color,
                    px(28.),
                    false,
                ))
                .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .truncate()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_primary()))
                        .child(record.friend.clone()),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .child(ico(
                            if is_group {
                                IconName::Users
                            } else if incoming {
                                IconName::PhoneIncoming
                            } else {
                                IconName::PhoneOutgoing
                            },
                            Size::XSmall,
                        ))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(color))
                                .child(label),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(time),
                        ),
                ),
        ),
        )
        .child(
            div()
                .px_1()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .hover(|el| el.text_color(rgb(palette::danger())))
                .child("×")
                .id(format!("call-history-remove-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remove_call_history(remove_target.clone(), cx);
                })),
        )
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_call_history {
        return div().into_any_element();
    }

    let mut list = v_flex()
        .gap_1()
        .max_h(px(320.))
        .id("call-history-scroll")
        .overflow_y_scroll();
    let visible = app.call_history_visible();
    if visible.is_empty() {
        list = list.child(
            div()
                .p_3()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("还没有通话记录。")),
        );
    }
    for (index, record) in visible.iter().enumerate() {
        list = list.child(row(record, index, cx));
    }

    v_flex()
        .absolute()
        .right(px(16.))
        .top(px(64.))
        .w(px(340.))
        .p_2()
        .gap_2()
        .rounded(px(10.))
        .bg(rgb(palette::bg_footer()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .px_1()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("通话记录")),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded(px(4.))
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(crate::i18n::t("导出 CSV"))
                                .id("call-history-export")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.export_call_history_csv(cx);
                                })),
                        )
                        .when(app.confirm_clear_call_history, |el| {
                            el.child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                    .child(crate::i18n::t("取消"))
                                    .id("call-history-clear-cancel")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_clear_call_history(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::WHITE))
                                    .bg(rgb(palette::danger()))
                                    .hover(|el| el.opacity(0.9))
                                    .child(crate::i18n::t("确认清空"))
                                    .id("call-history-clear-confirm")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clear_call_history(cx);
                                    })),
                            )
                        })
                        .when(!app.confirm_clear_call_history, |el| {
                            el.child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_dim()))
                                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                    .child(crate::i18n::t("清空"))
                                    .id("call-history-clear")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.request_clear_call_history(cx);
                                    })),
                            )
                        })
                        .child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded(px(4.))
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(crate::i18n::t("关闭"))
                                .id("call-history-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_call_history = false;
                                    cx.notify();
                                })),
                        ),
                ),
        )
        .child(
            <Input as Sizable>::with_size(Input::new(&app.call_history_search), Size::Small)
                .w_full(),
        )
        .child(
            h_flex()
                .gap_1()
                .px_1()
                .children(CallRange::ALL.into_iter().map(|range| {
                    filter_chip(
                        crate::i18n::t(range.label()),
                        app.call_history_range == range,
                        format!("call-range-{}", range.label()),
                        Box::new(move |this, _, cx| this.set_call_history_range(range, cx)),
                        cx,
                    )
                })),
        )
        .child(
            h_flex()
                .gap_1()
                .px_1()
                .flex_wrap()
                .children(CallOutcomeFilter::ALL.into_iter().map(|outcome| {
                    filter_chip(
                        crate::i18n::t(outcome.label()),
                        app.call_history_outcome == outcome,
                        format!("call-outcome-{}", outcome.label()),
                        Box::new(move |this, _, cx| {
                            this.set_call_history_outcome(outcome, cx);
                        }),
                        cx,
                    )
                })),
        )
        .child(
            h_flex()
                .gap_1()
                .px_1()
                .flex_wrap()
                .children(CallHistorySort::ALL.into_iter().map(|sort| {
                    filter_chip(
                        crate::i18n::t(sort.label()),
                        app.call_history_sort == sort,
                        format!("call-sort-{}", sort.label()),
                        Box::new(move |this, _, cx| {
                            this.set_call_history_sort(sort, cx);
                        }),
                        cx,
                    )
                })),
        )
        .child(list)
        .when(app.call_history_notice.is_some(), |el| {
            el.child(
                div()
                    .px_1()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(app.call_history_notice.clone().unwrap_or_default()),
            )
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{duration_label, relative_time};

    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default()
    }

    #[test]
    fn formats_call_duration() {
        assert_eq!(duration_label(9), "9 秒");
        assert_eq!(duration_label(65), "1 分 5 秒");
        assert_eq!(duration_label(7_200), "2 小时 0 分");
    }

    #[test]
    fn formats_relative_time() {
        let now = now();
        assert_eq!(relative_time(now), "刚刚");
        assert_eq!(relative_time(now.saturating_sub(120)), "2 分钟前");
        assert_eq!(relative_time(now.saturating_sub(7200)), "2 小时前");
        assert_eq!(relative_time(now.saturating_sub(2 * 86_400)), "2 天前");
    }
}
