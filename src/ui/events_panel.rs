//! 服务器日程面板：聊天区右侧浮层（与置顶/收件箱互斥）。
//! 顶部状态筛选 + 创建活动表单 + 活动卡片（报名/取消、删除）。
//! 数据全部本地演示，状态由相对分钟数推算，随消息快照一起持久化。

use gpui_kit::*;

use crate::app::{DiscordApp, EventFilter};
use crate::data::{ChannelKind, EventCategory, ServerEvent, ServerEventStatus};
use crate::ui::theme::palette;
use crate::ui::{filter_chip, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

/// 状态对应的徽标配色。
fn status_color(status: ServerEventStatus) -> u32 {
    match status {
        ServerEventStatus::Upcoming => palette::accent(),
        ServerEventStatus::Live => palette::success(),
        ServerEventStatus::Ended => palette::text_dim(),
    }
}

fn channel_kind_icon(kind: ChannelKind) -> IconName {
    match kind {
        ChannelKind::Text => IconName::Hash,
        ChannelKind::Voice => IconName::Volume2,
        ChannelKind::Stage => IconName::Radio,
        ChannelKind::Forum => IconName::MessageSquare,
    }
}

/// 步进器：减号 / 值 / 加号，用于调整开始偏移与时长。
fn stepper(
    label: &str,
    value: String,
    minus_id: &'static str,
    plus_id: &'static str,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    h_flex()
        .gap_2()
        .items_center()
        .child(
            div()
                .w(px(64.))
                .text_size(px(11.))
                .text_color(rgb(palette::text_muted()))
                .child(label.to_string()),
        )
        .child(
            div()
                .w(px(22.))
                .h(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_composer()))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                .child(ico(IconName::Minus, Size::XSmall))
                .id(minus_id)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if minus_id == "event-start-minus" {
                        this.adjust_event_start(-15, cx);
                    } else {
                        this.adjust_event_duration(-15, cx);
                    }
                })),
        )
        .child(
            div()
                .w(px(64.))
                .text_align(TextAlign::Center)
                .text_size(px(11.5))
                .text_color(rgb(palette::text_primary()))
                .child(value),
        )
        .child(
            div()
                .w(px(22.))
                .h(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_composer()))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                .child(ico(IconName::Plus, Size::XSmall))
                .id(plus_id)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if plus_id == "event-start-plus" {
                        this.adjust_event_start(15, cx);
                    } else {
                        this.adjust_event_duration(15, cx);
                    }
                })),
        )
}

/// 创建活动表单（面板内嵌展开区）。
fn create_form(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let editing = app.event_editing_id.is_some();
    let title_empty = app.event_title_edit.read(cx).value().trim().is_empty();
    let channel_choices = app.event_channel_choices();
    let selected_kind = channel_choices
        .iter()
        .find(|(name, _)| name == &app.event_channel)
        .map(|(_, kind)| *kind);
    let channel_empty = channel_choices.is_empty();
    let mut categories = h_flex().gap_1().flex_wrap();
    for category in EventCategory::ALL {
        let active = app.event_category == category;
        categories = categories.child(
            div()
                .h(px(24.))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(4.))
                .bg(if active {
                    rgb(category.color())
                } else {
                    rgb(palette::bg_composer())
                })
                .text_color(if active {
                    rgb(palette::WHITE)
                } else {
                    rgb(palette::text_secondary())
                })
                .text_size(px(11.))
                .child(crate::i18n::t(category.label()))
                .id(format!("event-category-{}", category.label()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_event_category(category, cx);
                })),
        );
    }

    let start_label = if crate::i18n::is_en() {
        format!("{} min", app.event_starts_in.abs())
    } else if app.event_starts_in <= 0 {
        format!("{} 分钟后", -app.event_starts_in)
    } else {
        format!("{} 分钟后", app.event_starts_in)
    };

    v_flex()
        .m_2()
        .p_3()
        .gap_2()
        .rounded(px(8.))
        .bg(rgb(palette::bg_rail()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .when(editing, |el| {
            el.child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette::text_primary()))
                    .child(crate::i18n::t("编辑活动")),
            )
        })
        .child(
            div()
                .rounded(px(6.))
                .bg(rgb(palette::bg_composer()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.event_title_edit), Size::Small)
                        .flex_1(),
                ),
        )
        .child(
            div()
                .rounded(px(6.))
                .bg(rgb(palette::bg_composer()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.event_desc_edit), Size::Small)
                        .flex_1(),
                ),
        )
        .child(categories)
        .child(stepper(
            crate::i18n::t("开始时间"),
            start_label,
            "event-start-minus",
            "event-start-plus",
            cx,
        ))
        .child(stepper(
            crate::i18n::t("持续时间"),
            if crate::i18n::is_en() {
                format!("{} min", app.event_duration)
            } else {
                format!("{} 分钟", app.event_duration)
            },
            "event-duration-minus",
            "event-duration-plus",
            cx,
        ))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("落地频道")),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .gap_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_composer()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_primary()))
                        .when_some(selected_kind, |el, kind| {
                            el.child(ico(channel_kind_icon(kind), Size::XSmall))
                        })
                        .child(if channel_empty {
                            crate::i18n::t("无可用频道").to_string()
                        } else {
                            app.event_channel.clone()
                        })
                        .child(ico(IconName::ChevronDown, Size::XSmall))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .id("event-cycle-channel")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cycle_event_channel(cx);
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .text_right()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t(if editing {
                            "Enter 保存"
                        } else {
                            "Enter 创建"
                        })),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .bg(if title_empty || channel_empty {
                            rgb(palette::bg_composer())
                        } else {
                            rgb(palette::accent())
                        })
                        .text_color(if title_empty || channel_empty {
                            rgb(palette::text_dim())
                        } else {
                            rgb(palette::WHITE)
                        })
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(crate::i18n::t(if editing {
                            "保存活动"
                        } else {
                            "创建活动"
                        }))
                        .id("event-create-submit")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.create_event(window, cx);
                        })),
                )
                .child(
                    div()
                        .h(px(30.))
                        .px_3()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_composer()))
                        .text_color(rgb(palette::text_secondary()))
                        .text_size(px(12.))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(crate::i18n::t("取消"))
                        .id("event-form-cancel")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.cancel_event_form(window, cx);
                        })),
                ),
        )
}

fn batch_toolbar(
    selected_count: usize,
    confirm: bool,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let mut row = h_flex()
        .mx_2()
        .mb_2()
        .px_2()
        .py_1()
        .gap_2()
        .items_center()
        .rounded(px(6.))
        .bg(rgb(palette::bg_rail()))
        .text_size(px(11.))
        .text_color(rgb(palette::text_secondary()))
        .child(format!(
            "{} {selected_count}",
            crate::i18n::t("已选")
        ))
        .child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_composer()))
                .id("events-batch-all")
                .on_click(cx.listener(|this, _, _, cx| this.select_all_visible_events(cx)))
                .child(crate::i18n::t("全选")),
        )
        .child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_composer()))
                .id("events-batch-clear")
                .on_click(cx.listener(|this, _, _, cx| this.clear_event_batch_selection(cx)))
                .child(crate::i18n::t("清空")),
        )
        .child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_composer()))
                .id("events-batch-export")
                .on_click(cx.listener(|this, _, _, cx| this.export_events_csv(cx)))
                .child(crate::i18n::t("导出 CSV")),
        );
    if confirm {
        row = row
            .child(
                div()
                    .flex_1()
                    .text_right()
                    .text_color(rgb(palette::text_primary()))
                    .child(format!(
                        "{} {selected_count}",
                        crate::i18n::t("确认删除")
                    )),
            )
            .child(
                div()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::danger()))
                    .text_color(rgb(palette::WHITE))
                    .id("events-batch-delete-confirm")
                    .on_click(cx.listener(|this, _, _, cx| this.delete_selected_events(cx)))
                    .child(crate::i18n::t("删除")),
            )
            .child(
                div()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_composer()))
                    .id("events-batch-delete-cancel")
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_event_batch_delete(cx)))
                    .child(crate::i18n::t("取消")),
            );
    } else {
        row = row.child(div().flex_1()).child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(if selected_count == 0 {
                    rgb(palette::bg_composer())
                } else {
                    rgb(palette::danger())
                })
                .text_color(if selected_count == 0 {
                    rgb(palette::text_dim())
                } else {
                    rgb(palette::WHITE)
                })
                .id("events-batch-delete")
                .on_click(cx.listener(|this, _, _, cx| this.request_event_batch_delete(cx)))
                .child(crate::i18n::t("删除所选")),
        );
    }
    row
}

/// 单张活动卡片。
fn event_card(
    event: &ServerEvent,
    selected: bool,
    joinable: bool,
    hosted: bool,
    can_edit: bool,
    confirm_delete: bool,
    batch_mode: bool,
    batch_selected: bool,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let id = event.id.clone();
    let id_for_select = id.clone();
    let id_for_join = id.clone();
    let id_for_checkin = id.clone();
    let id_for_channel = id.clone();
    let id_for_edit = id.clone();
    let id_for_delete = id.clone();
    let id_for_confirm = id.clone();
    let id_for_reminder = id.clone();
    let id_for_copy = id.clone();
    let id_for_duplicate = id.clone();
    let id_for_export = id.clone();
    let status = event.status();
    let attending = event.is_attending("你");

    v_flex()
        .m_2()
        .p_3()
        .gap_2()
        .rounded(px(8.))
        .bg(if selected {
            rgb(palette::bg_rail())
        } else {
            rgb(palette::bg_sidebar())
        })
        .border_1()
        .border_color(if selected {
            rgb(palette::accent())
        } else {
            rgb(palette::border_default())
        })
        .id(format!("event-card-{}", event.id))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.select_event(id.clone(), cx);
        }))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .when(batch_mode, |el| {
                    el.child(
                        div()
                            .w(px(16.))
                            .h(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(3.))
                            .border_1()
                            .border_color(rgb(if batch_selected {
                                palette::accent()
                            } else {
                                palette::border_default()
                            }))
                            .bg(rgb(if batch_selected {
                                palette::accent()
                            } else {
                                palette::bg_composer()
                            }))
                            .text_size(px(10.))
                            .text_color(rgb(palette::WHITE))
                            .child(if batch_selected { "✓" } else { "" })
                            .id(format!("event-select-{}", event.id))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_event_batch_select(id_for_select.clone(), cx);
                            })),
                    )
                })
                // 分类色点。
                .child(
                    div()
                        .w(px(10.))
                        .h(px(10.))
                        .rounded_full()
                        .bg(rgb(event.category.color())),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(event.title.clone()),
                )
                .child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(rgb(status_color(status)))
                        .text_color(rgb(palette::WHITE))
                        .text_size(px(10.))
                        .child(status.label()),
                ),
        )
        .child(
            h_flex()
                .gap_3()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_dim()))
                .child(
                    h_flex()
                        .gap_1()
                        .child(ico(IconName::Clock, Size::XSmall))
                        .child(crate::app::event_time_label(
                            event,
                            crate::i18n::is_en(),
                        )),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(ico(IconName::Hash, Size::XSmall))
                        .child(event.channel.clone()),
                ),
        )
        .when(!event.description.is_empty(), |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(event.description.clone()),
            )
        })
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    h_flex()
                        .gap_1()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_muted()))
                        .child(ico(IconName::Users, Size::XSmall))
                        .child(crate::app::event_attendance_summary(
                            event.attendee_count(),
                            attending,
                            hosted,
                            crate::i18n::is_en(),
                        )),
                )
                .when(event.checked_in_count > 0, |el| {
                    el.child(
                        h_flex()
                            .gap_1()
                            .text_size(px(10.5))
                            .text_color(rgb(palette::success()))
                            .child(ico(IconName::Check, Size::XSmall))
                            .child(if crate::i18n::is_en() {
                                format!("{} checked in", event.checked_in_count)
                            } else {
                                format!("{} 人签到", event.checked_in_count)
                            }),
                    )
                })
                .child(div().flex_1())
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_composer()))
                        .text_color(rgb(palette::text_secondary()))
                        .text_size(px(11.))
                        .hover(|el| el.text_color(rgb(palette::text_primary())))
                        .child(crate::i18n::t("副本"))
                        .id(format!("event-duplicate-{}", event.id))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.duplicate_event(id_for_duplicate.clone(), window, cx);
                        })),
                )
                .child(
                    div()
                        .w(px(24.))
                        .h(px(24.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| {
                            el.bg(rgb(palette::bg_toolbar_hover()))
                                .text_color(rgb(palette::text_link()))
                        })
                        .child(ico(IconName::Copy, Size::XSmall))
                        .id(format!("event-copy-{}", event.id))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_event_summary(id_for_copy.clone(), cx);
                        })),
                )
                .when(joinable, |el| {
                    el.child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .bg(rgb(palette::accent()))
                            .text_color(rgb(palette::WHITE))
                            .text_size(px(11.))
                            .child(crate::i18n::t("加入活动频道"))
                            .id(format!("event-join-channel-{}", event.id))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.join_event_channel(id_for_channel.clone(), window, cx);
                            })),
                    )
                })
                .when(attending && status == ServerEventStatus::Live, |el| {
                    el.child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .bg(rgb(if event.checked_in {
                                palette::bg_composer()
                            } else {
                                palette::success()
                            }))
                            .text_color(rgb(if event.checked_in {
                                palette::success()
                            } else {
                                palette::WHITE
                            }))
                            .text_size(px(11.))
                            .child(crate::i18n::t(if event.checked_in {
                                "已签到"
                            } else {
                                "签到"
                            }))
                            .id(format!("event-checkin-{}", event.id))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_event_checkin(id_for_checkin.clone(), cx);
                            })),
                    )
                })
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(if attending {
                            rgb(palette::bg_composer())
                        } else {
                            rgb(palette::accent())
                        })
                        .text_color(if attending {
                            rgb(palette::text_secondary())
                        } else {
                            rgb(palette::WHITE)
                        })
                        .text_size(px(11.))
                        .child(crate::i18n::t(if attending {
                            "取消报名"
                        } else {
                            "报名"
                        }))
                        .id(format!("event-join-{}", event.id))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_attendance(id_for_join.clone(), cx);
                        })),
                )
                .when(!event.id.starts_with("evt-"), |el| {
                    let export_id = id_for_export.clone();
                    let export_title = event.title.clone();
                    el.child(
                        div()
                            .w(px(24.))
                            .h(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .text_color(rgb(palette::text_secondary()))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_toolbar_hover()))
                                    .text_color(rgb(palette::text_link()))
                            })
                            .child(ico(IconName::Download, Size::XSmall))
                            .id(format!("event-export-{}", event.id))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.export_event_attendees_csv(
                                    export_id.clone(),
                                    export_title.clone(),
                                    cx,
                                );
                            })),
                    )
                })
                .when(can_edit, |el| {
                    el.child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_composer()))
                            .text_color(rgb(palette::text_secondary()))
                            .text_size(px(11.))
                            .hover(|el| el.text_color(rgb(palette::text_primary())))
                            .child(crate::i18n::t("编辑"))
                            .id(format!("event-edit-{}", event.id))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.start_event_edit(id_for_edit.clone(), window, cx);
                            })),
                    )
                })
                .when(status != ServerEventStatus::Ended, |el| {
                    el.child(
                        div()
                            .w(px(24.))
                            .h(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .text_color(rgb(palette::text_secondary()))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_toolbar_hover()))
                                    .text_color(rgb(palette::danger()))
                            })
                            .child(ico(IconName::Trash, Size::XSmall))
                            .id(format!("event-delete-{}", event.id))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.request_event_delete(id_for_delete.clone(), cx);
                            })),
                    )
                }),
        )
        .when(confirm_delete, |el| {
            el.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_rail()))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(crate::i18n::t("确定删除该活动？")),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .bg(rgb(palette::danger()))
                            .text_color(rgb(palette::WHITE))
                            .text_size(px(11.))
                            .child(crate::i18n::t("删除"))
                            .id(format!("event-delete-confirm-{}", event.id))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.delete_event(id_for_confirm.clone(), cx);
                            })),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_composer()))
                            .text_color(rgb(palette::text_secondary()))
                            .text_size(px(11.))
                            .child(crate::i18n::t("取消"))
                            .id(format!("event-delete-cancel-{}", event.id))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.cancel_event_delete(cx);
                            })),
                    ),
            )
        })
        .when(attending && status == ServerEventStatus::Upcoming, |el| {
            let mut chips = h_flex().gap_1().flex_wrap();
            for (minutes, label) in [
                (5u32, "提前 5 分钟"),
                (15, "提前 15 分钟"),
                (60, "提前 1 小时"),
                (120, "提前 2 小时"),
                (0, "不提醒"),
            ] {
                let event_id = id_for_reminder.clone();
                chips = chips.child(filter_chip(
                    crate::i18n::t(label),
                    event.reminder_minutes == minutes,
                    format!("event-reminder-{}-{minutes}", event.id),
                    Box::new(move |this, _, cx| {
                        this.set_event_reminder(event_id.clone(), minutes, cx);
                    }),
                    cx,
                ));
            }
            if !crate::app::EVENT_REMINDER_PRESETS.contains(&event.reminder_minutes) {
                chips = chips.child(filter_chip(
                    crate::app::event_reminder_custom_label(
                        event.reminder_minutes,
                        crate::i18n::is_en(),
                    ),
                    true,
                    format!("event-reminder-custom-{}", event.id),
                    Box::new(|_, _, _| {}),
                    cx,
                ));
            }
            for (delta, label) in [(-5i32, "−5"), (5, "+5")] {
                let event_id = id_for_reminder.clone();
                chips = chips.child(filter_chip(
                    label,
                    false,
                    format!(
                        "event-reminder-{}-{}",
                        if delta < 0 { "dec" } else { "inc" },
                        event.id
                    ),
                    Box::new(move |this, _, cx| {
                        this.adjust_event_reminder(event_id.clone(), delta, cx);
                    }),
                    cx,
                ));
            }
            el.child(chips)
        })
}

/// 日程面板主体；由 render_main 决定是否挂载。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let all: Vec<ServerEvent> = app
        .server_events()
        .into_iter()
        .filter(|event| {
            crate::app::event_matches_category(event, app.event_category_filter)
        })
        .collect();
    let upcoming = all
        .iter()
        .filter(|event| event.status() == ServerEventStatus::Upcoming)
        .count();
    let live = all
        .iter()
        .filter(|event| event.status() == ServerEventStatus::Live)
        .count();
    let ended = all.len() - upcoming - live;
    let going = all.iter().filter(|event| event.is_attending("你")).count();
    let checked_in = all.iter().filter(|event| event.checked_in).count();
    let hosted = all
        .iter()
        .filter(|event| app.event_is_hosted_by_me(event))
        .count();

    let mut filters = h_flex().gap_1().flex_wrap();
    for filter in [
        EventFilter::All,
        EventFilter::Upcoming,
        EventFilter::Live,
        EventFilter::Ended,
        EventFilter::Going,
        EventFilter::CheckedIn,
        EventFilter::Hosted,
    ] {
        let count = match filter {
            EventFilter::All => all.len(),
            EventFilter::Upcoming => upcoming,
            EventFilter::Live => live,
            EventFilter::Ended => ended,
            EventFilter::Going => going,
            EventFilter::CheckedIn => checked_in,
            EventFilter::Hosted => hosted,
        };
        let label = format!("{} {}", crate::i18n::t(filter.label()), count);
        filters = filters.child(filter_chip(
            label,
            app.event_filter == filter,
            format!("event-filter-{}", filter.label()),
            Box::new(move |this, _, cx| {
                this.set_event_filter(filter, cx);
            }),
            cx,
        ));
    }
    let mut category_filters = h_flex().gap_1().flex_wrap();
    category_filters = category_filters.child(filter_chip(
        crate::i18n::t("全部分类"),
        app.event_category_filter.is_none(),
        "event-category-filter-all",
        Box::new(|this, _, cx| this.set_event_category_filter(None, cx)),
        cx,
    ));
    for category in EventCategory::ALL {
        category_filters = category_filters.child(filter_chip(
            crate::i18n::t(category.label()),
            app.event_category_filter == Some(category),
            format!("event-category-filter-{}", category.label()),
            Box::new(move |this, _, cx| {
                this.set_event_category_filter(Some(category), cx);
            }),
            cx,
        ));
    }
    filters = filters.child(category_filters);
    filters = filters.child(filter_chip(
        crate::i18n::t("订阅日历"),
        false,
        "events-feed",
        Box::new(|this, _, cx| this.create_event_feed(cx)),
        cx,
    ));
    filters = filters.child(filter_chip(
        crate::i18n::t("撤销订阅"),
        false,
        "events-feed-revoke",
        Box::new(|this, _, cx| this.revoke_event_feed(cx)),
        cx,
    ));
    filters = filters.child(filter_chip(
        crate::i18n::t(if app.event_batch_mode {
            "退出批量"
        } else {
            "批量管理"
        }),
        app.event_batch_mode,
        "events-batch-toggle",
        Box::new(|this, _, cx| this.toggle_event_batch_mode(cx)),
        cx,
    ));
    filters = filters.child(
        <Input as Sizable>::with_size(Input::new(&app.event_search_input), Size::Small)
            .w(px(150.)),
    );
    if app.event_feed_enabled {
        let date = app
            .event_feed_created_at
            .as_deref()
            .and_then(|value| value.get(0..10))
            .unwrap_or("");
        let label = if date.is_empty() {
            crate::i18n::t("订阅已开启").to_string()
        } else {
            format!("{} · {date}", crate::i18n::t("订阅已开启"))
        };
        filters = filters.child(filter_chip(
            label,
            true,
            "events-feed-status",
            Box::new(|this, _, cx| this.refresh_event_feed_status(cx)),
            cx,
        ));
    }

    let query = app
        .event_search_input
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible: Vec<_> = app
        .visible_events()
        .into_iter()
        .filter(|event| {
            query.is_empty()
                || format!(
                    "{} {} {} {}",
                    event.title, event.description, event.channel, event.host
                )
                .to_lowercase()
                .contains(&query)
        })
        .collect();
    let selected_count = app
        .event_batch_selected
        .iter()
        .filter(|id| all.iter().any(|event| &event.id == *id))
        .count();
    let mut body = v_flex().flex_1().min_h_0().id("events-scroll").overflow_y_scroll();

    if let Some(notice) = &app.event_notice {
        body = body.child(
            h_flex()
                .mx_2()
                .mt_2()
                .px_3()
                .py_2()
                .gap_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(notice.clone()),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(rgb(palette::text_dim()))
                        .hover(|el| el.text_color(rgb(palette::text_primary())))
                        .child("×")
                        .id("event-dismiss-notice")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dismiss_event_notice(cx);
                        })),
                ),
        );
    }

    if visible.is_empty() {
        body = body.child(
            v_flex()
                .h_full()
                .items_center()
                .justify_center()
                .gap_3()
                .text_color(rgb(palette::text_muted()))
                .child(ico(IconName::CalendarDays, Size::Large))
                .child(
                    div()
                        .text_size(px(13.))
                        .child(if query.is_empty() {
                            crate::i18n::t("这个筛选下还没有活动")
                        } else {
                            crate::i18n::t("没有匹配的活动")
                        }),
                ),
        );
    }
    for event in &visible {
        let selected = app.selected_event.as_deref() == Some(event.id.as_str());
        let joinable = app.event_channel_joinable(event);
        let hosted = app.event_is_hosted_by_me(event);
        let can_edit = hosted && event.status() != ServerEventStatus::Ended;
        let confirm_delete = app.event_delete_confirm.as_deref() == Some(event.id.as_str());
        let batch_mode = app.event_batch_mode;
        let batch_selected = app.event_batch_selected.contains(&event.id);
        body = body.child(event_card(
            event,
            selected,
            joinable,
            hosted,
            can_edit,
            confirm_delete,
            batch_mode,
            batch_selected,
            cx,
        ));
    }

    div()
        .absolute()
        .right(px(0.))
        .top(px(0.))
        .bottom(px(0.))
        .w(px(380.))
        .flex()
        .flex_col()
        .bg(rgb(palette::bg_sidebar()))
        .border_l_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .h(px(48.))
                .flex_shrink_0()
                .px_4()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(rgb(palette::bg_header_border()))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(if crate::i18n::is_en() {
                            format!("Server events — {}", all.len())
                        } else {
                            format!("服务器日程 — {}", all.len())
                        }),
                )
                .child(
                    div()
                        .w(px(28.))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| {
                            el.bg(rgb(palette::bg_toolbar_hover()))
                                .text_color(rgb(palette::text_primary()))
                        })
                        .child(ico(IconName::X, Size::Small))
                        .id("events-close")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_events(cx);
                        })),
                ),
        )
        .child(
            h_flex()
                .m_2()
                .mb_1()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .h(px(26.))
                        .px_2()
                        .flex()
                        .items_center()
                        .gap_1()
                        .rounded(px(4.))
                        .bg(if app.show_event_create {
                            rgb(palette::accent())
                        } else {
                            rgb(palette::bg_composer())
                        })
                        .text_color(if app.show_event_create {
                            rgb(palette::WHITE)
                        } else {
                            rgb(palette::text_secondary())
                        })
                        .text_size(px(11.))
                        .child(ico(IconName::Plus, Size::XSmall))
                        .child(crate::i18n::t("新建活动"))
                        .id("event-toggle-create")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_event_create(window, cx);
                        })),
                )
                .child(filters),
        )
        .when(app.event_batch_mode, |el| {
            el.child(batch_toolbar(
                selected_count,
                app.event_batch_confirm,
                cx,
            ))
        })
        .when(app.show_event_create, |el| el.child(create_form(app, cx)))
        .child(body)
}
