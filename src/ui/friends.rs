use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::DiscordApp;
use crate::data::FriendTab;
use crate::ui::theme::palette;
use crate::ui::{avatar, ico, point_icon_button, section_label};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};

/// 好友页标签项：枚举 + 文案 + 图标。
const TABS: &[(FriendTab, &str, IconName)] = &[
    (FriendTab::Online, "在线", IconName::Users),
    (FriendTab::Pending, "待处理", IconName::UserPlus),
    (FriendTab::All, "全部", IconName::List),
    (FriendTab::Blocked, "已屏蔽", IconName::Shield),
    (FriendTab::AddFriend, "添加好友", IconName::UserCheck),
];

/// 好友页：顶部标签栏 + 按标签切换的内容（在线/待处理/全部/已屏蔽/添加好友）。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let online: Vec<_> = app.friends.iter().filter(|f| f.online).collect();
    let incoming = app.incoming_request_count();

    let header = h_flex()
        .h(px(48.))
        .flex_shrink_0()
        .px_6()
        .gap_2()
        .border_b_1()
        .border_color(rgb(palette::bg_header_border()))
        .child(ico(IconName::Users, Size::Medium).text_color(rgb(palette::text_dim())))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_primary()))
                .child(crate::i18n::t("好友")),
        )
        .child(div().w(px(1.)).h(px(24.)).mx_2().bg(rgb(palette::bg_toolbar_hover())))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(palette::text_secondary()))
                .child(if crate::i18n::is_en() {
                    format!(
                        "{} friends · {} online",
                        app.friends.len(),
                        online.len()
                    )
                } else {
                    format!(
                        "{} 位好友 · {} 位在线",
                        app.friends.len(),
                        online.len()
                    )
                }),
        )
        .child(div().flex_1())
        .child(
            div()
                .w(px(220.))
                .child(
                    <Input as Sizable>::with_size(
                        Input::new(&app.friend_search_input),
                        Size::Small,
                    )
                    .w_full(),
                ),
        );

    // 标签栏。
    let mut tabs = h_flex()
        .h(px(44.))
        .flex_shrink_0()
        .px_6()
        .gap_1()
        .border_b_1()
        .border_color(rgb(palette::bg_header_border()));
    for (index, (tab, label, icon)) in TABS.iter().enumerate() {
        let active = app.friend_tab == *tab;
        let value = *tab;
        let badge = if *tab == FriendTab::Pending {
            Some(incoming)
        } else {
            None
        };

        let mut item = h_flex()
            .h(px(32.))
            .px_3()
            .gap_2()
            .rounded(px(4.))
            .items_center()
            .bg(if active {
                rgb(palette::bg_channel_hover())
            } else {
                rgb(palette::bg_chat())
            })
            .text_size(px(13.))
            .text_color(if active {
                rgb(palette::text_primary())
            } else {
                rgb(palette::text_muted())
            })
            .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
            .child(ico(*icon, Size::XSmall))
            .child(*label);
        if let Some(count) = badge {
            if count > 0 {
                item = item.child(
                    div()
                        .min_w(px(18.))
                        .h(px(18.))
                        .px_1()
                        .rounded_full()
                        .bg(rgb(palette::danger()))
                        .text_color(rgb(palette::WHITE))
                        .text_size(px(10.))
                        .font_weight(FontWeight::BOLD)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(count.to_string()),
                );
            }
        }
        tabs = tabs.child(
            item.id(format!("friend-tab-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_friend_tab(value);
                    cx.notify();
                })),
        );
    }

    let mut content = v_flex()
        .flex_1()
        .min_h_0()
        .id("friends-scroll")
        .overflow_y_scroll()
        .px_8()
        .py_6()
        .gap_2();

    match app.friend_tab {
        FriendTab::Online => {
            let query = &app.friend_query;
            let online: Vec<_> = app
                .friends
                .iter()
                .filter(|f| {
                    f.online && crate::app::friend_matches_query(f.name, f.activity, query)
                })
                .collect();
            let offline: Vec<_> = app
                .friends
                .iter()
                .filter(|f| {
                    !f.online && crate::app::friend_matches_query(f.name, f.activity, query)
                })
                .collect();
            content = content.child(section_label(if crate::i18n::is_en() {
                format!("Online — {}", online.len())
            } else {
                format!("在线 — {}", online.len())
            }));
            for friend in &online {
                content = content.child(friend_row(
                    friend.name,
                    friend.color,
                    friend.activity,
                    true,
                    cx,
                ));
            }
            content = content
                .child(div().h(px(12.)))
                .child(section_label(if crate::i18n::is_en() {
                    format!("Offline — {}", offline.len())
                } else {
                    format!("离线 — {}", offline.len())
                }));
            for friend in &offline {
                content = content.child(friend_row(
                    friend.name,
                    friend.color,
                    friend.activity,
                    false,
                    cx,
                ));
            }
            if !query.is_empty() && online.is_empty() && offline.is_empty() {
                content = content.child(empty_hint("没有匹配的好友"));
            }
        }
        FriendTab::Pending => {
            content = content.child(request_section(app, cx));
        }
        FriendTab::All => {
            let query = &app.friend_query;
            let all_filtered = app
                .friends
                .iter()
                .filter(|friend| {
                    crate::app::friend_matches_query(friend.name, friend.activity, query)
                })
                .count();
            content = content.child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(section_label(if crate::i18n::is_en() {
                        format!("All friends — {all_filtered}")
                    } else {
                        format!("全部好友 — {all_filtered}")
                    }))
                    .child(new_group_button(cx)),
            );
            if !query.is_empty() && all_filtered == 0 {
                content = content.child(empty_hint("没有匹配的好友"));
            } else {
                for group in app.friend_group_names() {
                    let members: Vec<_> = app
                        .friends_in_group(&group)
                        .into_iter()
                        .filter(|friend| {
                            crate::app::friend_matches_query(friend.name, friend.activity, query)
                        })
                        .collect();
                    let total = members.len();
                    if !query.is_empty() && total == 0 {
                        continue;
                    }
                    let online_count =
                        members.iter().filter(|friend| friend.online).count();
                    let collapsed = app.is_group_collapsed(&group);

                    content = content.child(group_header(
                        group.clone(),
                        total,
                        online_count,
                        collapsed,
                        cx,
                    ));
                    if collapsed {
                        continue;
                    }
                    if total == 0 {
                        content = content.child(empty_hint("这个分组还没有好友"));
                        continue;
                    }
                    // 好友行整体缩进，视觉上从属于分组标题。
                    for friend in members {
                        content = content.child(div().pl(px(20.)).child(friend_row(
                            friend.name,
                            friend.color,
                            friend.activity,
                            friend.online,
                            cx,
                        )));
                    }
                }
            }
        }
        FriendTab::Blocked => {
            content = content.child(blocked_section(app, cx));
        }
        FriendTab::AddFriend => {
            content = content.child(add_friend_section(app, cx));
        }
    }

    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(rgb(palette::bg_chat()))
        .child(header)
        .child(tabs)
        .when(app.friend_notice.is_some(), |el| {
            el.child(
                h_flex()
                    .px_6()
                    .py_2()
                    .gap_2()
                    .bg(rgb(palette::bg_reaction_mine()))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(app.friend_notice.clone().unwrap_or_default()),
            )
        })
        .child(content)
}

/// 待处理请求区：收到的可 接受/拒绝，发出的显示等待中。
fn request_section(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let query = &app.friend_query;
    let incoming: Vec<_> = app
        .friend_requests
        .iter()
        .enumerate()
        .filter(|(_, request)| {
            request.incoming
                && crate::app::friend_matches_query(
                    request.name.as_str(),
                    "",
                    query.as_str(),
                )
        })
        .collect();
    let outgoing: Vec<_> = app
        .friend_requests
        .iter()
        .enumerate()
        .filter(|(_, request)| {
            !request.incoming
                && crate::app::friend_matches_query(
                    request.name.as_str(),
                    "",
                    query.as_str(),
                )
        })
        .collect();

    let mut section = v_flex().w_full().gap_2();
    section = section.child(section_label(if crate::i18n::is_en() {
        format!("Incoming requests — {}", incoming.len())
    } else {
        format!("收到的请求 — {}", incoming.len())
    }));
    if incoming.is_empty() {
        section = section.child(empty_hint("暂时没有收到的好友请求"));
    }
    for (index, request) in incoming {
        section = section.child(request_row(index, request.name.clone(), request.color, true, cx));
    }

    section = section
        .child(div().h(px(12.)))
        .child(section_label(if crate::i18n::is_en() {
            format!("Outgoing requests — {}", outgoing.len())
        } else {
            format!("发出的请求 — {}", outgoing.len())
        }));
    if outgoing.is_empty() {
        section = section.child(empty_hint("还没有发出好友请求"));
    }
    for (index, request) in outgoing {
        section = section.child(request_row(index, request.name.clone(), request.color, false, cx));
    }
    section
}

/// 单条好友请求行。
fn request_row(
    index: usize,
    name: String,
    color: u32,
    incoming: bool,
    cx: &mut Context<DiscordApp>,
) -> Div {
    let short = name.chars().next().unwrap_or('?');
    let mut row = h_flex()
        .h(px(60.))
        .px_4()
        .gap_3()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(avatar(short, color, px(40.), false))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .truncate()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(name.clone()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if incoming {
                            "想添加你为好友"
                        } else {
                            "等待对方回应"
                        }),
                ),
        );

    if incoming {
        row = row
            .child(
                crate::ui::danger_icon_button(
                    IconName::X, Size::Small, px(32.), format!("request-reject-{index}"),
                    Box::new(move |this, _, cx| this.reject_request(index, cx)), cx,
                ),
            )
            .child(
                div()
                    .h(px(32.))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::accent()))
                    .text_color(rgb(palette::WHITE))
                    .text_size(px(12.))
                    .hover(|el| el.bg(rgb(palette::accent_hover())))
                    .child(ico(IconName::Check, Size::XSmall))
                    .child(crate::i18n::t("接受"))
                    .id(format!("request-accept-{index}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.accept_request(index, cx);
                    })),
            );
    } else {
        row = row.child(
            h_flex()
                .gap_1()
                .text_size(px(12.))
                .text_color(rgb(palette::text_muted()))
                .child(ico(IconName::Clock, Size::XSmall))
                .child(crate::i18n::t("等待中")),
        );
    }
    row
}

/// 已屏蔽列表：每行可取消屏蔽。
fn blocked_section(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let query = &app.friend_query;
    let blocked: Vec<_> = app
        .blocked_users
        .iter()
        .enumerate()
        .filter(|(_, name)| {
            query.is_empty() || name.to_lowercase().contains(query.as_str())
        })
        .collect();
    let mut section = v_flex()
        .w_full()
        .gap_2()
        .child(section_label(if crate::i18n::is_en() {
            format!("Blocked — {}", blocked.len())
        } else {
            format!("已屏蔽 — {}", blocked.len())
        }));
    if app.blocked_users.is_empty() {
        return section.child(empty_hint("没有屏蔽任何用户"));
    }
    if blocked.is_empty() {
        return section.child(empty_hint("没有匹配的好友"));
    }
    for (index, name) in blocked {
        let short = name.chars().next().unwrap_or('?');
        let value = name.clone();
        section = section.child(
            h_flex()
                .h(px(56.))
                .px_4()
                .gap_3()
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .child(avatar(short, palette::text_dim(), px(40.), false))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(15.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(name.clone()),
                )
                .child(
                    div()
                        .h(px(30.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_channel_hover()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| el.text_color(rgb(palette::text_primary())))
                        .child(crate::i18n::t("取消屏蔽"))
                        .id(format!("blocked-unblock-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.unblock_friend(value.clone(), cx);
                            cx.notify();
                        })),
                ),
        );
    }
    section
}

/// 添加好友区：输入用户名#标签，Enter 或点按钮发送。
fn add_friend_section(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    v_flex()
        .w_full()
        .gap_3()
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("添加好友")),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("输入对方的用户名和标签来发送好友请求。")),
                ),
        )
        .child(
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_secondary()))
                        .child(crate::i18n::t("用户名#标签")),
                )
                .child(
                    div()
                        .w_full()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_composer()))
                        .child(
                            <Input as Sizable>::with_size(Input::new(&app.add_friend_input), Size::Large)
                                .w_full(),
                        ),
                )
                .child(
                    div()
                        .h(px(38.))
                        .px_5()
                        .flex()
                        .items_center()
                        .gap_2()
                        .self_start()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_color(rgb(palette::WHITE))
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .hover(|el| el.bg(rgb(palette::accent_hover())))
                        .child(ico(IconName::Send, Size::XSmall))
                        .child(crate::i18n::t("发送好友请求"))
                        .id("add-friend-submit")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.send_friend_request(window, cx);
                        })),
                ),
        )
}

/// 空状态提示。
fn empty_hint(text: &'static str) -> Div {
    div()
        .w_full()
        .py_8()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(13.))
        .text_color(rgb(palette::text_dim()))
        .child(text)
}

/// 单个好友行：头像、名称、活动状态，点击主区域发起私信。
///
/// 右侧的「移动到分组」与「屏蔽」两个按钮是主区域的**兄弟节点**，不是子节点：
/// 否则点击按钮会冒泡到行的 on_click 上，顺带把私信窗口打开。
fn friend_row(
    name: &'static str,
    color: u32,
    activity: &'static str,
    online: bool,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let click_name = name.to_string();
    let picker_name = name.to_string();
    let id = format!("friend-row-{name}");

    let main = h_flex()
        .flex_1()
        .min_w_0()
        .gap_3()
        .items_center()
        .child(avatar(
            name.chars().next().unwrap_or('?'),
            color,
            px(40.),
            online,
        ))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .truncate()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if online {
                            rgb(palette::text_primary())
                        } else {
                            rgb(palette::text_secondary())
                        })
                        .child(name),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_dim()))
                        .child(activity),
                ),
        )
        .id(format!("{id}-main"))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.open_dm(click_name.clone(), window, cx);
        }));

    h_flex()
        .h(px(56.))
        .px_3()
        .gap_1()
        .rounded(px(8.))
        .hover(|el| el.bg(rgb(palette::bg_message_hover())))
        .child(main)
        .child(point_icon_button(
            IconName::FolderInput,
            format!("friend-move-group-{name}"),
            Box::new(move |this, x, y, cx| {
                this.open_group_picker(picker_name.clone(), x, y, cx)
            }),
            cx,
        ))
        .child(crate::ui::danger_icon_button(
            IconName::Ban, Size::XSmall, px(28.), format!("friend-block-{name}"),
            Box::new(move |this, _, cx| this.block_friend(name, cx)), cx,
        ))
}

/// 分组标题行：折叠箭头 + 分组名 + 人数 + 在线数，右侧省略号打开分组菜单。
fn group_header(
    group: String,
    total: usize,
    online: usize,
    collapsed: bool,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let toggle_key = group.clone();
    let menu_key = group.clone();
    let label = if group.is_empty() {
        String::from("未分组")
    } else {
        group.clone()
    };
    let id = format!("friend-group-{group}");

    let toggle = h_flex()
        .flex_1()
        .min_w_0()
        .gap_2()
        .items_center()
        .child(ico(
            if collapsed {
                IconName::ChevronRight
            } else {
                IconName::ChevronDown
            },
            Size::XSmall,
        ))
        .child(
            div()
                .truncate()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette::text_secondary()))
                .child(label),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(total.to_string()),
        )
        .when(online > 0, |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::online()))
                    .child(if crate::i18n::is_en() {
                        format!("{online} online")
                    } else {
                        format!("{online} 在线")
                    }),
            )
        })
        .id(format!("{id}-toggle"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.toggle_group_collapsed(toggle_key.clone(), cx);
        }));

    let mut row = h_flex()
        .h(px(28.))
        .px_2()
        .mt(px(8.))
        .gap_1()
        .items_center()
        .rounded(px(4.))
        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
        .child(toggle);
    // 「未分组」没有重命名 / 排序 / 删除，不给菜单按钮。
    if !group.is_empty() {
        row = row.child(point_icon_button(
            IconName::Ellipsis,
            format!("{id}-menu"),
            Box::new(move |this, x, y, cx| this.open_group_menu(menu_key.clone(), x, y, cx)),
            cx,
        ));
    }

    row.id(format!("{id}-row"))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if group.is_empty() {
                    return;
                }
                let x: f32 = event.position.x.into();
                let y: f32 = event.position.y.into();
                this.open_group_menu(group.clone(), x, y, cx);
                cx.notify();
            }),
        )
}

/// 全部好友标签右上角的「新建分组」按钮。
fn new_group_button(cx: &mut Context<DiscordApp>) -> impl IntoElement {
    h_flex()
        .h(px(26.))
        .px_2()
        .gap_1()
        .items_center()
        .rounded(px(4.))
        .text_size(px(12.))
        .text_color(rgb(palette::text_muted()))
        .hover(|el| {
            el.bg(rgb(palette::bg_channel_hover()))
                .text_color(rgb(palette::text_primary()))
        })
        .child(ico(IconName::FolderPlus, Size::XSmall))
        .child(crate::i18n::t("新建分组"))
        .id("friend-group-create")
        .on_click(cx.listener(|this, _, window, cx| {
            this.open_create_group(window, cx);
        }))
}
