use gpui_kit::*;

use crate::app::{DiscordApp, ViewMode};
use crate::ui::theme::palette;
use crate::ui::ico;

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

enum RailEntry {
    Folder(usize),
    Server(usize),
}

/// 拖拽载荷：文件夹下标与服务器名。落点由目标文件夹卡片处理。
struct FolderDrag(usize);
struct ServerRailDrag(String);
struct RailDragGhost;

impl Render for RailDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(2.)).h(px(2.)).bg(rgba(0x00000000))
    }
}

/// 服务器栏的单个服务器图标；尺寸由所属文件夹决定。
fn server_tile(
    app: &DiscordApp,
    index: usize,
    size: f32,
    cx: &mut Context<DiscordApp>,
) -> AnyElement {
    let active = app.view_mode == ViewMode::Server && index == app.active_server;
    let server = &app.servers[index];
    let badge = server.badge.clone();
    let color = server.color;
    let icon_url = server.icon_url.clone();
    let drag_name = server.name.clone();
    let unread = app.server_unread(index);
    let muted = server.notify.is_muted();
    let icon = crate::ui::server_icon(app, &icon_url, &badge, color, px(size), cx);

    v_flex()
        .relative()
        .w(px(size))
        .h(px(size))
        .child(
            h_flex()
                .w(px(size))
                .h(px(size))
                .rounded(px(if active { size * 0.32 } else { size * 0.5 }))
                .bg(rgb(color))
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(palette::WHITE))
                .text_size(px(if size >= 48. { 17. } else { 15. }))
                .font_weight(FontWeight::SEMIBOLD)
                .overflow_hidden()
                .child(icon)
                .hover(|el| el.rounded(px(size * 0.32)))
                .id(format!("rail-server-{index}"))
                .on_drag(ServerRailDrag(drag_name), |_drag, _offset, _window, cx| {
                    cx.new(|_| RailDragGhost)
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_server(index, window, cx);
                })),
        )
        .when(unread > 0, |el| {
            el.child(
                div()
                    .absolute()
                    .bottom(px(-2.))
                    .right(px(-2.))
                    .child(if muted {
                        crate::ui::unread_badge_muted(unread)
                    } else {
                        crate::ui::unread_badge(unread)
                    }),
            )
        })
        .into_any_element()
}

/// 未分组服务器：左侧竖条提示当前选中。
fn server_entry(
    app: &DiscordApp,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> AnyElement {
    let active = app.view_mode == ViewMode::Server && index == app.active_server;
    v_flex()
        .relative()
        .w_full()
        .items_center()
        .gap_1()
        .child(
            div()
                .w(px(4.))
                .h(px(if active { 40. } else { 8. }))
                .absolute()
                .left_0()
                .top(if active { px(4.) } else { px(20.) })
                .rounded(px(2.))
                .bg(rgb(palette::text_primary())),
        )
        .child(server_tile(app, index, 48., cx))
        .into_any_element()
}

/// 最左侧服务器栏：主页、服务器入口与功能按钮。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut rail = v_flex()
        .w(px(72.))
        .h_full()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .py_3()
        .bg(rgb(palette::bg_rail()));

    let home_active = matches!(app.view_mode, ViewMode::DirectMessage | ViewMode::Friends);
    rail = rail.child(
        v_flex()
            .relative()
            .w_full()
            .items_center()
            .gap_1()
            .child(
                div()
                    .w(px(4.))
                    .h(px(if home_active { 40. } else { 8. }))
                    .absolute()
                    .left_0()
                    .top(if home_active { px(4.) } else { px(20.) })
                    .rounded(px(2.))
                    .bg(rgb(palette::text_primary())),
            )
            .child(
                div()
                    .w(px(48.))
                    .h(px(48.))
                    .rounded(px(if home_active { 16. } else { 24. }))
                    .bg(rgb(palette::accent()))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(palette::WHITE))
                    .child(ico(IconName::Sparkles, Size::Medium))
                    .hover(|el| el.rounded(px(16.)))
                    .id("rail-home")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show_friends(window, cx);
                    })),
            ),
    );

    rail = rail.child(
        div()
            .w(px(32.))
            .h(px(2.))
            .bg(rgb(palette::bg_divider()))
            .rounded_full(),
    );

    // 文件夹按保存的顺序排在最前，未分组的服务器保持原有顺序。
    let mut ordered: Vec<usize> = (0..app.server_folders.len()).collect();
    ordered.sort_by_key(|index| app.server_folders[*index].position);
    let mut entries: Vec<RailEntry> = ordered
        .into_iter()
        .filter(|index| {
            app.server_folders[*index].server_names.iter().any(|name| {
                app.servers.iter().any(|server| &server.name == name)
            })
        })
        .map(RailEntry::Folder)
        .collect();
    for (index, server) in app.servers.iter().enumerate() {
        if app.folder_of_server(&server.name).is_none() {
            entries.push(RailEntry::Server(index));
        }
    }

    for entry in entries {
        match entry {
            RailEntry::Server(index) => {
                rail = rail.child(server_entry(app, index, cx));
            }
            RailEntry::Folder(folder_index) => {
                let folder = &app.server_folders[folder_index];
                let folder_id = folder.id.clone();
                let collapsed = folder.collapsed;
                let members: Vec<usize> = folder
                    .server_names
                    .iter()
                    .filter_map(|name| {
                        app.servers.iter().position(|server| &server.name == name)
                    })
                    .collect();
                let active_inside = app.view_mode == ViewMode::Server
                    && members.contains(&app.active_server);
                let count = members.len();
                let folder_unread = app.folder_unread(folder_index);
                let folder_muted = app.folder_muted(folder_index);

                let mut card = v_flex()
                    .relative()
                    .w(px(60.))
                    .items_center()
                    .gap_1()
                    .py_1()
                    .rounded(px(20.))
                    .border_1()
                    .border_color(rgb(if active_inside {
                        palette::accent()
                    } else {
                        palette::bg_divider()
                    }))
                    .id(format!("rail-folder-card-{folder_index}"))
                    .on_drop::<FolderDrag>(cx.listener(
                        move |this, drag: &FolderDrag, _, cx| {
                            this.move_server_folder_to(drag.0, folder_index, cx);
                        },
                    ))
                    .on_drop::<ServerRailDrag>(cx.listener(
                        move |this, drag: &ServerRailDrag, _, cx| {
                            this.set_folder_server(folder_index, drag.0.clone(), true, cx);
                        },
                    ));
                let header = h_flex()
                    .w(px(48.))
                    .h(px(18.))
                    .items_center()
                    .justify_center()
                    .gap(px(2.))
                    .rounded(px(9.))
                    .text_color(rgb(palette::text_secondary()))
                    .hover(|el| {
                        el.bg(rgb(palette::bg_toolbar_hover()))
                            .text_color(rgb(palette::text_primary()))
                    })
                    .child(ico(
                        if collapsed {
                            IconName::FolderClosed
                        } else {
                            IconName::FolderOpen
                        },
                        Size::XSmall,
                    ))
                    .child(
                        div()
                            .text_size(px(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(count.to_string()),
                    )
                    .id(format!("rail-folder-{folder_index}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_server_folder_collapsed(folder_id.clone(), cx);
                    }))
                    .on_drag(FolderDrag(folder_index), |_drag, _offset, _window, cx| {
                        cx.new(|_| RailDragGhost)
                    });
                card = card.child(header);
                if !collapsed {
                    let mut stack = v_flex().w_full().items_center().gap_1();
                    for index in members {
                        stack = stack.child(server_tile(app, index, 40., cx));
                    }
                    card = card.child(stack);
                }
                if collapsed && folder_unread > 0 {
                    card = card.child(
                        div()
                            .absolute()
                            .top(px(-3.))
                            .right(px(-3.))
                            .child(if folder_muted {
                                crate::ui::unread_badge_muted(folder_unread)
                            } else {
                                crate::ui::unread_badge(folder_unread)
                            }),
                    );
                }
                rail = rail.child(card);
            }
        }
    }

    let explore_active = app.view_mode == ViewMode::Discover;

    rail.child(
        v_flex()
            .w_full()
            .items_center()
            .gap_2()
            .mt_1()
            .child(
                div()
                    .w(px(48.))
                    .h(px(48.))
                    .rounded(px(24.))
                    .bg(rgb(palette::bg_sidebar()))
                    .text_color(rgb(palette::success()))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ico(IconName::Plus, Size::Medium))
                    .hover(|el| {
                        el.bg(rgb(palette::accent_hover()))
                            .text_color(rgb(palette::WHITE))
                    })
                    .id("rail-create-server")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_create_server(window, cx);
                    })),
            )
            .child(
                div()
                    .w(px(48.))
                    .h(px(48.))
                    .rounded(px(if explore_active { 16. } else { 24. }))
                    .bg(if explore_active {
                        rgb(palette::accent())
                    } else {
                        rgb(palette::bg_sidebar())
                    })
                    .text_color(if explore_active {
                        rgb(palette::WHITE)
                    } else {
                        rgb(palette::success())
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ico(IconName::Compass, Size::Medium))
                    .hover(|el| {
                        el.bg(rgb(palette::accent_hover()))
                            .rounded(px(16.))
                            .text_color(rgb(palette::WHITE))
                    })
                    .id("rail-discover")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_discover(window, cx);
                    })),
            )
            .child(
                div()
                    .w(px(32.))
                    .h(px(2.))
                    .bg(rgb(palette::bg_divider()))
                    .rounded_full(),
            )
            .child(
                div()
                    .w(px(48.))
                    .h(px(48.))
                    .rounded(px(24.))
                    .bg(rgb(palette::bg_sidebar()))
                    .text_color(rgb(palette::success()))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ico(IconName::Download, Size::Medium))
                    .hover(|el| {
                        el.bg(rgb(palette::accent_hover()))
                            .text_color(rgb(palette::WHITE))
                    }),
            ),
    )
}
