//! 定时消息弹层：预设时间 + 当前会话待发送列表。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::ico;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

/// 渲染定时消息弹层；未打开时返回空元素。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_schedule {
        return div().into_any_element();
    }
    let draft = app.composer.read(cx).value().trim().to_string();
    let draft_empty = draft.is_empty();
    let preview = if draft_empty {
        if app.pending_uploads.is_empty() {
            crate::i18n::t("先输入要定时的消息内容").to_string()
        } else {
            if crate::i18n::is_en() {
                format!("{} pending attachments", app.pending_uploads.len())
            } else {
                format!("{} 个待发送附件", app.pending_uploads.len())
            }
        }
    } else if app.pending_uploads.is_empty() {
        draft
    } else {
        if crate::i18n::is_en() {
            format!("{} (plus {} files)", draft, app.pending_uploads.len())
        } else {
            format!("{}（另附 {} 个文件）", draft, app.pending_uploads.len())
        }
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_secs() as i64)
        .unwrap_or(0);

    let mut presets = v_flex().gap_1();
    for (index, (minutes, label)) in crate::data::schedule::PRESETS.iter().enumerate() {
        let minutes = *minutes;
        presets = presets.child(
            h_flex()
                .h(px(32.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(5.))
                .text_size(px(12.5))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(ico(IconName::Clock, Size::XSmall))
                .child(label.to_string())
                .id(format!("schedule-preset-{index}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.schedule_current_message(minutes, window, cx);
                })),
        );
    }

    let schedule_query = app.schedule_search.read(cx).value().trim().to_lowercase();
    let english = crate::i18n::is_en();
    let visible_pending: Vec<_> = app
        .schedule_pending
        .iter()
        .filter(|item| {
            crate::app::scheduled_pending_matches(
                &item.content,
                item.attachment_ids.len(),
                &schedule_query,
                english,
            )
        })
        .collect();
    let mut pending = v_flex().gap_1();
    if app.schedule_loading {
        pending = pending.child(
            div()
                .text_size(px(11.5))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("加载中…")),
        );
    } else if app.schedule_pending.is_empty() {
        pending = pending.child(
            div()
                .px_2()
                .py_1()
                .text_size(px(11.5))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("暂无待发送消息")),
        );
    } else if visible_pending.is_empty() {
        pending = pending.child(
            div()
                .px_2()
                .py_1()
                .text_size(px(11.5))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的定时消息")),
        );
    } else {
        for item in visible_pending {
            let id = item.id.clone();
            let label = crate::data::schedule::relative_label(item.send_at, now);
            let content = crate::app::scheduled_pending_preview(
                &item.content,
                item.attachment_ids.len(),
                english,
            );
            pending = pending.child(
                h_flex()
                    .h(px(34.))
                    .px_2()
                    .gap_2()
                    .items_center()
                    .rounded(px(5.))
                    .bg(rgb(palette::bg_sidebar()))
                    .child(
                        div()
                            .w(px(64.))
                            .text_size(px(10.5))
                            .text_color(rgb(palette::accent()))
                            .child(label),
                    )
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(content),
                    )
                    .child(
                        div()
                            .px_1()
                            .text_size(px(10.5))
                            .text_color(rgb(palette::text_secondary()))
                            .hover(|el| el.text_color(rgb(palette::text_primary())))
                            .id(format!("scheduled-edit-{id}"))
                            .on_click(cx.listener({
                                let edit_id = id.clone();
                                move |this, _, window, cx| {
                                    this.start_schedule_edit(edit_id.clone(), window, cx);
                                }
                            }))
                            .child(crate::i18n::t("编辑")),
                    )
                    .child(
                        div()
                            .px_1()
                            .text_size(px(10.5))
                            .text_color(rgb(palette::danger()))
                            .hover(|el| el.text_color(rgb(palette::text_primary())))
                            .id(format!("scheduled-cancel-{id}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.cancel_scheduled_message(id.clone(), cx);
                            }))
                            .child(crate::i18n::t("取消")),
                    ),
            );
        }
    }

    v_flex()
        .absolute()
        .bottom(px(56.))
        .left(px(16.))
        .w(px(360.))
        .p_3()
        .gap_2()
        .rounded(px(10.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(ico(IconName::Clock, Size::XSmall))
                        .child(crate::i18n::t("定时消息")),
                )
                .child(
                    div()
                        .w(px(20.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .text_color(rgb(palette::text_muted()))
                        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                        .child(ico(IconName::X, Size::XSmall))
                        .id("schedule-close")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_schedule_dialog(cx);
                        })),
                ),
        )
        .child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_chat()))
                .truncate()
                .text_size(px(11.5))
                .text_color(rgb(if draft_empty {
                    palette::text_dim()
                } else {
                    palette::text_secondary()
                }))
                .child(preview),
        )
        .child(presets)
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.schedule_custom_input), Size::Small)
                        .flex_1(),
                )
                .child(
                    div()
                        .h(px(28.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_primary()))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .id("schedule-custom-create")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.schedule_custom_message(window, cx);
                        }))
                        .child(crate::i18n::t("定时")),
                ),
        )
        .child(div().h(px(1.)).bg(rgb(palette::bg_divider())))
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("待发送")),
                )
                .when(!app.schedule_pending.is_empty() && !app.schedule_loading, |el| {
                    el.child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(palette::danger()))
                            .hover(|el| el.underline())
                            .child(crate::i18n::t("全部取消"))
                            .id("schedule-cancel-all")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.cancel_all_scheduled_messages(cx);
                            })),
                    )
                }),
        )
        .child(
            <Input as Sizable>::with_size(Input::new(&app.schedule_search), Size::XSmall)
                .w_full(),
        )
        .child(pending)
        .when(app.schedule_editing_id.is_some(), |el| {
            let editing_id = app.schedule_editing_id.clone().unwrap_or_default();
            let earlier_id = editing_id.clone();
            let later_id = editing_id;
            el.child(
                v_flex()
                    .gap_1()
                    .p_2()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_chat()))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("编辑定时消息")),
                    )
                    .child(
                        div()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_composer()))
                            .border_1()
                            .border_color(rgb(palette::border_default()))
                            .child(
                                <Input as Sizable>::with_size(
                                    Input::new(&app.schedule_edit_input),
                                    Size::Small,
                                )
                                .w_full(),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                    .child(crate::i18n::t("提前 10 分钟"))
                                    .id("schedule-shift-earlier")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.reschedule_scheduled_message(
                                            earlier_id.clone(),
                                            -10,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                    .child(crate::i18n::t("延后 10 分钟"))
                                    .id("schedule-shift-later")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.reschedule_scheduled_message(
                                            later_id.clone(),
                                            10,
                                            cx,
                                        );
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .justify_end()
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .id("schedule-edit-cancel")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_schedule_edit(cx);
                                    }))
                                    .child(crate::i18n::t("取消")),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::accent()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::WHITE))
                                    .id("schedule-edit-save")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_schedule_edit(cx);
                                    }))
                                    .child(crate::i18n::t("保存")),
                            ),
                    ),
            )
        })
        .when(app.schedule_notice.is_some(), |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(app.schedule_notice.clone().unwrap_or_default()),
            )
        })
        .when(app.schedule_backup.is_some(), |el| {
            el.child(
                div()
                    .px_2()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_channel_hover()))
                    .text_size(px(11.5))
                    .text_color(rgb(palette::text_primary()))
                    .id("schedule-restore")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.restore_schedule_backup(window, cx);
                    }))
                    .child(crate::i18n::t("恢复输入内容")),
            )
        })
        .child(
            div()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("仅文本消息会按计划发送")),
        )
        .into_any_element()
}
