//! 群组私信信息：改名、成员列表、添加/移除/退出。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{avatar, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

fn role_permission_button(
    label: &'static str,
    value: bool,
    role_id: String,
    flag: &'static str,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    div()
        .px_1()
        .h(px(18.))
        .flex()
        .items_center()
        .rounded(px(3.))
        .bg(rgb(if value {
            palette::accent()
        } else {
            palette::bg_rail()
        }))
        .text_size(px(9.))
        .text_color(rgb(if value {
            palette::WHITE
        } else {
            palette::text_dim()
        }))
        .id(format!("group-role-perm-{}-{flag}", role_id))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_group_role_permission(role_id.clone(), flag.to_string(), !value, cx);
        }))
        .child(label)
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_group_info {
        return div().into_any_element();
    }
    let Some(group) = app
        .active_group
        .as_ref()
        .and_then(|id| app.group_dms.iter().find(|group| &group.id == id))
    else {
        return div().into_any_element();
    };
    let is_owner = group.owner_id == app.remote.me_id;
    let me_id = app.remote.me_id.clone();
    let my_role = group
        .members
        .iter()
        .find(|member| member.id == me_id)
        .map(|member| member.role.as_str())
        .unwrap_or("member");
    let can_manage = is_owner || my_role == "admin";

    let member_query = app
        .group_members_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_members: Vec<&_> = group
        .members
        .iter()
        .filter(|member| crate::app::group_member_matches(&member.name, &member_query))
        .collect();
    let no_member_match = !group.members.is_empty() && visible_members.is_empty();
    let mut members = v_flex().gap_1();
    members = members.child(
        <Input as Sizable>::with_size(Input::new(&app.group_members_search), Size::Small)
            .w_full(),
    );
    if no_member_match {
        members = members.child(
            div()
                .px_2()
                .py_2()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的成员。")),
        );
    }
    for member in visible_members {
        let id = member.id.clone();
        let is_me = member.id == me_id;
        let is_admin = member.role == "admin";
        let can_remove = !is_me && (is_owner || (my_role == "admin" && member.role == "member"));
        let can_set_role = is_owner && !is_me;
        let next_role = if is_admin { "member" } else { "admin" };
        let role_action = if is_admin { "取消管理员" } else { "设为管理员" };
        let custom_role = member
            .custom_role_id
            .as_ref()
            .and_then(|id| group.roles.iter().find(|role| &role.id == id));
        members = members.child(
            h_flex()
                .h(px(40.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_sidebar()))
                .child(avatar(
                    member.name.chars().next().unwrap_or('?'),
                    member.color,
                    px(26.),
                    false,
                ))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_primary()))
                        .child(member.name.clone()),
                )
                .when(member.id == group.owner_id, |el| {
                    el.child(
                        div()
                            .px_1()
                            .rounded(px(3.))
                            .bg(rgb(palette::bg_channel_hover()))
                            .text_size(px(9.5))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("群主")),
                    )
                })
                .when(member.id != group.owner_id && is_admin, |el| {
                    el.child(
                        div()
                            .px_1()
                            .rounded(px(3.))
                            .bg(rgb(palette::bg_channel_hover()))
                            .text_size(px(9.5))
                            .text_color(rgb(palette::accent()))
                            .child(crate::i18n::t("管理员")),
                    )
                })
                .when(is_owner && member.id != group.owner_id, |el| {
                    let user_id = id.clone();
                    let label = custom_role
                        .map(|role| role.name.clone())
                        .unwrap_or_else(|| "标签".into());
                    let color = custom_role
                        .map(|role| role.color)
                        .unwrap_or(palette::text_dim());
                    el.child(
                        div()
                            .px_1()
                            .rounded(px(3.))
                            .border_1()
                            .border_color(rgb(palette::border_default()))
                            .text_size(px(9.5))
                            .text_color(rgb(color))
                            .id(format!("group-member-custom-role-{id}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.cycle_group_member_role(user_id.clone(), cx);
                            }))
                            .child(label),
                    )
                })
                .when(can_set_role, |el| {
                    let role_id = id.clone();
                    el.child(
                        div()
                            .px_2()
                            .h(px(24.))
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .text_size(px(11.))
                            .text_color(rgb(palette::accent()))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_channel_hover()))
                            })
                            .id(format!("group-member-role-{id}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_group_member_role(
                                    role_id.clone(),
                                    next_role.to_string(),
                                    cx,
                                );
                            }))
                            .child(role_action),
                    )
                })
                .when(can_remove || is_me, |el| {
                    let remove_id = id.clone();
                    el.child(
                        div()
                            .px_2()
                            .h(px(24.))
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .text_size(px(11.))
                            .text_color(rgb(palette::danger()))
                            .hover(|el| {
                                el.bg(rgb(palette::danger()))
                                    .text_color(rgb(palette::WHITE))
                            })
                            .id(format!("group-member-remove-{id}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_group_member(remove_id.clone(), cx);
                            }))
                            .child(if is_me { "退出" } else { "移除" }),
                    )
                }),
        );
    }

    let member_ids: Vec<&str> = group.members.iter().map(|m| m.id.as_str()).collect();
    let add_query = app
        .group_add_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_candidates: Vec<(&crate::data::Friend, String)> = app
        .friends
        .iter()
        .filter_map(|friend| {
            let uid = app.remote.people.get(friend.name).cloned()?;
            if member_ids.contains(&uid.as_str()) {
                return None;
            }
            crate::app::friend_matches_query(friend.name, friend.activity, &add_query)
                .then_some((friend, uid))
        })
        .collect();
    let no_candidate_match =
        !add_query.is_empty() && app.friends.iter().any(|friend| {
            app.remote
                .people
                .get(friend.name)
                .is_some_and(|uid| !member_ids.contains(&uid.as_str()))
        }) && visible_candidates.is_empty();
    let mut candidates = v_flex().gap_1();
    candidates = candidates.child(
        <Input as Sizable>::with_size(Input::new(&app.group_add_search), Size::Small).w_full(),
    );
    if no_candidate_match {
        candidates = candidates.child(
            div()
                .px_2()
                .py_2()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的好友")),
        );
    }
    for (friend, uid) in visible_candidates {
        let add_id = uid.clone();
        candidates = candidates.child(
            h_flex()
                .h(px(36.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(4.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(avatar(
                    friend.name.chars().next().unwrap_or('?'),
                    friend.color,
                    px(24.),
                    friend.online,
                ))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(friend.name),
                )
                .child(
                    div()
                        .px_2()
                        .text_size(px(11.))
                        .text_color(rgb(palette::accent()))
                        .id(format!("group-member-add-{uid}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.add_group_member(add_id.clone(), cx);
                        }))
                        .child(crate::i18n::t("+ 添加")),
                ),
        );
    }

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(0x000000cc))
        .id("group-info-backdrop")
        .on_click(cx.listener(|this, _, _, cx| this.close_group_info(cx)))
        .child(
            v_flex()
                .w(px(460.))
                .max_h(px(580.))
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
                        .items_center()
                        .justify_between()
                        .border_b_1()
                        .border_color(rgb(palette::border_default()))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(ico(IconName::Users, Size::Small))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(crate::i18n::t("群组信息")),
                                ),
                        )
                        .child(
                            div()
                                .w(px(26.))
                                .h(px(26.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .text_color(rgb(palette::text_muted()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(ico(IconName::X, Size::Small))
                                .id("group-info-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_group_info(cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .p_4()
                        .gap_3()
                        .when(app.group_info_notice.is_some(), |el| {
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(app.group_info_notice.clone().unwrap_or_default()),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(crate::i18n::t("群公告")),
                        )
                        .when(!can_manage, |el| {
                            el.child(
                                div()
                                    .max_h(px(80.))
                                    .overflow_hidden()
                                    .text_size(px(12.5))
                                    .text_color(rgb(if group.announcement.is_empty() {
                                        palette::text_dim()
                                    } else {
                                        palette::text_secondary()
                                    }))
                                    .child(if group.announcement.is_empty() {
                                        crate::i18n::t("暂无公告").to_string()
                                    } else {
                                        group.announcement.clone()
                                    }),
                            )
                        })
                        .when(can_manage, |el| {
                            el.child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.group_announcement_input),
                                            Size::Small,
                                        )
                                        .flex_1(),
                                    )
                                    .child(
                                        div()
                                            .h(px(30.))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .rounded(px(4.))
                                            .bg(rgb(palette::accent()))
                                            .text_size(px(12.))
                                            .text_color(rgb(palette::WHITE))
                                            .id("group-announcement-save")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.save_group_announcement(cx);
                                            }))
                                            .child(crate::i18n::t("保存公告")),
                                    ),
                            )
                        })
                        .when(is_owner, |el| {
                            let mut rows = v_flex().gap_1();
                            for (label, key, value) in [
                                (
                                    "管理员可管理成员",
                                    "admin_can_manage_members",
                                    group.admin_can_manage_members,
                                ),
                                (
                                    "管理员可修改群名与公告",
                                    "admin_can_edit_info",
                                    group.admin_can_edit_info,
                                ),
                                (
                                    "普通成员可添加成员",
                                    "members_can_add",
                                    group.members_can_add,
                                ),
                            ] {
                                let flag = key.to_string();
                                rows = rows.child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .h(px(26.))
                                        .child(
                                            div()
                                                .text_size(px(11.5))
                                                .text_color(rgb(palette::text_secondary()))
                                                .child(label),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .h(px(22.))
                                                .flex()
                                                .items_center()
                                                .rounded(px(4.))
                                                .bg(rgb(if value {
                                                    palette::accent()
                                                } else {
                                                    palette::bg_rail()
                                                }))
                                                .text_size(px(10.5))
                                                .text_color(rgb(if value {
                                                    palette::WHITE
                                                } else {
                                                    palette::text_dim()
                                                }))
                                                .id(format!("group-perm-{key}"))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.set_group_permission(
                                                        flag.clone(),
                                                        !value,
                                                        cx,
                                                    );
                                                }))
                                                .child(if value { "允许" } else { "禁止" }),
                                        ),
                                );
                            }
                            el.child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(crate::i18n::t("成员权限")),
                                    )
                                    .child(rows),
                            )
                        })
                        .when(is_owner, |el| {
                            let group_role_query = app
                                .group_roles_search
                                .read(cx)
                                .value()
                                .trim()
                                .to_lowercase();
                            let visible_group_roles: Vec<_> = group
                                .roles
                                .iter()
                                .filter(|role| {
                                    crate::app::role_matches_query(
                                        &role.name,
                                        &group_role_query,
                                    )
                                })
                                .collect();
                            let no_group_role_match =
                                !group.roles.is_empty() && visible_group_roles.is_empty();
                            let mut role_rows = v_flex().gap_1();
                            role_rows = role_rows.child(
                                <Input as Sizable>::with_size(
                                    Input::new(&app.group_roles_search),
                                    Size::Small,
                                )
                                .w_full(),
                            );
                            if no_group_role_match {
                                role_rows = role_rows.child(
                                    div()
                                        .px_2()
                                        .py_2()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t("没有匹配的角色。")),
                                );
                            }
                            for role in visible_group_roles {
                                let role_id = role.id.clone();
                                role_rows = role_rows.child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .h(px(24.))
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(rgb(role.color))
                                                .child(role.name.clone()),
                                        )
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .items_center()
                                                .child(role_permission_button(
                                                    "管成员",
                                                    role.can_manage_members,
                                                    role.id.clone(),
                                                    "can_manage_members",
                                                    cx,
                                                ))
                                                .child(role_permission_button(
                                                    "改资料",
                                                    role.can_edit_info,
                                                    role.id.clone(),
                                                    "can_edit_info",
                                                    cx,
                                                ))
                                                .child(
                                                    div()
                                                        .text_size(px(10.))
                                                        .text_color(rgb(palette::danger()))
                                                        .id(format!("group-role-delete-{}", role.id))
                                                        .on_click(cx.listener(move |this, _, _, cx| {
                                                            this.delete_group_role(role_id.clone(), cx);
                                                        }))
                                                        .child(crate::i18n::t("删除")),
                                                ),
                                        ),
                                );
                            }
                            el.child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(crate::i18n::t("自定义角色")),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                <Input as Sizable>::with_size(
                                                    Input::new(&app.group_role_input),
                                                    Size::Small,
                                                )
                                                .flex_1(),
                                            )
                                            .child(
                                                div()
                                                    .h(px(28.))
                                                    .px_2()
                                                    .flex()
                                                    .items_center()
                                                    .rounded(px(4.))
                                                    .bg(rgb(palette::bg_rail()))
                                                    .text_size(px(11.))
                                                    .text_color(rgb(palette::text_primary()))
                                                    .id("group-role-create")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.create_group_role(cx);
                                                    }))
                                                    .child(crate::i18n::t("新建")),
                                            ),
                                    )
                                    .child(role_rows),
                            )
                        })
                        .when(can_manage, |el| {
                            el.child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.group_rename_input),
                                            Size::Small,
                                        )
                                        .flex_1(),
                                    )
                                    .child(
                                        div()
                                            .h(px(30.))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .rounded(px(4.))
                                            .bg(rgb(palette::accent()))
                                            .text_size(px(12.))
                                            .text_color(rgb(palette::WHITE))
                                            .id("group-info-rename")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.rename_active_group(cx);
                                            }))
                                            .child(crate::i18n::t("保存名称")),
                                    ),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(if crate::i18n::is_en() {
                                    format!("Members ({})", group.members.len())
                                } else {
                                    format!("成员（{}）", group.members.len())
                                }),
                        )
                        .child(
                            div()
                                .max_h(px(260.))
                                .overflow_hidden()
                                .child(members),
                        )
                        .when(!is_owner, |el| {
                            el.child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(crate::i18n::t("添加成员")),
                            )
                        })
                        .when(is_owner, |el| {
                            el.child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(crate::i18n::t("添加成员")),
                            )
                        })
                        .child(
                            div()
                                .max_h(px(180.))
                                .overflow_hidden()
                                .child(candidates),
                        ),
                ),
        )
        .into_any_element()
}
