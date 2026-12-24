use gpui_kit::*;

use crate::app::{DiscordApp, NotificationFilter};
use crate::data::{Notification, NotificationKind};
use crate::ui::theme::palette;
use crate::ui::{avatar, filter_chip, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

/// 通知类型对应的图标与中文标签。
fn kind_meta(kind: NotificationKind) -> (IconName, &'static str) {
    match kind {
        NotificationKind::Mention => (IconName::AtSign, "提及"),
        NotificationKind::UnreadChannel => (IconName::Hash, "未读"),
        NotificationKind::Dm => (IconName::MessageSquare, "私信"),
        NotificationKind::FriendRequest => (IconName::UserPlus, "好友请求"),
        NotificationKind::System => (IconName::Bell, "系统"),
        NotificationKind::Reminder => (IconName::AlarmClockPlus, "提醒"),
        NotificationKind::Event => (IconName::CalendarDays, "活动"),
        NotificationKind::JoinRequest => (IconName::UserPlus, "加入申请"),
    }
}

/// 单条通知：左侧类型图标 + 标题/正文 + 未读圆点，点击跳转；已读条目可「标为未读」。
fn notification_row(
    notification: &Notification,
    unread: bool,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let (icon, kind_label) = kind_meta(notification.kind);
    let kind_label = crate::i18n::t(kind_label);
    let author_letter = notification
        .title
        .chars()
        .next()
        .filter(|c| c.is_ascii_alphabetic())
        .unwrap_or('?');

    h_flex()
        .w_full()
        .p_3()
        .gap_3()
        .items_start()
        .rounded(px(6.))
        .bg(if unread {
            rgb(palette::bg_rail())
        } else {
            rgb(palette::bg_sidebar())
        })
        .border_1()
        .border_color(if unread {
            rgb(palette::border_default())
        } else {
            rgb(palette::bg_divider())
        })
        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
        .id(format!("inbox-item-{index}"))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap_3()
                .items_start()
                .id(format!("inbox-open-{index}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_notification(index, window, cx);
                    cx.notify();
                }))
                .child(avatar(author_letter, notification.color, px(36.), false))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(notification.color))
                                        .child(kind_label),
                                )
                                .child(ico(icon, Size::XSmall).text_color(rgb(palette::text_dim())))
                                .child(
                                    div()
                                        .flex_1()
                                        .text_right()
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(notification.time),
                                ),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(if unread {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(if unread {
                                    rgb(palette::text_primary())
                                } else {
                                    rgb(palette::text_secondary())
                                })
                                .child(notification.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(rgb(palette::text_dim()))
                                .child(notification.body.clone()),
                        ),
                )
                .when(unread, |el| {
                    el.child(
                        div()
                            .w(px(8.))
                            .h(px(8.))
                            .mt_1()
                            .rounded_full()
                            .bg(rgb(palette::danger())),
                    )
                }),
        )
        .child(
            v_flex()
                .flex_shrink_0()
                .gap_1()
                .items_end()
                .when(!unread, |el| {
                    el.child(
                        div()
                            .px_1()
                            .py_1()
                            .rounded(px(3.))
                            .text_size(px(9.))
                            .text_color(rgb(palette::text_dim()))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_toolbar_hover()))
                                    .text_color(rgb(palette::accent()))
                            })
                            .child(crate::i18n::t("标为未读"))
                            .id(format!("inbox-mark-unread-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_notification_read(index, cx);
                            })),
                    )
                })
                .child(
                    div()
                        .px_1()
                        .py_1()
                        .rounded(px(3.))
                        .text_size(px(9.))
                        .text_color(rgb(palette::text_dim()))
                        .hover(|el| {
                            el.bg(rgb(palette::bg_toolbar_hover()))
                                .text_color(rgb(palette::danger()))
                        })
                        .child(crate::i18n::t("静音"))
                        .id(format!("inbox-mute-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.mute_notification(index, cx);
                        })),
                )
                .child(
                    div()
                        .px_1()
                        .py_1()
                        .rounded(px(3.))
                        .text_size(px(9.))
                        .text_color(rgb(palette::text_dim()))
                        .hover(|el| {
                            el.bg(rgb(palette::bg_toolbar_hover()))
                                .text_color(rgb(palette::danger()))
                        })
                        .child(crate::i18n::t("移除"))
                        .id(format!("inbox-dismiss-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dismiss_notification(index, cx);
                        })),
                ),
        )
}

/// 日期分组标题：今天 / 昨天 / M月D日，右侧显示该组条数。
fn date_group_header(label: &str, count: usize) -> impl IntoElement {
    h_flex()
        .w_full()
        .px_2()
        .pt_2()
        .pb_1()
        .gap_2()
        .items_center()
        .child(ico(IconName::CalendarDays, Size::XSmall).text_color(rgb(palette::text_dim())))
        .child(
            div()
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette::text_dim()))
                .child(label.to_string()),
        )
        .child(
            div()
                .text_size(px(10.))
                .text_color(rgb(palette::text_muted()))
                .child(format!("{count}")),
        )
        .child(
            div()
                .flex_1()
                .h(px(1.))
                .bg(rgb(palette::bg_divider())),
        )
}

/// 收件箱面板：覆盖聊天区右侧，聚合提及/未读/私信/好友请求，点击跳转。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let notifications = app.notifications();
    let server_filter = app.inbox_server_filter;
    let in_server = |notification: &Notification| {
        server_filter.map_or(true, |index| {
            matches!(
                notification.target,
                crate::data::NotificationTarget::Channel { server, .. }
                    | crate::data::NotificationTarget::Event { server, .. }
                    if server == index
            )
        })
    };
    let scoped: Vec<&Notification> = notifications.iter().filter(|n| in_server(n)).collect();
    let query = app.inbox_query.trim().to_lowercase();
    let searched: Vec<&Notification> = scoped
        .iter()
        .copied()
        .filter(|notification| {
            crate::app::notification_matches_query(
                &notification.title,
                &notification.body,
                &query,
            )
        })
        .collect();
    let unread_count = searched
        .iter()
        .filter(|n| !app.notification_is_read(n))
        .count();
    let read_count = searched.len().saturating_sub(unread_count);
    let active = app.inbox_filter;

    // 按服务器聚合（只统计频道通知）；多于一个服务器时显示筛选行。
    let mut server_counts: Vec<(usize, usize)> = Vec::new();
    for notification in &notifications {
        match notification.target {
            crate::data::NotificationTarget::Channel { server, .. }
            | crate::data::NotificationTarget::Event { server, .. } => {
                if let Some(entry) =
                    server_counts.iter_mut().find(|(index, _)| *index == server)
                {
                    entry.1 += 1;
                } else {
                    server_counts.push((server, 1));
                }
            }
            _ => {}
        }
    }
    server_counts.sort_by_key(|(server, _)| *server);
    let show_server_row = server_counts.len() > 1 || server_filter.is_some();
    let mut server_row = h_flex()
        .flex_shrink_0()
        .px_3()
        .pb_2()
        .gap_1()
        .flex_wrap();
    if show_server_row {
        server_row = server_row.child(filter_chip(
            if crate::i18n::is_en() {
                format!("All servers {}", notifications.len())
            } else {
                format!("全部服务器 {}", notifications.len())
            },
            server_filter.is_none(),
            "inbox-server-all",
            Box::new(|this, _, cx| {
                this.set_inbox_server_filter(None, cx);
            }),
            cx,
        ));
        for (server, count) in server_counts {
            let name = app
                .servers
                .get(server)
                .map(|item| item.name.clone())
                .unwrap_or_else(|| {
                    if crate::i18n::is_en() {
                        format!("Server {}", server + 1)
                    } else {
                        format!("服务器 {}", server + 1)
                    }
                });
            server_row = server_row.child(filter_chip(
                format!("{name} {count}"),
                server_filter == Some(server),
                format!("inbox-server-{server}"),
                Box::new(move |this, _, cx| {
                    this.set_inbox_server_filter(Some(server), cx);
                }),
                cx,
            ));
        }
    }

    let mut muted_row = h_flex()
        .flex_shrink_0()
        .px_3()
        .pb_2()
        .gap_1()
        .flex_wrap()
        .child(
            div()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("已静音")),
        );
    for (index, key) in app.muted_notification_targets.iter().enumerate() {
        let label = app.muted_target_label(key);
        let key = key.clone();
        muted_row = muted_row.child(
            div()
                .h(px(20.))
                .px_2()
                .flex()
                .items_center()
                .gap_1()
                .rounded(px(10.))
                .bg(rgb(palette::bg_rail()))
                .text_size(px(10.))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::danger()))
                })
                .child(format!("{label} ×"))
                .id(format!("inbox-unmute-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.unmute_notification_target(key.clone(), cx);
                })),
        );
    }

    let header = h_flex()
        .h(px(48.))
        .flex_shrink_0()
        .px_4()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(rgb(palette::bg_header_border()))
        .child(
            v_flex()
                .gap_0()
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("收件箱")),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if crate::i18n::is_en() {
                            format!(
                                "{} unread · {} total",
                                unread_count,
                                searched.len()
                            )
                        } else {
                            format!(
                                "{} 未读 · 共 {} 条",
                                unread_count,
                                searched.len()
                            )
                        }),
                ),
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
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .when(unread_count == 0, |el| {
                            el.text_color(rgb(palette::text_muted()))
                        })
                        .hover(|el| {
                            el.bg(rgb(palette::bg_channel_hover()))
                                .text_color(rgb(palette::text_primary()))
                        })
                        .child(crate::i18n::t("全部已读"))
                        .id("inbox-mark-all")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mark_all_notifications_read(cx);
                        })),
                )
                .when(read_count > 0, |el| {
                    el.child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_channel_hover()))
                                    .text_color(rgb(palette::text_primary()))
                            })
                            .child(if crate::i18n::is_en() {
                                format!("Clear read {read_count}")
                            } else {
                                format!("清除已读 {read_count}")
                            })
                            .id("inbox-clear-read")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clear_read_notifications(cx);
                            })),
                    )
                })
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
                        .id("inbox-close")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_inbox(cx);
                        })),
                ),
        );

    // 通知搜索：标题或正文包含关键词即可。
    let search_row = h_flex()
        .flex_shrink_0()
        .px_3()
        .pt_2()
        .child(
            h_flex()
                .flex_1()
                .gap_2()
                .items_center()
                .h(px(28.))
                .px_2()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .child(ico(IconName::Search, Size::XSmall).text_color(rgb(palette::text_dim())))
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.inbox_search), Size::XSmall)
                        .w_full(),
                )
                .when(!app.inbox_query.trim().is_empty(), |el| {
                    el.child(
                        div()
                            .px_1()
                            .py_1()
                            .rounded(px(3.))
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .hover(|el| el.text_color(rgb(palette::text_primary())))
                            .child(crate::i18n::t("清除"))
                            .id("inbox-clear-search")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.clear_inbox_search(window, cx);
                            })),
                    )
                }),
        );

    // 筛选标签：全部 / 未读 / 各来源类型，带条数。
    let mut filters = h_flex()
        .flex_shrink_0()
        .px_3()
        .py_2()
        .gap_1()
        .flex_wrap()
        .border_b_1()
        .border_color(rgb(palette::bg_header_border()));
    for filter in NotificationFilter::ALL {
        let count = match filter {
            NotificationFilter::All => searched.len(),
            NotificationFilter::Unread => unread_count,
            filter => searched
                .iter()
                .filter(|n| filter.matches_kind(n.kind))
                .count(),
        };
        filters = filters.child(filter_chip(
            format!("{} {count}", crate::i18n::t(filter.label())),
            active == filter,
            format!("inbox-filter-{}", filter.label()),
            Box::new(move |this, _, cx| {
                this.set_inbox_filter(filter, cx);
            }),
            cx,
        ));
    }

    // 应用筛选；「全部」按来源分组展示。
    let visible: Vec<(usize, &Notification)> = notifications
        .iter()
        .enumerate()
        .filter(|(_, n)| in_server(n))
        .filter(|(_, n)| {
            crate::app::notification_matches_query(&n.title, &n.body, &query)
        })
        .filter(|(_, n)| active.matches_kind(n.kind))
        .filter(|(_, n)| active != NotificationFilter::Unread || !app.notification_is_read(n))
        .collect();
    let today_days = crate::app::current_utc_day();

    let mut body = v_flex()
        .flex_1()
        .min_h_0()
        .p_2()
        .gap_1()
        .id("inbox-scroll")
        .overflow_y_scroll();

    if visible.is_empty() {
        let (title, hint) = if notifications.is_empty() {
            ("收件箱空空如也", "有新的提及或未读消息时会显示在这里")
        } else if !query.is_empty() && searched.is_empty() {
            ("没有匹配的通知", "换个关键词，或清空搜索框")
        } else if server_filter.is_some() {
            ("该服务器没有符合条件的通知", "切换服务器，或点「全部服务器」查看其它通知")
        } else {
            ("没有符合条件的通知", "换个筛选条件，或点「全部已读」后再清除")
        };
        body = body.child(
            v_flex()
                .h_full()
                .items_center()
                .justify_center()
                .gap_3()
                .text_color(rgb(palette::text_muted()))
                .child(ico(IconName::Inbox, Size::Large))
                .child(div().text_size(px(13.)).child(title))
                .child(div().text_size(px(11.)).child(hint)),
        );
    } else {
        let mut last_day: Option<String> = None;
        for (index, notification) in visible {
            let day = crate::app::notification_day_label(&notification.created_at, today_days);
            if last_day.as_deref() != Some(day.as_str()) {
                let count = scoped
                    .iter()
                    .filter(|n| {
                        crate::app::notification_day_label(&n.created_at, today_days) == day
                    })
                    .count();
                body = body.child(date_group_header(&day, count));
                last_day = Some(day);
            }
            let unread = !app.notification_is_read(notification);
            body = body.child(notification_row(notification, unread, index, cx));
        }
    }

    if app.notification_has_more {
        body = body.child(
            h_flex()
                .w_full()
                .justify_center()
                .py_2()
                .child(
                    div()
                        .px_3()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_channel_selected()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| {
                            el.bg(rgb(palette::bg_channel_hover()))
                                .text_color(rgb(palette::text_primary()))
                        })
                        .child(if app.notification_loading_more {
                            "加载中…"
                        } else {
                            "加载更早的通知"
                        })
                        .id("inbox-load-more")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.load_more_notifications(cx);
                        })),
                ),
        );
    }

    div()
        .absolute()
        .right(px(0.))
        .top(px(0.))
        .bottom(px(0.))
        .w(px(360.))
        .flex()
        .flex_col()
        .bg(rgb(palette::bg_sidebar()))
        .border_l_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(header)
        .child(search_row)
        .child(filters)
        .when(show_server_row, |el| el.child(server_row))
        .when(!app.muted_notification_targets.is_empty(), |el| {
            el.child(muted_row)
        })
        .child(body)
}
