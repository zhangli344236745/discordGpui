//! 服务器设置各分类内容：只渲染状态与调用业务方法，不持有自身状态。

use gpui_kit::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::{
    AuditRange, CommandUsageRange, DiscordApp, MemberFilter, MemberSort, ROLE_COLORS,
    ServerSettingsSection,
};
use crate::data::{
    AuditKind, AutoModAction, InviteExpiry, PermissionGroup, PermissionState,
    RolePermissionPreset, BOOST_TIERS, PERMISSIONS,
};
use crate::ui::theme::palette;
use crate::ui::{avatar, danger_icon_button, filter_chip, ico, icon_button};

/// 可选的服务器图标颜色。
const SERVER_COLORS: [u32; 6] = [
    0x5865f2, 0xeb459e, 0x57f287, 0xfaa61c, 0xf23f43, 0x00a8fc,
];

/// 分类内容分发。各页面函数统一返回 Div，避免分支类型不一致。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    match app.server_settings_section {
        ServerSettingsSection::Overview => overview(app, cx),
        ServerSettingsSection::Roles => roles(app, cx),
        ServerSettingsSection::Permissions => permissions(app, cx),
        ServerSettingsSection::AutoMod => automod(app, cx),
        ServerSettingsSection::Reports => reports(app, cx),
        ServerSettingsSection::Appeals => appeals(app, cx),
        ServerSettingsSection::Retention => retention(app, cx),
        ServerSettingsSection::Emoji => emoji(app, cx),
        ServerSettingsSection::Soundboard => soundboard(app, cx),
        ServerSettingsSection::Invites => invites(app, cx),
        ServerSettingsSection::Members => members(app, cx),
        ServerSettingsSection::JoinRequests => join_requests(app, cx),
        ServerSettingsSection::Commands => commands(app, cx),
        ServerSettingsSection::Integrations => integrations(app, cx),
        ServerSettingsSection::EventSubs => event_subscriptions(app, cx),
        ServerSettingsSection::Audit => audit(app, cx),
        ServerSettingsSection::Templates => templates(app, cx),
        ServerSettingsSection::Boost => boost(app, cx),
    }
}

// ---------------------------------------------------------------------------
// 公共片段
// ---------------------------------------------------------------------------

fn shell(title: &'static str, desc: &'static str) -> Div {
    v_flex()
        .w_full()
        .p(px(24.))
        .gap(px(16.))
        .child(
            v_flex()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(desc),
                ),
        )
}

/// 设置卡片容器。
fn card() -> Div {
    v_flex()
        .w_full()
        .p(px(16.))
        .gap(px(12.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
}

fn field_label(text: &'static str) -> Div {
    h_flex()
        .gap_1()
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(palette::text_muted()))
        .child(crate::i18n::t(text))
        .child(
            div()
                .text_color(rgb(palette::danger()))
                .child("*"),
        )
}

fn hint(text: &'static str) -> Div {
    div()
        .text_size(px(11.))
        .text_color(rgb(palette::text_dim()))
        .child(crate::i18n::t(text))
}

/// 表单分组标签：比 `field_label` 轻，用于同一卡片里的子选项（频道 / 有效期等）。
fn chip_label(text: &'static str) -> Div {
    div()
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(palette::text_muted()))
        .child(crate::i18n::t(text))
}

// ---------------------------------------------------------------------------
// 概览
// ---------------------------------------------------------------------------

fn overview(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let server = app.active_server_ref();
    let badge = server.badge.clone();
    let color = server.color;
    let icon_url = server.icon_url.clone();
    let has_icon = !icon_url.is_empty();
    let icon_preview = crate::ui::server_icon(app, &icon_url, &badge, color, px(56.), cx);

    let mut swatches = h_flex().gap_2();
    for (index, value) in SERVER_COLORS.iter().enumerate() {
        let selected = *value == color;
        let picked = *value;
        swatches = swatches.child(
            div()
                .w(px(28.))
                .h(px(28.))
                .rounded_full()
                .bg(rgb(picked))
                .border_2()
                .border_color(if selected {
                    rgb(palette::text_primary())
                } else {
                    rgb(palette::bg_sidebar())
                })
                .hover(|el| el.border_color(rgb(palette::text_secondary())))
                .id(format!("server-color-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_server_color(picked, cx);
                })),
        );
    }

    shell(
        "概览",
        "服务器名称与图标会立即反映到左侧服务器栏与侧栏标题。",
    )
    .child(
        card()
            .child(
                h_flex()
                    .gap_4()
                    .items_center()
                    .child(icon_preview)
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::text_primary()))
                                    .child(crate::i18n::t("服务器图标")),
                            )
                            .child(hint("徽标取名称首字符，改名后自动更新"))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(filter_chip(
                                        crate::i18n::t("上传图标"),
                                        false,
                                        "server-icon-upload",
                                        Box::new(|this: &mut DiscordApp, _, cx| {
                                            this.upload_server_icon(cx);
                                        }),
                                        cx,
                                    ))
                                    .when(has_icon, |el| {
                                        el.child(filter_chip(
                                            crate::i18n::t("移除图标"),
                                            false,
                                            "server-icon-remove",
                                            Box::new(|this: &mut DiscordApp, _, cx| {
                                                this.remove_server_icon(cx);
                                            }),
                                            cx,
                                        ))
                                    }),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label("服务器名称"))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::bg_rail()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.server_name_edit),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .h(px(32.))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::accent()))
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette::WHITE))
                                    .hover(|el| el.bg(rgb(palette::accent_hover())))
                                    .child(crate::i18n::t("保存"))
                                    .id("server-overview-save")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_server_overview(cx);
                                    })),
                            ),
                    )
                    .child(hint("按 Enter 或点保存生效；改名会同步迁移该服务器的消息记录与分类折叠状态")),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label("服务器简介"))
                    .child(
                        div()
                            .w_full()
                            .rounded(px(6.))
                            .bg(rgb(palette::bg_rail()))
                            .child(
                                <Input as Sizable>::with_size(
                                    Input::new(&app.server_desc_edit),
                                    Size::Small,
                                )
                                .w_full(),
                            ),
                    )
                    .child(hint("显示在邀请页与服务器信息中，留空则保持原简介")),
            ),
    )
    .child(
        card()
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::text_primary()))
                    .child(crate::i18n::t("图标颜色")),
            )
            .child(swatches)
            .child(hint("点击色块立即生效，无需保存")),
    )
    .child({
        let banner_url = app.active_server_ref().banner_url.clone();
        let has_banner = !banner_url.is_empty();
        let preview: AnyElement = if let Some(render) = app.ensure_image(&banner_url, cx) {
            img(ImageSource::Render(render))
                .w_full()
                .h(px(100.))
                .rounded(px(8.))
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .w_full()
                .h(px(100.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(rgb(palette::bg_rail()))
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("未设置横幅"))
                .into_any_element()
        };
        card()
            .child(field_label("服务器横幅"))
            .child(preview)
            .child(
                h_flex()
                    .gap_2()
                    .child(filter_chip(
                        crate::i18n::t("上传横幅"),
                        false,
                        "server-banner-upload",
                        Box::new(|this: &mut DiscordApp, _, cx| {
                            this.upload_server_banner(cx);
                        }),
                        cx,
                    ))
                    .when(has_banner, |el| {
                        el.child(filter_chip(
                            crate::i18n::t("移除横幅"),
                            false,
                            "server-banner-remove",
                            Box::new(|this: &mut DiscordApp, _, cx| {
                                this.remove_server_banner(cx);
                            }),
                            cx,
                        ))
                    }),
            )
            .child(hint("横幅展示在发现页服务器详情顶部。"))
    })
    .child({
        let current = app.active_server_ref().verification_level;
        let mut chips = h_flex().flex_wrap().gap_2();
        for (level, label) in [
            (0u8, "无"),
            (1, "低 · 验证邮箱"),
            (2, "中 · 邮箱 + 5 分钟"),
            (3, "高 · 邮箱 + 10 分钟"),
        ] {
            chips = chips.child(filter_chip(
                label,
                current == level,
                format!("server-verification-{level}"),
                Box::new(move |this: &mut DiscordApp, _, cx| {
                    this.set_server_verification(level, cx);
                }),
                cx,
            ));
        }
        card()
            .child(field_label("验证等级"))
            .child(chips)
            .child(hint("限制新成员发言：验证邮箱、账号时长，降低刷号与骚扰。"))
    })
    .child({
        let enabled = app.active_server_ref().join_notify;
        let mut chips = h_flex().gap_2();
        for (value, label) in [(true, "启用"), (false, "关闭")] {
            chips = chips.child(filter_chip(
                label,
                enabled == value,
                format!("server-join-notify-{value}"),
                Box::new(move |this: &mut DiscordApp, _, cx| {
                    this.set_server_join_notify(value, cx);
                }),
                cx,
            ));
        }
        card()
            .child(field_label("新成员加入通知"))
            .child(chips)
            .child(hint("通过邀请或发现页加入时，向服务器所有者发送通知。"))
    })
    .child({
        let enabled = app.active_server_ref().join_approval;
        let mut chips = h_flex().gap_2();
        for (value, label) in [(true, "启用"), (false, "关闭")] {
            chips = chips.child(filter_chip(
                label,
                enabled == value,
                format!("server-join-approval-{value}"),
                Box::new(move |this: &mut DiscordApp, _, cx| {
                    this.set_server_join_approval(value, cx);
                }),
                cx,
            ));
        }
        card()
            .child(field_label("加入需要审批"))
            .child(chips)
            .child(hint("开启后，通过发现页加入需管理员在「加入申请」中审批。"))
            .child(field_label("入群问题"))
            .child({
                let join_questions = app.active_server_ref().join_questions.clone();
                let mut questions_col = v_flex().w_full().gap_2();
                if join_questions.is_empty() {
                    questions_col = questions_col.child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_muted()))
                            .child(crate::i18n::t("尚未设置入群问题")),
                    );
                }
                for (qi, question) in join_questions.iter().enumerate() {
                    let text = question.clone();
                    questions_col = questions_col.child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .py_1()
                            .rounded(px(6.))
                            .bg(rgb(palette::bg_sidebar()))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::text_primary()))
                                    .child(format!("{}. {}", qi + 1, text)),
                            )
                            .child(filter_chip(
                                crate::i18n::t("移除"),
                                false,
                                format!("remove-join-question-{qi}"),
                                Box::new(move |this: &mut DiscordApp, _, cx| {
                                    this.remove_server_join_question(qi, cx);
                                }),
                                cx,
                            )),
                    );
                }
                if join_questions.len() < 3 {
                    questions_col = questions_col.child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::bg_composer()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.join_question_input),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(filter_chip(
                                crate::i18n::t("添加问题"),
                                true,
                                "add-join-question",
                                Box::new(|this: &mut DiscordApp, window, cx| {
                                    this.add_server_join_question(window, cx);
                                }),
                                cx,
                            )),
                    );
                }
                questions_col
            })
            .child(hint("最多设置 3 个入群问题，申请人需逐一回答；回答会显示在加入申请中。"))
            .when(app.join_question_notice.is_some(), |el| {
                el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::accent()))
                        .child(app.join_question_notice.unwrap_or_default()),
                )
            })
    })
    .child({
        let pending = app.join_requests_pending;
        let names: Vec<String> = app
            .server_join_requests
            .iter()
            .take(3)
            .map(|request| request.user.name.clone())
            .collect();
        let mut card = card()
            .child(field_label("待处理加入申请"))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(if pending == 0 {
                        crate::i18n::t("当前没有待处理的加入申请。").to_string()
                    } else if crate::i18n::is_en() {
                        format!("{pending} pending · {}", names.join(", "))
                    } else {
                        format!("{pending} 条待处理 · {}", names.join("、"))
                    }),
            )
            .child(hint("审批通过后自动成为成员；可前往「加入申请」查看全部。"));
        if pending > 0 {
            card = card.child(
                h_flex().w_full().justify_end().child(filter_chip(
                    crate::i18n::t("查看加入申请"),
                    true,
                    "overview-join-requests",
                    Box::new(|this: &mut DiscordApp, window, cx| {
                        this.select_server_settings_section(
                            crate::app::ServerSettingsSection::JoinRequests,
                            window,
                            cx,
                        );
                    }),
                    cx,
                )),
            );
        }
        card
    })
    .child({
        let current = app.active_server_ref().welcome_channel_id.clone();
        let channels: Vec<String> = app
            .active_server_ref()
            .categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .filter(|channel| channel.kind == crate::data::ChannelKind::Text)
            .map(|channel| channel.name.clone())
            .take(6)
            .collect();
        let mut chips = h_flex().flex_wrap().gap_2();
        chips = chips.child(filter_chip(
            "关闭",
            current.is_none(),
            "server-welcome-channel-off",
            Box::new(|this: &mut DiscordApp, _, cx| {
                this.set_server_welcome_channel(None, cx);
            }),
            cx,
        ));
        for name in channels {
            let selected = current.as_deref() == Some(name.as_str());
            let value = name.clone();
            chips = chips.child(filter_chip(
                name,
                selected,
                format!("server-welcome-channel-{value}"),
                Box::new(move |this: &mut DiscordApp, _, cx| {
                    this.set_server_welcome_channel(Some(value.clone()), cx);
                }),
                cx,
            ));
        }
        let selected = &app.active_server_ref().join_role_ids;
        let mut role_chips = h_flex().flex_wrap().gap_2();
        for role in app.roles.iter().filter(|role| !role.is_everyone) {
            let active = selected.contains(&role.id);
            let role_id = role.id.clone();
            role_chips = role_chips.child(filter_chip(
                role.name.clone(),
                active,
                format!("server-join-role-{}", role.id),
                Box::new(move |this: &mut DiscordApp, _, cx| {
                    this.toggle_join_role(role_id.clone(), cx);
                }),
                cx,
            ));
        }
        let self_selected = &app.active_server_ref().self_role_ids;
        let mut self_role_chips = h_flex().flex_wrap().gap_2();
        for role in app.roles.iter().filter(|role| !role.is_everyone) {
            let active = self_selected.contains(&role.id);
            let role_id = role.id.clone();
            self_role_chips = self_role_chips.child(filter_chip(
                role.name.clone(),
                active,
                format!("server-self-role-{}", role.id),
                Box::new(move |this: &mut DiscordApp, _, cx| {
                    this.toggle_self_role_config(role_id.clone(), cx);
                }),
                cx,
            ));
        }
        card()
            .child(field_label("入群自动角色"))
            .child(role_chips)
            .child(hint("新成员加入时自动获得所选角色，最多 10 个。"))
            .child(field_label("可自我分配角色"))
            .child(self_role_chips)
            .child(hint("成员可在服务器菜单中自行领取这些角色。"))
            .child(field_label("入群欢迎消息"))
            .child(chips)
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.welcome_template_edit),
                            Size::Small,
                        )
                        .flex_1(),
                    )
                    .child(filter_chip(
                        crate::i18n::t("保存"),
                        false,
                        "server-welcome-template-save",
                        Box::new(|this: &mut DiscordApp, _, cx| {
                            this.save_server_welcome_template(cx);
                        }),
                        cx,
                    )),
            )
            .child({
                let server = app.active_server_ref().name.clone();
                let template = app.welcome_template_edit.read(cx).value().trim().to_string();
                let preview = if template.is_empty() {
                    if crate::i18n::is_en() {
                        format!("Welcome 你 to {server}!")
                    } else {
                        format!("欢迎 你 加入 {server}！")
                    }
                } else {
                    template
                        .replace("{user}", "你")
                        .replace("{server}", &server)
                };
                div()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(format!("{}: {preview}", crate::i18n::t("预览")))
            })
            .child(hint("留空使用默认欢迎语；支持 {user} 与 {server}。"))
            .child(join_flow_summary(app))
    })
    .child({
        let (status, note) = app
            .discovery_by_server
            .get(&app.active_server_name())
            .cloned()
            .unwrap_or(("draft".into(), String::new()));
        let (label, color) = match status.as_str() {
            "pending" => ("审核中", palette::accent()),
            "approved" => ("已上架", palette::success()),
            "rejected" => ("未通过", palette::danger()),
            _ => ("未提交", palette::text_dim()),
        };
        let can_submit = matches!(status.as_str(), "draft" | "rejected");
        let can_withdraw = matches!(status.as_str(), "pending" | "approved");
        let mut card = card()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(field_label("发现页上架"))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(color))
                            .child(label),
                    ),
            )
            .child(hint("简介至少 20 字；审核通过后才会出现在公开目录。"));
        if !note.is_empty() {
            card = card.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::danger()))
                    .child(if crate::i18n::is_en() {
                        format!("Review note: {note}")
                    } else {
                        format!("审核意见：{note}")
                    }),
            );
        }
        card = card.child(
            h_flex()
                .gap_2()
                .justify_end()
                .when(can_submit, |el| {
                    el.child(
                        div()
                            .h(px(28.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::accent()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::WHITE))
                            .id("server-discovery-submit")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_server_discovery(cx);
                            }))
                            .child(crate::i18n::t("提交审核")),
                    )
                })
                .when(can_withdraw, |el| {
                    el.child(
                        div()
                            .h(px(28.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_channel_hover()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .id("server-discovery-withdraw")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.withdraw_server_discovery(cx);
                            }))
                            .child(crate::i18n::t("撤回上架")),
                    )
                }),
        );
        card
    })
    .child({
        let server_name = app.active_server_name();
        let selected = app
            .preview_channel_by_server
            .get(&server_name)
            .cloned()
            .flatten();
        let mut chips = h_flex().flex_wrap().gap_2();
        let mut count = 0;
        if let Some(server) = app.servers.get(app.active_server) {
            for category in &server.categories {
                for channel in &category.channels {
                    if channel.kind != crate::data::ChannelKind::Text {
                        continue;
                    }
                    let key = format!("{server_name}/{}", channel.name);
                    let Some(channel_id) = app.remote.channels.get(&key).cloned() else {
                        continue;
                    };
                    count += 1;
                    let active = selected.as_deref() == Some(channel_id.as_str());
                    let pick_id = channel_id.clone();
                    chips = chips.child(
                        div()
                            .h(px(26.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded_full()
                            .bg(rgb(if active {
                                palette::accent()
                            } else {
                                palette::bg_rail()
                            }))
                            .text_size(px(11.))
                            .text_color(rgb(if active {
                                palette::WHITE
                            } else {
                                palette::text_secondary()
                            }))
                            .id(format!("server-preview-channel-{count}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_server_preview_channel(Some(pick_id.clone()), cx);
                            }))
                            .child(format!("#{}", channel.name)),
                    );
                }
            }
        }
        if count == 0 {
            chips = chips.child(hint("暂无文本频道"));
        }
        chips = chips.child(
            div()
                .h(px(26.))
                .px_3()
                .flex()
                .items_center()
                .rounded_full()
                .bg(rgb(if selected.is_none() {
                    palette::bg_mention()
                } else {
                    palette::bg_rail()
                }))
                .text_size(px(11.))
                .text_color(rgb(palette::text_secondary()))
                .id("server-preview-channel-off")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_server_preview_channel(None, cx);
                }))
                .child(crate::i18n::t("关闭试读")),
        );
        card()
            .child(field_label("试读频道"))
            .child(chips)
            .child(hint("非成员可在发现页只读该频道最近 10 条消息；关闭后不展示"))
    })
}

// ---------------------------------------------------------------------------
// 角色
// ---------------------------------------------------------------------------

struct RoleDrag(usize);

struct RoleDragGhost;

impl Render for RoleDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(2.)).h(px(2.)).bg(rgba(0x00000000))
    }
}

fn roles(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let selected = app.selected_role.clone();

    // 左栏：角色列表（顺序即成员栏分组顺序）+ 新建。
    let total = app.roles.len();
    let role_query = app.role_search.read(cx).value().trim().to_lowercase();
    let visible_roles: Vec<(usize, &crate::data::Role)> = app
        .roles
        .iter()
        .enumerate()
        .filter(|(_, role)| crate::app::role_matches_query(&role.name, &role_query))
        .collect();
    let no_role_match = !app.roles.is_empty() && visible_roles.is_empty();
    let mut list = v_flex().w_full().gap(px(2.));
    if no_role_match {
        list = list.child(hint("没有匹配的角色。"));
    }
    for (index, role) in visible_roles {
        let name = role.name.clone();
        let is_selected = selected.as_deref() == Some(role.name.as_str());
        let count = app.role_member_count(&role.name);
        let icon = role.icon.clone();
        let can_up = index > 0;
        let can_down = index + 1 < total;
        list = list.child(
            h_flex()
                .w_full()
                .h(px(40.))
                .px_2()
                .gap_1()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(if is_selected {
                    palette::bg_rail()
                } else {
                    palette::bg_sidebar()
                }))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .id(format!("role-drop-{index}"))
                .on_drag(RoleDrag(index), |_drag, _offset, _window, cx| {
                    cx.new(|_| RoleDragGhost)
                })
                .on_drop::<RoleDrag>(cx.listener(move |this, drag: &RoleDrag, _, cx| {
                    this.move_role_to(drag.0, index, cx);
                }))
                .child(
                    h_flex()
                        .flex_1()
                        .h_full()
                        .gap_2()
                        .items_center()
                        .child(if icon.is_empty() {
                            div()
                                .w(px(8.))
                                .h(px(8.))
                                .rounded_full()
                                .bg(rgb(role.color))
                                .into_any_element()
                        } else {
                            div()
                                .w(px(18.))
                                .text_size(px(12.))
                                .child(icon)
                                .into_any_element()
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(rgb(role.color))
                                .child(role.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(if crate::i18n::is_en() {
                        format!("{count} people")
                    } else {
                        format!("{count} 人")
                    }),
                        )
                        .id(format!("role-row-{index}"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.select_role(name.clone(), window, cx);
                        })),
                )
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .w(px(18.))
                                .h(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.))
                                .text_color(rgb(if can_up {
                                    palette::text_secondary()
                                } else {
                                    palette::text_dim()
                                }))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(ico(IconName::ArrowUp, Size::XSmall))
                                .id(format!("role-up-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.move_role(index, -1, cx);
                                })),
                        )
                        .child(
                            div()
                                .w(px(18.))
                                .h(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.))
                                .text_color(rgb(if can_down {
                                    palette::text_secondary()
                                } else {
                                    palette::text_dim()
                                }))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(ico(IconName::ArrowDown, Size::XSmall))
                                .id(format!("role-down-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.move_role(index, 1, cx);
                                })),
                        ),
                ),
        );
    }

    let left = v_flex()
        .w(px(228.))
        .flex_shrink_0()
        .gap_2()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("角色")),
                )
                .child(
                    h_flex()
                        .h(px(24.))
                        .px_2()
                        .gap_1()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::WHITE))
                        .hover(|el| el.bg(rgb(palette::accent_hover())))
                        .child(ico(IconName::Plus, Size::XSmall))
                        .child(crate::i18n::t("新建"))
                        .id("role-create")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.create_role(window, cx);
                        })),
                ),
        )
        .child(
            <Input as Sizable>::with_size(Input::new(&app.role_search), Size::Small).w_full(),
        )
        .child(list);

    // 右栏：选中角色的详情（名称 / 颜色 / 成员归属 / 删除）。
    let mut detail = card();
    match selected.as_deref() {
        None => {
            detail = detail.child(hint("左侧选择一个角色，或点「新建」创建一个新角色"));
        }
        Some(current) => {
            let color = app.role_color(current);
            let count = app.role_member_count(current);
            let role_member_query = app
                .role_member_search
                .read(cx)
                .value()
                .trim()
                .to_lowercase();
            let visible_role_members: Vec<(usize, &crate::data::Member)> = app
                .members
                .iter()
                .enumerate()
                .filter(|(_, member)| {
                    crate::app::role_member_matches(member.name, &role_member_query)
                })
                .collect();
            let no_role_member_match =
                !app.members.is_empty() && visible_role_members.is_empty();

            let mut swatches = h_flex().flex_wrap().gap_2();
            for (index, value) in ROLE_COLORS.iter().enumerate() {
                let picked = *value;
                let active = picked == color;
                swatches = swatches.child(
                    div()
                        .w(px(26.))
                        .h(px(26.))
                        .rounded_full()
                        .bg(rgb(picked))
                        .border_2()
                        .border_color(rgb(if active {
                            palette::text_primary()
                        } else {
                            palette::bg_sidebar()
                        }))
                        .hover(|el| el.border_color(rgb(palette::text_secondary())))
                        .id(format!("role-color-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_role_color(picked, cx);
                        })),
                );
            }

            // 成员归属：点一行即在「当前角色 / 无角色」之间切换。
            let mut members = v_flex().w_full().gap(px(2.));
            members = members.child(
                <Input as Sizable>::with_size(Input::new(&app.role_member_search), Size::Small)
                    .w_full(),
            );
            if no_role_member_match {
                members = members.child(hint("没有匹配的成员。"));
            }
            for (index, member) in visible_role_members {
                let member_name = member.name;
                let assigned = member.role == Some(current);
                let current_role = member.role.unwrap_or("无角色");

                let mut check = div()
                    .w(px(16.))
                    .h(px(16.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .bg(rgb(if assigned {
                        color
                    } else {
                        palette::bg_rail()
                    }))
                    .text_color(rgb(palette::WHITE));
                if assigned {
                    check = check.child(ico(IconName::Check, Size::XSmall));
                }

                members = members.child(
                    h_flex()
                        .w_full()
                        .h(px(38.))
                        .px_2()
                        .gap_3()
                        .items_center()
                        .rounded(px(6.))
                        .hover(|el| el.bg(rgb(palette::bg_rail())))
                        .child(avatar(
                            member.name.chars().next().unwrap_or('?'),
                            member.color,
                            px(24.),
                            member.online,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(member.name),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(current_role),
                        )
                        .child(check)
                        .id(format!("role-member-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_member_role(member_name, cx);
                        })),
                );
            }

            detail = detail
                .child(
                    v_flex()
                        .gap_1()
                        .child(field_label("角色名称"))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.role_name_edit),
                                                Size::Small,
                                            )
                                            .w_full(),
                                        ),
                                )
                                .child(
                                    div()
                                        .h(px(32.))
                                        .px_4()
                                        .flex()
                                        .items_center()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::accent()))
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(palette::WHITE))
                                        .hover(|el| el.bg(rgb(palette::accent_hover())))
                                        .child(crate::i18n::t("保存"))
                                        .id("role-name-save")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.save_role_name(cx);
                                        })),
                                ),
                        )
                        .child(hint(app.role_notice.unwrap_or(
                            "按 Enter 或点保存生效；改名会同步到成员与成员栏分组",
                        ))),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .child(field_label("角色图标"))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.role_icon_edit),
                                                Size::Small,
                                            )
                                            .w_full(),
                                        ),
                                )
                                .child(
                                    div()
                                        .h(px(32.))
                                        .px_4()
                                        .flex()
                                        .items_center()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(palette::text_primary()))
                                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                        .child(crate::i18n::t("保存图标"))
                                        .id("role-icon-save")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.save_role_icon(cx);
                                        })),
                                ),
                        )
                        .child(hint("emoji 或短文本，最多 32 个字符；留空恢复颜色圆点")),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child(chip_label("角色颜色"))
                        .child(swatches),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(chip_label("成员"))
                                .child(
                                    div()
                                        .px_2()
                                        .h(px(18.))
                                        .flex()
                                        .items_center()
                                        .rounded_full()
                                        .bg(rgb(palette::bg_rail()))
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_muted()))
                                        .child(if crate::i18n::is_en() {
                        format!("{count} people")
                    } else {
                        format!("{count} 人")
                    }),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .h(px(22.))
                                        .flex()
                                        .items_center()
                                        .rounded(px(4.))
                                        .bg(rgb(palette::bg_rail()))
                                        .text_size(px(10.5))
                                        .text_color(rgb(palette::text_secondary()))
                                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                        .id("role-bulk-add")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.bulk_assign_selected_role(true, cx);
                                        }))
                                        .child(crate::i18n::t("全部加入")),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .h(px(22.))
                                        .flex()
                                        .items_center()
                                        .rounded(px(4.))
                                        .bg(rgb(palette::bg_rail()))
                                        .text_size(px(10.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                        .id("role-bulk-remove")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.bulk_assign_selected_role(false, cx);
                                        }))
                                        .child(crate::i18n::t("全部移除")),
                                ),
                        )
                        .child(members)
                        .child(hint("点成员行加入 / 移除该角色；未分配角色的成员归入「在线 / 离线」")),
                )
                .child(
                    h_flex()
                        .h(px(32.))
                        .px_3()
                        .gap_1()
                        .items_center()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::danger()))
                        .hover(|el| {
                            el.bg(rgb(palette::danger()))
                                .text_color(rgb(palette::WHITE))
                        })
                        .child(ico(IconName::Trash, Size::XSmall))
                        .child(crate::i18n::t("删除角色"))
                        .id("role-delete")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.delete_role(cx);
                        })),
                );
        }
    }

    shell(
        "角色",
        "角色决定成员栏的分组与颜色；改名会同步到所有成员。",
    )
    .child(
        h_flex()
            .w_full()
            .gap_4()
            .items_start()
            .child(left)
            .child(div().flex_1().min_w_0().child(detail)),
    )
}

// ---------------------------------------------------------------------------
// 权限
// ---------------------------------------------------------------------------

/// 单个权限行的三态按钮：继承（灰）/ 允许（绿勾）/ 拒绝（红叉），点击循环切换。
fn permission_state_button(
    role: &str,
    key: &'static str,
    label: &'static str,
    state: PermissionState,
    id: String,
    cx: &mut Context<DiscordApp>,
) -> Stateful<Div> {
    let (bg, icon, icon_color) = match state {
        PermissionState::Unset => (palette::bg_rail(), IconName::Minus, palette::text_muted()),
        PermissionState::Allow => (palette::success(), IconName::Check, palette::WHITE),
        PermissionState::Deny => (palette::danger(), IconName::X, palette::WHITE),
    };
    let owned_role = role.to_string();
    div()
        .w(px(76.))
        .h(px(28.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(px(5.))
        .bg(rgb(bg))
        .hover(|el| el.opacity(0.85))
        .child(ico(icon, Size::XSmall).text_color(rgb(icon_color)))
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(icon_color))
                .child(state.label()),
        )
        .id(id)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.cycle_permission(owned_role.clone(), key, label, cx);
        }))
}

fn permissions(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    // 顶部角色 tabs：复用 selected_role，点击只切聚焦角色。
    let mut tabs = h_flex().w_full().gap_2().flex_wrap();
    let current = app.permission_role();
    let permission_role_query = app
        .permission_role_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_permission_roles: Vec<(usize, &crate::data::Role)> = app
        .roles
        .iter()
        .enumerate()
        .filter(|(_, role)| {
            crate::app::role_matches_query(&role.name, &permission_role_query)
        })
        .collect();
    let no_permission_role_match =
        !app.roles.is_empty() && visible_permission_roles.is_empty();
    if no_permission_role_match {
        tabs = tabs.child(hint("没有匹配的角色。"));
    }
    for (index, role) in visible_permission_roles {
        let active = current.as_deref() == Some(role.name.as_str());
        let name = role.name.clone();
        let count = app.role_member_count(&role.name);
        tabs = tabs.child(
            h_flex()
                .h(px(34.))
                .px_3()
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(if active {
                    palette::accent()
                } else {
                    palette::border_default()
                }))
                .bg(rgb(if active {
                    palette::bg_channel_selected()
                } else {
                    palette::bg_sidebar()
                }))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(rgb(role.color)))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette::text_primary()))
                        .child(name.clone()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_muted()))
                        .child(format!("{count}")),
                )
                .id(format!("permission-role-tab-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_permission_role(name.clone(), cx);
                })),
        );
    }

    let mut body = v_flex().w_full().gap(px(14.));
    if let Some(role) = current.as_deref() {
        let role_color = app.role_color(role);
        let mut presets = h_flex()
            .gap_2()
            .items_center()
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t("快速模板")),
            );
        for preset in [
            RolePermissionPreset::ReadOnly,
            RolePermissionPreset::Member,
            RolePermissionPreset::Moderator,
            RolePermissionPreset::Admin,
        ] {
            let role_name = role.to_string();
            presets = presets.child(filter_chip(
                preset.label(),
                false,
                format!("role-permission-preset-{}", preset.key()),
                Box::new(move |this, _, cx| {
                    this.apply_role_permission_preset(role_name.clone(), preset, cx);
                }),
                cx,
            ));
        }
        body = body.child(presets);
        // 按权限分组渲染：每组一个标题 + 若干权限行。
        for group in PermissionGroup::ALL {
            let mut group_card = card().child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(4.))
                            .h(px(14.))
                            .rounded(px(2.))
                            .bg(rgb(role_color)),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(group.label()),
                    ),
            );
            for def in PERMISSIONS.iter().filter(|def| def.group == group) {
                let state = app.permission_state(role, def.key);
                let row = h_flex()
                    .w_full()
                    .min_h(px(40.))
                    .px_2()
                    .gap_3()
                    .items_center()
                    .justify_between()
                    .rounded(px(6.))
                    .hover(|el| el.bg(rgb(palette::bg_message_hover())))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(rgb(palette::text_primary()))
                                    .child(def.label),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(def.hint),
                            ),
                    )
                    .child(permission_state_button(
                        role,
                        def.key,
                        def.label,
                        state,
                        format!("permission-toggle-{}-{}", role, def.key),
                        cx,
                    ));
                group_card = group_card.child(row);
            }
            body = body.child(group_card);
        }
    } else {
        body = body.child(card().child(hint("当前服务器没有角色，请先在「角色」分类创建")));
    }

    let permission_template_query = app
        .permission_template_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_permission_templates: Vec<(usize, &crate::net::dto::PermissionTemplateSummaryDto)> = app
        .permission_templates
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            crate::app::permission_template_matches(
                &item.name,
                &item.created_by,
                &permission_template_query,
            )
        })
        .collect();
    let no_permission_template_match =
        !app.permission_templates.is_empty() && visible_permission_templates.is_empty();
    let mut template_rows = v_flex().gap_1();
    for (index, item) in visible_permission_templates {
        let apply_id = item.id.clone();
        let delete_id = item.id.clone();
        template_rows = template_rows.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_primary()))
                        .child(format!("{} v{}", item.name, item.version)),
                )
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!(
                            "{} · {}",
                            item.created_by,
                            item.created_at.get(0..16).unwrap_or("").replace('T', " ")
                        )),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_sidebar()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_secondary()))
                        .id(format!("permission-template-diff-{index}"))
                        .on_click(cx.listener({
                            let diff_id = item.id.clone();
                            move |this, _, _, cx| {
                                this.load_permission_template_diff(diff_id.clone(), cx);
                            }
                        }))
                        .child(crate::i18n::t("对比当前")),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::WHITE))
                        .id(format!("permission-template-apply-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.apply_saved_permission_template(apply_id.clone(), cx);
                        }))
                        .child(crate::i18n::t("应用")),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_sidebar()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::danger()))
                        .id(format!("permission-template-delete-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.delete_saved_permission_template(delete_id.clone(), cx);
                        }))
                        .child(crate::i18n::t("删除")),
                ),
        );
    }
    if app.permission_templates.is_empty() {
        template_rows = template_rows.child(hint("还没有保存的模板。"));
    } else if no_permission_template_match {
        template_rows = template_rows.child(hint("没有匹配的权限模板。"));
    }
    let mut diff_box = v_flex().gap_1();
    if let Some(diff) = &app.permission_template_diff {
        diff_box = diff_box
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(if crate::i18n::is_en() {
                                format!(
                                    "Compare: {} v{} → Current",
                                    diff.template_name, diff.version
                                )
                            } else {
                                format!(
                                    "对比：{} v{} → 当前",
                                    diff.template_name, diff.version
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("模板 → 当前")),
                    ),
            );
        if !diff.roles_added.is_empty() {
            diff_box = diff_box.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::success()))
                    .child(if crate::i18n::is_en() {
                        format!("Added roles: {}", diff.roles_added.join(", "))
                    } else {
                        format!("新增角色：{}", diff.roles_added.join("、"))
                    }),
            );
        }
        if !diff.roles_removed.is_empty() {
            diff_box = diff_box.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::danger()))
                    .child(if crate::i18n::is_en() {
                        format!("Missing roles: {}", diff.roles_removed.join(", "))
                    } else {
                        format!("缺失角色：{}", diff.roles_removed.join("、"))
                    }),
            );
        }
        for change in &diff.permission_changes {
            diff_box = diff_box.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(format!(
                        "{} · {}：{} → {}",
                        change.role_name,
                        change.permission,
                        change.before,
                        change.after
                    )),
            );
        }
        for change in &diff.override_changes {
            diff_box = diff_box.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_muted()))
                    .child(format!(
                        "#{} · {} · {}：{} → {}",
                        change.channel_name,
                        change.role_name,
                        change.permission,
                        change.before,
                        change.after
                    )),
            );
        }
        if diff.permission_changes.is_empty()
            && diff.override_changes.is_empty()
            && diff.roles_added.is_empty()
            && diff.roles_removed.is_empty()
        {
            diff_box = diff_box.child(hint("模板与当前权限一致。"));
        }
    }

    let template_card = card()
        .child(field_label("跨服务器权限模板"))
        .child(hint("导出当前服务器角色、权限矩阵与频道覆盖；在另一台服务器从剪贴板导入。同名角色会合并，缺失角色自动创建。"))
        .when(app.permission_template_notice.is_some(), |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(app.permission_template_notice.clone().unwrap_or_default()),
            )
        })
        .child(
            h_flex()
                .gap_2()
                .justify_end()
                .child(
                    div()
                        .h(px(28.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("permission-template-export")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_permission_template(cx);
                        }))
                        .child(crate::i18n::t("导出到剪贴板")),
                )
                .child(
                    div()
                        .h(px(28.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::WHITE))
                        .id("permission-template-import")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.import_permission_template(cx);
                        }))
                        .child(crate::i18n::t("从剪贴板导入")),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div().flex_1().child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.permission_template_name_edit),
                            Size::Small,
                        )
                        .w_full(),
                    ),
                )
                .child(
                    div()
                        .h(px(26.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("permission-template-save")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.save_permission_template(cx);
                        }))
                        .child(crate::i18n::t("保存当前为新版本")),
                ),
        )
        .child(
            <Input as Sizable>::with_size(
                Input::new(&app.permission_template_search),
                Size::Small,
            )
            .w_full(),
        )
        .child(template_rows)
        .when(app.permission_template_diff.is_some(), |el| el.child(diff_box));

    shell(
        "权限",
        "按角色配置权限位：继承跟随服务器默认，允许 / 拒绝显式覆盖（演示数据，不影响真实操作）。",
    )
    .child(
        card()
            .child(chip_label("选择角色"))
            .child(
                <Input as Sizable>::with_size(Input::new(&app.permission_role_search), Size::Small)
                    .w_full(),
            )
            .child(tabs)
            .child(hint(app.permission_notice.unwrap_or(
                "点每行右侧按钮循环切换：继承 → 允许 → 拒绝；变更会写入审核日志。",
            ))),
    )
    .child(body)
    .child(template_card)
}

// ---------------------------------------------------------------------------
// 自动审核
// ---------------------------------------------------------------------------

fn automod(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let focus = app.automod_rule_focus();

    // 左栏：规则列表 + 新建输入。
    let rule_query = app.automod_search.read(cx).value().trim().to_lowercase();
    let visible_rules: Vec<(usize, &crate::data::AutoModRule)> = app
        .automod_rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| {
            crate::app::automod_rule_matches(
                &rule.name,
                &rule.description,
                &rule.keywords,
                &rule_query,
            )
        })
        .collect();
    let mut list = v_flex().w_full().gap(px(2.));
    if !app.automod_rules.is_empty() && visible_rules.is_empty() {
        list = list.child(hint("没有匹配的规则"));
    }
    for (index, rule) in visible_rules {
        let active = focus.as_deref() == Some(rule.name.as_str());
        let name = rule.name.clone();
        let enabled = rule.enabled;
        list = list.child(
            h_flex()
                .w_full()
                .min_h(px(40.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(if active {
                    palette::bg_rail()
                } else {
                    palette::bg_sidebar()
                }))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(
                    div()
                        .w(px(8.))
                        .h(px(8.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(if enabled {
                            palette::success()
                        } else {
                            palette::text_dim()
                        })),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(1.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(rule.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_muted()))
                                .child(format!(
                                    "{} · {} · {}",
                                    rule.trigger_label(),
                                    rule.action.label(),
                                    if rule.trigger == "keyword" {
                                        if crate::i18n::is_en() {
                                            format!("{} keywords", rule.keywords.len())
                                        } else {
                                            format!("{} 个关键词", rule.keywords.len())
                                        }
                                    } else {
                                        crate::i18n::t("可配置").to_string()
                                    }
                                ))
                                .child(
                                    if !rule.active_from.is_empty()
                                        || !rule.active_until.is_empty()
                                        || !rule.daily_from.is_empty()
                                    {
                                        " · 定时"
                                    } else {
                                        ""
                                    },
                                ),
                        ),
                )
                .id(format!("automod-rule-{index}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_automod_rule(name.clone(), window, cx);
                })),
        );
    }

    let left = v_flex()
        .w(px(228.))
        .flex_shrink_0()
        .gap_2()
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_primary()))
                .child(crate::i18n::t("规则")),
        )
        .child(
            <Input as Sizable>::with_size(Input::new(&app.automod_search), Size::Small).w_full(),
        )
        .child(list)
        .child(
            v_flex()
                .gap_1()
                .child(chip_label("新建规则"))
                .child(
                    div()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_rail()))
                        .child(
                            <Input as Sizable>::with_size(
                                Input::new(&app.automod_name_edit),
                                Size::Small,
                            )
                            .w_full(),
                        ),
                )
                .child(
                    div()
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::WHITE))
                        .hover(|el| el.bg(rgb(palette::accent_hover())))
                        .child(crate::i18n::t("创建规则"))
                        .id("automod-create")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.create_automod_rule(window, cx);
                        })),
                ),
        );

    // 右栏：选中规则的详情。
    let mut detail = card();
    match focus.as_deref() {
        None => {
            detail = detail.child(hint("左侧选择或新建一条规则"));
        }
        Some(current) => {
            let rule = app
                .automod_rules
                .iter()
                .find(|rule| rule.name == current);
            if let Some(rule) = rule {
                // 启用开关行。
                let toggle_icon = if rule.enabled {
                    IconName::CircleCheck
                } else {
                    IconName::Circle
                };
                let enabled = rule.enabled;
                let action = rule.action;
                let keyword_count = rule.keywords.len();
                let mut exempt_chips = h_flex().flex_wrap().gap_2();
                for (index, role) in app
                    .roles
                    .iter()
                    .filter(|role| !role.is_everyone && !role.id.is_empty())
                    .enumerate()
                {
                    let selected = rule.exempt_role_ids.iter().any(|id| *id == role.id);
                    let role_id = role.id.clone();
                    exempt_chips = exempt_chips.child(
                        div()
                            .h(px(26.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded_full()
                            .bg(rgb(if selected {
                                palette::bg_mention()
                            } else {
                                palette::bg_rail()
                            }))
                            .text_size(px(11.))
                            .text_color(rgb(if selected {
                                palette::text_primary()
                            } else {
                                palette::text_muted()
                            }))
                            .id(format!("automod-exempt-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_automod_exempt_role(role_id.clone(), cx);
                            }))
                            .child(role.name.clone()),
                    );
                }
                if app
                    .roles
                    .iter()
                    .all(|role| role.is_everyone || role.id.is_empty())
                {
                    exempt_chips = exempt_chips.child(hint("暂无自定义角色"));
                }
                let server_name = app.active_server_name();
                let mut channel_chips = h_flex().flex_wrap().gap_2();
                let mut channel_count = 0;
                if let Some(server) = app.servers.get(app.active_server) {
                    for category in &server.categories {
                        for channel in &category.channels {
                            if channel.kind != crate::data::ChannelKind::Text {
                                continue;
                            }
                            let key = format!("{server_name}/{}", channel.name);
                            let Some(channel_id) = app.remote.channels.get(&key).cloned() else {
                                continue;
                            };
                            channel_count += 1;
                            let selected = rule
                                .exempt_channel_ids
                                .iter()
                                .any(|id| *id == channel_id);
                            let toggle_id = channel_id.clone();
                            channel_chips = channel_chips.child(
                                div()
                                    .h(px(26.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .rounded_full()
                                    .bg(rgb(if selected {
                                        palette::bg_mention()
                                    } else {
                                        palette::bg_rail()
                                    }))
                                    .text_size(px(11.))
                                    .text_color(rgb(if selected {
                                        palette::text_primary()
                                    } else {
                                        palette::text_muted()
                                    }))
                                    .id(format!("automod-exempt-channel-{channel_count}"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_automod_exempt_channel(
                                            toggle_id.clone(),
                                            cx,
                                        );
                                    }))
                                    .child(format!("#{}", channel.name)),
                            );
                        }
                    }
                }
                if channel_count == 0 {
                    channel_chips = channel_chips.child(hint("暂无文本频道"));
                }
                let mut category_chips = h_flex().flex_wrap().gap_2();
                let mut category_count = 0;
                if let Some(server) = app.servers.get(app.active_server) {
                    for category in &server.categories {
                        let key = format!("{server_name}/{}", category.name);
                        let Some(category_id) = app.remote.categories.get(&key).cloned() else {
                            continue;
                        };
                        category_count += 1;
                        let selected = rule
                            .exempt_category_ids
                            .iter()
                            .any(|id| *id == category_id);
                        let toggle_id = category_id.clone();
                        category_chips = category_chips.child(
                            div()
                                .h(px(26.))
                                .px_3()
                                .flex()
                                .items_center()
                                .rounded_full()
                                .bg(rgb(if selected {
                                    palette::bg_mention()
                                } else {
                                    palette::bg_rail()
                                }))
                                .text_size(px(11.))
                                .text_color(rgb(if selected {
                                    palette::text_primary()
                                } else {
                                    palette::text_muted()
                                }))
                                .id(format!("automod-exempt-category-{category_count}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_automod_exempt_category(
                                        toggle_id.clone(),
                                        cx,
                                    );
                                }))
                                .child(category.name.clone()),
                        );
                    }
                }
                if category_count == 0 {
                    category_chips = category_chips.child(hint("暂无分类"));
                }
                let mut weekday_chips = h_flex().flex_wrap().gap_2();
                for (day, label) in [
                    (1u32, "周一"),
                    (2, "周二"),
                    (3, "周三"),
                    (4, "周四"),
                    (5, "周五"),
                    (6, "周六"),
                    (7, "周日"),
                ] {
                    let selected = rule.daily_days.contains(&day);
                    weekday_chips = weekday_chips.child(
                        div()
                            .h(px(26.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded_full()
                            .bg(rgb(if selected {
                                palette::bg_mention()
                            } else {
                                palette::bg_rail()
                            }))
                            .text_size(px(11.))
                            .text_color(rgb(if selected {
                                palette::text_primary()
                            } else {
                                palette::text_muted()
                            }))
                            .id(format!("automod-weekday-{day}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_automod_daily_day(day, cx);
                            }))
                            .child(label),
                    );
                }

                detail = detail
                    .child(
                        v_flex()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::text_primary()))
                                    .child(rule.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::text_muted()))
                                    .child(rule.description.clone()),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .h(px(38.))
                            .px_2()
                            .gap_2()
                            .items_center()
                            .justify_between()
                            .rounded(px(6.))
                            .bg(rgb(palette::bg_rail()))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(rgb(palette::text_primary()))
                                    .child(if enabled { "已启用" } else { "已停用" }),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
                                    .items_center()
                                    .child(ico(toggle_icon, Size::XSmall))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(if enabled {
                                                palette::success()
                                            } else {
                                                palette::text_muted()
                                            }))
                                            .child(if enabled { "点击停用" } else { "点击启用" }),
                                    )
                            .id("automod-toggle-enabled")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_automod_rule(cx);
                            })),
                            ),
                    )
                    // 动作切换：拦截 / 警告 两个按钮。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("命中后动作"))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(action_button(
                                        "拦截消息",
                                        "命中关键词时阻止发送",
                                        action == AutoModAction::Block,
                                        "automod-action-block",
                                        AutoModAction::Block,
                                        cx,
                                    ))
                                    .child(action_button(
                                        "发出警告",
                                        "照常发送并提示",
                                        action == AutoModAction::Warn,
                                        "automod-action-warn",
                                        AutoModAction::Warn,
                                        cx,
                                    )),
                            ),
                    )
                    // 触发条件：关键词 / 链接 / 提及刷屏。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("触发条件"))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(automod_trigger_chip(
                                        "关键词",
                                        rule.trigger == "keyword",
                                        "keyword",
                                        cx,
                                    ))
                                    .child(automod_trigger_chip(
                                        "链接过滤 / 刷屏",
                                        rule.trigger == "link",
                                        "link",
                                        cx,
                                    ))
                                    .child(automod_trigger_chip(
                                        "提及刷屏",
                                        rule.trigger == "mention_spam",
                                        "mention_spam",
                                        cx,
                                    ))
                                    .child(automod_trigger_chip(
                                        "消息频率",
                                        rule.trigger == "rate",
                                        "rate",
                                        cx,
                                    )),
                            ),
                    )
                    // 角色豁免：命中的成员跳过该规则。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("豁免角色"))
                            .child(exempt_chips)
                            .child(hint("拥有任一豁免角色的成员不参与该规则扫描")),
                    )
                    // 频道豁免：这些频道内的消息跳过该规则。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("豁免频道"))
                            .child(channel_chips)
                            .child(hint("这些频道内的消息不参与该规则扫描")),
                    )
                    // 分类豁免：整个分类下的频道都跳过该规则。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("豁免分类"))
                            .child(category_chips)
                            .child(hint("分类下所有频道都不参与该规则扫描")),
                    )
                    // 定时生效：留空表示长期生效。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("定时生效"))
                            .child(
                                div()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::bg_rail()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.automod_schedule_from_edit),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::bg_rail()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.automod_schedule_until_edit),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(hint("ISO 8601，留空表示不限制；按 UTC 解释无时区时间"))
                                    .child(
                                        div()
                                            .h(px(28.))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .rounded(px(4.))
                                            .bg(rgb(palette::accent()))
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::WHITE))
                                            .id("automod-save-schedule")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.save_automod_schedule(cx);
                                            }))
                                            .child(crate::i18n::t("保存定时")),
                                    ),
                            ),
                    )
                    // 每日重复时段：支持跨午夜，例如 22:00–06:00。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("每日时段"))
                            .child(
                                div()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::bg_rail()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.automod_daily_from_edit),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::bg_rail()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.automod_daily_until_edit),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(hint(
                                        "UTC HH:MM；同时留空表示每天生效；支持跨午夜",
                                    ))
                                    .child(
                                        div()
                                            .h(px(28.))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .rounded(px(4.))
                                            .bg(rgb(palette::accent()))
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::WHITE))
                                            .id("automod-save-daily")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.save_automod_daily(cx);
                                            }))
                                            .child(crate::i18n::t("保存每日")),
                                    ),
                            ),
                    )
                    // 每日时段适用星期；不选表示每天。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("每日星期"))
                            .child(weekday_chips)
                            .child(hint("不选表示每天；仅在填写每日时段后生效")),
                    )
                    // 节假日策略。
                    .child(
                        v_flex()
                            .gap_2()
                            .child(chip_label("节假日策略"))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(automod_holiday_chip(
                                        "正常",
                                        rule.holiday_mode == "normal",
                                        "normal",
                                        cx,
                                    ))
                                    .child(automod_holiday_chip(
                                        "节假日全天生效",
                                        rule.holiday_mode == "active",
                                        "active",
                                        cx,
                                    ))
                                    .child(automod_holiday_chip(
                                        "节假日停用",
                                        rule.holiday_mode == "inactive",
                                        "inactive",
                                        cx,
                                    )),
                            )
                            .child(hint("节假日日期在页面下方维护；绝对时间窗口仍优先")),
                    )
                    // 关键词 chips：每个可点 X 删除。
                    .when(rule.trigger == "keyword", |el| {
                        el.child(
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(chip_label("关键词"))
                                    .child(
                                        div()
                                            .px_2()
                                            .h(px(18.))
                                            .flex()
                                            .items_center()
                                            .rounded_full()
                                            .bg(rgb(palette::bg_rail()))
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::text_muted()))
                                            .child(format!("{keyword_count}")),
                                    ),
                            )
                            .child({
                                let mut chips = h_flex().gap_2().flex_wrap();
                                for (index, keyword) in rule.keywords.iter().enumerate() {
                                    let word = keyword.clone();
                                    chips = chips.child(
                                        h_flex()
                                            .h(px(28.))
                                            .px_2()
                                            .gap_1()
                                            .items_center()
                                            .rounded(px(6.))
                                            .bg(rgb(palette::bg_rail()))
                                            .border_1()
                                            .border_color(rgb(palette::border_default()))
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_color(rgb(palette::text_primary()))
                                                    .child(keyword.clone()),
                                            )
                                            .child(
                                                div()
                                                    .w(px(16.))
                                                    .h(px(16.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(3.))
                                                    .hover(|el| {
                                                        el.bg(rgb(palette::danger()))
                                                            .text_color(rgb(palette::WHITE))
                                                    })
                                                    .child(ico(IconName::X, Size::XSmall))
                                                    .id(format!("automod-keyword-remove-{index}"))
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            this.remove_automod_keyword(
                                                                word.clone(),
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            ),
                                    );
                                }
                                if keyword_count == 0 {
                                    chips.child(hint("还没有关键词，在下方输入添加"))
                                } else {
                                    chips
                                }
                            })
                            .child(
                                div()
                                    .rounded(px(6.))
                                    .bg(rgb(palette::bg_rail()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.automod_keyword_edit),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(hint("回车添加关键词；消息命中任一关键词即触发动作")),
                        )
                    })
                    .when(rule.trigger == "link", |el| {
                        el.child(
                            v_flex()
                                .gap_2()
                                .child(chip_label("链接规则"))
                                .child(
                                    div()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.automod_domains_edit),
                                                Size::Small,
                                            )
                                            .w_full(),
                                        ),
                                )
                                .child(
                                    div()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.automod_limit_edit),
                                                Size::Small,
                                            )
                                            .w_full(),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(hint(
                                            "域名逗号分隔；单条链接数上限 0 = 不限制",
                                        ))
                                        .child(
                                            div()
                                                .h(px(28.))
                                                .px_3()
                                                .flex()
                                                .items_center()
                                                .rounded(px(4.))
                                                .bg(rgb(palette::accent()))
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::WHITE))
                                                .id("automod-save-link")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.save_automod_config(cx);
                                                }))
                                                .child(crate::i18n::t("保存链接规则")),
                                        ),
                                ),
                        )
                    })
                    .when(rule.trigger == "mention_spam", |el| {
                        el.child(
                            v_flex()
                                .gap_2()
                                .child(chip_label("提及规则"))
                                .child(
                                    div()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.automod_limit_edit),
                                                Size::Small,
                                            )
                                            .w_full(),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(hint("单条消息达到该提及数即触发"))
                                        .child(
                                            div()
                                                .h(px(28.))
                                                .px_3()
                                                .flex()
                                                .items_center()
                                                .rounded(px(4.))
                                                .bg(rgb(palette::accent()))
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::WHITE))
                                                .id("automod-save-mention")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.save_automod_config(cx);
                                                }))
                                                .child(crate::i18n::t("保存提及规则")),
                                        ),
                                ),
                        )
                    })
                    .when(rule.trigger == "rate", |el| {
                        el.child(
                            v_flex()
                                .gap_2()
                                .child(chip_label("消息频率规则"))
                                .child(
                                    div()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.automod_limit_edit),
                                                Size::Small,
                                            )
                                            .w_full(),
                                        ),
                                )
                                .child(
                                    div()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_rail()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.automod_window_edit),
                                                Size::Small,
                                            )
                                            .w_full(),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(hint("统计该成员在服务器内的消息；时间窗按秒"))
                                        .child(
                                            div()
                                                .h(px(28.))
                                                .px_3()
                                                .flex()
                                                .items_center()
                                                .rounded(px(4.))
                                                .bg(rgb(palette::accent()))
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::WHITE))
                                                .id("automod-save-rate")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.save_automod_config(cx);
                                                }))
                                                .child(crate::i18n::t("保存频率规则")),
                                        ),
                                ),
                        )
                    })
                    // 删除规则。
                    .child(
                        h_flex()
                            .h(px(32.))
                            .px_3()
                            .gap_1()
                            .items_center()
                            .rounded(px(6.))
                            .bg(rgb(palette::bg_rail()))
                            .text_size(px(12.))
                            .text_color(rgb(palette::danger()))
                            .hover(|el| {
                                el.bg(rgb(palette::danger()))
                                    .text_color(rgb(palette::WHITE))
                            })
                            .child(ico(IconName::Trash, Size::XSmall))
                            .child(crate::i18n::t("删除规则"))
                            .id("automod-delete")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.delete_automod_rule(cx);
                            })),
                    );
            }
        }
    }

    let notice = app.automod_notice.clone().unwrap_or_else(|| {
        crate::i18n::t("新建规则并添加关键词后即可生效；变更写入审核日志。").to_string()
    });

    let mut holiday_rows = v_flex().gap_1();
    for (index, holiday) in app.automod_holidays.iter().enumerate() {
        let holiday_id = holiday.id.clone();
        holiday_rows = holiday_rows.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    div()
                        .w(px(90.))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_primary()))
                        .child(holiday.date.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_muted()))
                        .child(holiday.name.clone()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::danger()))
                        .id(format!("automod-holiday-delete-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.delete_automod_holiday(holiday_id.clone(), cx);
                        }))
                        .child(crate::i18n::t("删除")),
                ),
        );
    }
    if app.automod_holidays.is_empty() {
        holiday_rows = holiday_rows.child(hint("还没有节假日。"));
    }
    let holiday_card = card()
        .child(field_label("节假日例外"))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div().w(px(130.)).child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.automod_holiday_date_edit),
                            Size::Small,
                        )
                        .w_full(),
                    ),
                )
                .child(
                    div().flex_1().child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.automod_holiday_name_edit),
                            Size::Small,
                        )
                        .w_full(),
                    ),
                )
                .child(
                    div()
                        .h(px(26.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::WHITE))
                        .id("automod-holiday-add")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.add_automod_holiday(cx);
                        }))
                        .child(crate::i18n::t("添加")),
                ),
        )
        .child(holiday_rows);

    let server_name = app.active_server_name();
    let mut oncall_chips = h_flex().flex_wrap().gap_2();
    for (index, member) in app.members.iter().enumerate() {
        let Some(user_id) = app
            .remote
            .members
            .get(&format!("{server_name}/{}", member.name))
            .cloned()
        else {
            continue;
        };
        let selected = app.oncall_user_id.as_deref() == Some(user_id.as_str());
        oncall_chips = oncall_chips.child(
            div()
                .h(px(26.))
                .px_3()
                .flex()
                .items_center()
                .rounded_full()
                .bg(rgb(if selected {
                    palette::accent()
                } else {
                    palette::bg_rail()
                }))
                .text_size(px(11.))
                .text_color(rgb(if selected {
                    palette::WHITE
                } else {
                    palette::text_secondary()
                }))
                .id(format!("automod-oncall-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_oncall_user(user_id.clone(), cx);
                }))
                .child(member.display().to_string()),
        );
    }
    let mut grouped: std::collections::BTreeMap<String, Vec<&crate::net::dto::OncallShiftDto>> =
        std::collections::BTreeMap::new();
    for shift in &app.oncall_shifts {
        let day = shift.starts_at.get(0..10).unwrap_or("").to_string();
        grouped.entry(day).or_default().push(shift);
    }
    let mut shift_rows = v_flex().gap_1();
    for (day, shifts) in grouped {
        shift_rows = shift_rows.child(
            div()
                .pt_1()
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_secondary()))
                .child(day),
        );
        for shift in shifts {
            let shift_id = shift.id.clone();
            let index = shift.id.clone();
            let time_range = format!(
                "{} - {}",
                shift.starts_at.get(11..16).unwrap_or(""),
                shift.ends_at.get(11..16).unwrap_or("")
            );
            shift_rows = shift_rows.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(if shift.active {
                        palette::bg_mention()
                    } else {
                        palette::bg_rail()
                    }))
                    .child(
                        div()
                            .w(px(72.))
                            .text_size(px(10.))
                            .text_color(rgb(if shift.active {
                                palette::success()
                            } else {
                                palette::text_dim()
                            }))
                            .child(time_range),
                    )
                    .child(
                        div()
                            .w(px(90.))
                            .truncate()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_primary()))
                            .child(shift.user_name.clone()),
                    )
                    .when(!shift.note.is_empty(), |el| {
                        el.child(
                            div()
                                .flex_1()
                                .truncate()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(shift.note.clone()),
                        )
                    })
                    .when(shift.active, |el| {
                        el.child(
                            div()
                                .text_size(px(9.))
                                .px_1()
                                .rounded(px(3.))
                                .bg(rgb(palette::success()))
                                .text_color(rgb(palette::WHITE))
                                .child(crate::i18n::t("当前")),
                        )
                    })
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::danger()))
                            .id(format!("automod-shift-delete-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.delete_oncall_shift(shift_id.clone(), cx);
                            }))
                            .child(crate::i18n::t("删除")),
                    ),
            );
        }
    }
    if app.oncall_shifts.is_empty() {
        shift_rows = shift_rows.child(hint("未来 30 天还没有轮班安排。"));
    }
    let mut calendar_grid = h_flex().flex_wrap().gap_2();
    if let Some(calendar) = &app.oncall_calendar {
        let take = if app.oncall_view == "week" { 7 } else { 30 };
        for day in calendar.items.iter().take(take) {
            let weekday = match day.weekday {
                1 => "周一",
                2 => "周二",
                3 => "周三",
                4 => "周四",
                5 => "周五",
                6 => "周六",
                _ => "周日",
            };
            let mut cell = v_flex()
                .w(px(102.))
                .min_h(px(88.))
                .p_1()
                .gap_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(10.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(day.date.get(5..10).unwrap_or("").to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(9.))
                                .text_color(rgb(palette::text_dim()))
                                .child(weekday),
                        ),
                );
            if day.shifts.is_empty() {
                cell = cell.child(
                    div()
                        .text_size(px(9.))
                        .text_color(rgb(palette::text_dim()))
                        .child("—"),
                );
            }
            for shift in day.shifts.iter().take(3) {
                cell = cell.child(
                    v_flex()
                        .gap(px(1.))
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.))
                        .bg(rgb(if shift.active {
                            palette::bg_mention()
                        } else {
                            palette::bg_sidebar()
                        }))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(9.))
                                .text_color(rgb(if shift.active {
                                    palette::success()
                                } else {
                                    palette::text_secondary()
                                }))
                                .child(format!(
                                    "{} {}",
                                    shift.starts_at.get(11..16).unwrap_or(""),
                                    shift.user_name
                                )),
                        ),
                );
            }
            calendar_grid = calendar_grid.child(cell);
        }
    } else {
        calendar_grid = calendar_grid.child(hint("正在加载日历…"));
    }

    let mut history_rows = v_flex().gap_1();
    for (index, shift) in app.oncall_history.iter().enumerate() {
        history_rows = history_rows.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    div()
                        .w(px(86.))
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!(
                            "{} {}",
                            shift.starts_at.get(5..10).unwrap_or(""),
                            shift.starts_at.get(11..16).unwrap_or("")
                        )),
                )
                .child(
                    div()
                        .w(px(90.))
                        .truncate()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_primary()))
                        .child(shift.user_name.clone()),
                )
                .when(!shift.note.is_empty(), |el| {
                    el.child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(shift.note.clone()),
                    )
                }),
        );
        let _ = index;
    }
    if app.oncall_history.is_empty() {
        history_rows = history_rows.child(hint("还没有已结束的轮班。"));
    }

    let mut history_filters = h_flex().flex_wrap().gap_2();
    history_filters = history_filters.child(
        div()
            .h(px(22.))
            .px_2()
            .flex()
            .items_center()
            .rounded_full()
            .bg(rgb(if app.oncall_history_user.is_none() {
                palette::accent()
            } else {
                palette::bg_rail()
            }))
            .text_size(px(10.))
            .text_color(rgb(if app.oncall_history_user.is_none() {
                palette::WHITE
            } else {
                palette::text_secondary()
            }))
            .id("oncall-history-all")
            .on_click(cx.listener(|this, _, _, cx| {
                this.select_oncall_history_user(None, cx);
            }))
            .child(crate::i18n::t("全部")),
    );
    for (index, member) in app.members.iter().enumerate() {
        let Some(user_id) = app
            .remote
            .members
            .get(&format!("{server_name}/{}", member.name))
            .cloned()
        else {
            continue;
        };
        let selected = app.oncall_history_user.as_deref() == Some(user_id.as_str());
        let select_id = user_id.clone();
        history_filters = history_filters.child(
            div()
                .h(px(22.))
                .px_2()
                .flex()
                .items_center()
                .rounded_full()
                .bg(rgb(if selected {
                    palette::accent()
                } else {
                    palette::bg_rail()
                }))
                .text_size(px(10.))
                .text_color(rgb(if selected {
                    palette::WHITE
                } else {
                    palette::text_secondary()
                }))
                .id(format!("oncall-history-user-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_oncall_history_user(Some(select_id.clone()), cx);
                }))
                .child(member.display().to_string()),
        );
    }

    let oncall_card = card()
        .child(field_label("值班联系人"))
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_muted()))
                .child(if app.oncall_user_name.is_empty() {
                    crate::i18n::t("未设置；新举报将只通知有处理权限的成员").to_string()
                } else {
                    if crate::i18n::is_en() {
                        format!(
                            "Current {}: {}{}",
                            if app.oncall_source == "shift" {
                                "shift"
                            } else {
                                "fallback"
                            },
                            app.oncall_user_name,
                            if app.oncall_note.is_empty() {
                                String::new()
                            } else {
                                format!(" ({})", app.oncall_note)
                            }
                        )
                    } else {
                        format!(
                            "当前{}：{}{}",
                            if app.oncall_source == "shift" {
                                "轮班"
                            } else {
                                "兜底"
                            },
                            app.oncall_user_name,
                            if app.oncall_note.is_empty() {
                                String::new()
                            } else {
                                format!("（{}）", app.oncall_note)
                            }
                        )
                    }
                }),
        )
        .child(oncall_chips)
        .child(
            div()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.oncall_note_edit), Size::Small)
                        .w_full(),
                ),
        )
        .child(
            h_flex().justify_between().items_center().child(
                hint("点击成员选择/取消；备注同时用于兜底与轮班"),
            ).child(
                div()
                    .h(px(26.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::accent()))
                    .text_size(px(11.))
                    .text_color(rgb(palette::WHITE))
                    .id("automod-oncall-save")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.save_oncall(cx);
                    }))
                    .child(crate::i18n::t("保存兜底值班")),
            ),
        )
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(item_section_label("轮班安排"))
                .child(
                    h_flex()
                        .gap_1()
                        .child(oncall_view_chip(
                            "列表",
                            "list",
                            app.oncall_view == "list",
                            cx,
                        ))
                        .child(oncall_view_chip(
                            "周",
                            "week",
                            app.oncall_view == "week",
                            cx,
                        ))
                        .child(oncall_view_chip(
                            "月",
                            "month",
                            app.oncall_view == "month",
                            cx,
                        ))
                        .child(oncall_view_chip(
                            "历史",
                            "history",
                            app.oncall_view == "history",
                            cx,
                        )),
                ),
        )
        .when(app.oncall_view == "list", |el| el.child(shift_rows))
        .when(
            app.oncall_view == "week" || app.oncall_view == "month",
            |el| el.child(calendar_grid),
        )
        .when(app.oncall_view == "history", |el| {
            el.child(history_filters).child(history_rows).when(
                app.oncall_history_has_more,
                |el| {
                    el.child(
                        h_flex().justify_end().child(
                            div()
                                .h(px(24.))
                                .px_2()
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("oncall-history-more")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.refresh_oncall_history(false, cx);
                                }))
                                .child(crate::i18n::t("加载更多")),
                        ),
                    )
                },
            )
        })
        .child(
            h_flex()
                .gap_2()
                .justify_end()
                .child(
                    div()
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("oncall-export")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_oncall(cx);
                        }))
                        .child(crate::i18n::t("导出 JSON")),
                )
                .child(
                    div()
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("oncall-export-csv")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_oncall_csv(cx);
                        }))
                        .child(crate::i18n::t("导出 CSV")),
                )
                .child(
                    div()
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("oncall-feed-create")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.create_oncall_feed(cx);
                        }))
                        .child(crate::i18n::t("生成订阅链接")),
                )
                .child(
                    div()
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::danger()))
                        .id("oncall-feed-revoke")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.revoke_oncall_feed(cx);
                        }))
                        .child(crate::i18n::t("撤销订阅")),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div().flex_1().child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.oncall_shift_start_edit),
                            Size::Small,
                        )
                        .w_full(),
                    ),
                )
                .child(
                    div().flex_1().child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.oncall_shift_end_edit),
                            Size::Small,
                        )
                        .w_full(),
                    ),
                )
                .child(
                    div()
                        .h(px(26.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::WHITE))
                        .id("automod-shift-add")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.add_oncall_shift(cx);
                        }))
                        .child(crate::i18n::t("添加轮班")),
                ),
        );

    let mut stats_card = card().child(
        h_flex()
            .justify_between()
            .items_center()
            .child(field_label("值班时长"))
            .child(
                h_flex()
                    .gap_1()
                    .child(oncall_stats_chip("7 天", 7, app.oncall_stats_days, cx))
                    .child(oncall_stats_chip("30 天", 30, app.oncall_stats_days, cx))
                    .child(oncall_stats_chip("90 天", 90, app.oncall_stats_days, cx)),
            ),
    );
    if let Some(health) = &app.oncall_health {
        stats_card = stats_card.child(
            h_flex()
                .gap_3()
                .items_center()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(if health.coverage_percent >= 99.0 {
                            palette::success()
                        } else if health.coverage_percent >= 80.0 {
                            palette::accent()
                        } else {
                            palette::danger()
                        }))
                        .child(if crate::i18n::is_en() {
                        format!("Coverage {:.0}%", health.coverage_percent)
                    } else {
                        format!("覆盖率 {:.0}%", health.coverage_percent)
                    }),
                )
                .when(health.uncovered_minutes > 0, |el| {
                    el.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::danger()))
                            .child(if crate::i18n::is_en() {
                                format!("Gap {}", duration_label(health.uncovered_minutes))
                            } else {
                                format!("空档 {}", duration_label(health.uncovered_minutes))
                            }),
                    )
                }),
        );
        for warning in &health.warnings {
            stats_card = stats_card.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(if warning.kind == "overload" {
                        palette::bg_mention()
                    } else {
                        palette::bg_rail()
                    }))
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(if warning.kind == "gap" {
                                palette::danger()
                            } else {
                                palette::text_secondary()
                            }))
                            .child(match warning.kind.as_str() {
                                "gap" => "空档",
                                "overload" => "负载",
                                "long_shift" => "长班",
                                _ => "提示",
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(warning.message.clone()),
                    ),
            );
        }
    }
    if let Some(stats) = &app.oncall_stats {
        stats_card = stats_card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_muted()))
                .child(if crate::i18n::is_en() {
                    format!(
                        "Total on-call {} · {} shifts",
                        duration_label(stats.total_minutes),
                        stats.items.iter().map(|item| item.shift_count).sum::<u32>()
                    )
                } else {
                    format!(
                        "窗口内总值班 {}，共 {} 个班次",
                        duration_label(stats.total_minutes),
                        stats.items.iter().map(|item| item.shift_count).sum::<u32>()
                    )
                }),
        );
        let max_minutes = stats
            .items
            .iter()
            .map(|item| item.minutes)
            .max()
            .unwrap_or(0)
            .max(1);
        let mut rows = v_flex().gap_1();
        for item in &stats.items {
            let ratio = item.minutes as f32 / max_minutes as f32;
            rows = rows.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(90.))
                            .truncate()
                            .text_size(px(10.))
                            .text_color(rgb(if item.current {
                                palette::success()
                            } else {
                                palette::text_primary()
                            }))
                            .child(if item.current {
                                if crate::i18n::is_en() {
                                    format!("{} (current)", item.user_name)
                                } else {
                                    format!("{}（当前）", item.user_name)
                                }
                            } else {
                                item.user_name.clone()
                            }),
                    )
                    .child(
                        div()
                            .w(px(200.))
                            .h(px(8.))
                            .rounded_full()
                            .bg(rgb(palette::bg_rail()))
                            .child(
                                div()
                                    .w(px(2.0 + 198.0 * ratio))
                                    .h(px(8.))
                                    .rounded_full()
                                    .bg(rgb(if item.current {
                                        palette::success()
                                    } else {
                                        palette::accent()
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(duration_label(item.minutes)),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(if crate::i18n::is_en() {
                                format!("{} shifts", item.shift_count)
                            } else {
                                format!("{} 个班次", item.shift_count)
                            }),
                    ),
            );
        }
        if stats.items.is_empty() {
            rows = rows.child(hint("窗口内没有值班记录。"));
        }
        stats_card = stats_card.child(rows);
        if let Some(trend) = &app.oncall_trend {
            let max_minutes = trend
                .items
                .iter()
                .map(|item| item.minutes)
                .max()
                .unwrap_or(0)
                .max(1);
            let mut bars = h_flex().items_end().gap(px(1.)).h(px(40.));
            for day in &trend.items {
                let ratio = day.minutes as f32 / max_minutes as f32;
                bars = bars.child(
                    div()
                        .w(px(5.))
                        .h(px(2.0 + 36.0 * ratio))
                        .rounded(px(1.))
                        .bg(rgb(if day.minutes == 0 {
                            palette::bg_rail()
                        } else {
                            palette::accent()
                        })),
                );
            }
            stats_card = stats_card.child(
                v_flex()
                    .gap_1()
                    .pt_1()
                    .child(
                        h_flex()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_muted()))
                                    .child(crate::i18n::t("每日趋势")),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(format!(
                                        "{} → {}",
                                        trend
                                            .items
                                            .first()
                                            .map(|item| item.date.clone())
                                            .unwrap_or_default(),
                                        trend
                                            .items
                                            .last()
                                            .map(|item| item.date.clone())
                                            .unwrap_or_default()
                                    )),
                            ),
                    )
                    .child(bars),
            );
        }
    } else {
        stats_card = stats_card.child(hint("正在加载统计数据…"));
    }

    shell(
        "自动审核",
        "支持关键词、链接过滤/链接刷屏与提及刷屏；命中后拦截或提醒消息。",
    )
    .child(
        div()
            .text_size(px(11.))
            .text_color(rgb(palette::text_dim()))
            .child(notice),
    )
    .child(
        h_flex()
            .gap_2()
            .child(
                div()
                    .h(px(26.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .id("automod-export")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.export_automod_rules(cx);
                    }))
                    .child(crate::i18n::t("导出到剪贴板")),
            )
            .child(
                div()
                    .h(px(26.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .id("automod-import")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.import_automod_rules(cx);
                    }))
                    .child(crate::i18n::t("从剪贴板导入")),
            ),
    )
    .child(
        h_flex()
            .w_full()
            .gap_4()
            .items_start()
            .child(left)
            .child(div().flex_1().min_w_0().child(detail)),
    )
    .child(
        h_flex()
            .w_full()
            .gap_3()
            .items_start()
            .child(holiday_card)
            .child(oncall_card),
    )
    .child(stats_card)
    .when(app.automod_admin_notice.is_some(), |el| {
        el.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_secondary()))
                .child(app.automod_admin_notice.clone().unwrap_or_default()),
        )
    })
}

/// 动作二选一按钮。
fn integrations(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let server = app.active_server_name();
    let bots = app.bots_by_server.get(&server).cloned().unwrap_or_default();
    let webhooks = app.webhooks_by_server.get(&server).cloned().unwrap_or_default();
    let text_channels: Vec<String> = app
        .servers
        .get(app.active_server)
        .map(|server| {
            server
                .categories
                .iter()
                .flat_map(|category| category.channels.iter())
                .filter(|channel| channel.kind == crate::data::ChannelKind::Text)
                .map(|channel| channel.name.clone())
                .collect()
        })
        .unwrap_or_default();

    let mut page = shell(
        "机器人 / Webhook",
        "Bot 用 `Authorization: Bot <token>` 调用接口；Webhook 用生成的 URL 直接投递消息。",
    );

    if let Some(note) = &app.integrations_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(note.clone()),
        );
    }

    // ---- Bot ----
    let mut bot_card = card()
        .child(field_label("机器人"))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div().w(px(240.)).child(
                        <Input as Sizable>::with_size(Input::new(&app.bot_name_edit), Size::Small)
                            .w_full(),
                    ),
                )
                .child(command_action(
                    "创建机器人",
                    "server-bot-create".to_string(),
                    false,
                    Box::new(|this, window, cx| this.create_bot(window, cx)),
                    cx,
                )),
        );

    if let Some((name, token)) = &app.bot_secret {
        let value = token.clone();
        bot_card = bot_card.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(palette::success()))
                                .child(if crate::i18n::is_en() {
                                format!("{name} token (shown once)")
                            } else {
                                format!("{name} 的 token（只显示一次）")
                            }),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(token.clone()),
                        ),
                )
                .child(command_action(
                    "复制",
                    "server-bot-copy".to_string(),
                    false,
                    Box::new(move |this, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                        this.integrations_notice = Some("token 已复制".into());
                        cx.notify();
                    }),
                    cx,
                )),
        );
    }

    let bot_query = app.bot_list_search.read(cx).value().trim().to_lowercase();
    let visible_bots: Vec<(usize, &crate::net::dto::BotDto)> = bots
        .iter()
        .enumerate()
        .filter(|(_, bot)| crate::app::integration_name_matches(&bot.name, &bot_query))
        .collect();
    let no_bot_match = !bots.is_empty() && visible_bots.is_empty();
    bot_card = bot_card.child(
        <Input as Sizable>::with_size(Input::new(&app.bot_list_search), Size::Small).w_full(),
    );
    if bots.is_empty() {
        bot_card = bot_card.child(hint("还没有机器人。"));
    } else if no_bot_match {
        bot_card = bot_card.child(hint("没有匹配的机器人。"));
    }
    for (index, bot) in visible_bots {
        let bot_id = bot.id.clone();
        let activity = if bot.message_count == 0 || bot.last_active_at.is_empty() {
            crate::i18n::t("尚未发消息").to_string()
        } else {
            if crate::i18n::is_en() {
                format!(
                    "Sent {} · latest {}",
                    bot.message_count,
                    crate::net::hydrate::short_time(&bot.last_active_at)
                )
            } else {
                format!(
                    "已发 {} 条 · 最近 {}",
                    bot.message_count,
                    crate::net::hydrate::short_time(&bot.last_active_at)
                )
            }
        };
        bot_card = bot_card.child(
            h_flex()
                .gap_3()
                .items_center()
                .px_2()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0()
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(format!("{}#{}", bot.name, bot.tag)),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(activity),
                        )
                        .when(!bot.last_active_preview.is_empty(), |el| {
                            el.child(
                                div()
                                    .truncate()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_muted()))
                                    .child(if crate::i18n::is_en() {
                                    format!("Latest: {}", bot.last_active_preview)
                                } else {
                                    format!("最近：{}", bot.last_active_preview)
                                }),
                            )
                        }),
                )
                .child(command_action(
                    "撤销",
                    format!("server-bot-revoke-{index}"),
                    true,
                    Box::new(move |this, _, cx| this.revoke_bot(bot_id.clone(), cx)),
                    cx,
                )),
        );
    }

    // ---- Webhook ----
    let mut webhook_card = card().child(field_label("Webhook"));
    let mut chips = h_flex().gap_1().flex_wrap();
    for (index, channel) in text_channels.iter().enumerate() {
        let selected = app.webhook_channel.as_deref() == Some(channel.as_str());
        let name = channel.clone();
        chips = chips.child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .text_size(px(11.))
                .bg(rgb(if selected {
                    palette::accent()
                } else {
                    palette::bg_rail()
                }))
                .text_color(if selected {
                    rgb(palette::WHITE)
                } else {
                    rgb(palette::text_secondary())
                })
                .child(format!("# {name}"))
                .id(format!("webhook-channel-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_webhook_channel(name.clone(), cx)
                })),
        );
    }
    webhook_card = webhook_card
        .child(chips)
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div().w(px(240.)).child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.webhook_name_edit),
                            Size::Small,
                        )
                        .w_full(),
                    ),
                )
                .child(command_action(
                    "创建 Webhook",
                    "server-webhook-create".to_string(),
                    false,
                    Box::new(|this, window, cx| this.create_webhook(window, cx)),
                    cx,
                )),
        );

    if let Some((name, url)) = &app.webhook_secret {
        let value = url.clone();
        webhook_card = webhook_card.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(palette::success()))
                                .child(if crate::i18n::is_en() {
                                format!("{name} URL (shown once)")
                            } else {
                                format!("{name} 的 URL（只显示一次）")
                            }),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(url.clone()),
                        ),
                )
                .child(command_action(
                    "复制",
                    "server-webhook-copy".to_string(),
                    false,
                    Box::new(move |this, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                        this.integrations_notice = Some("Webhook URL 已复制".into());
                        cx.notify();
                    }),
                    cx,
                )),
        );
    }

    let webhook_query = app
        .webhook_list_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_webhooks: Vec<(usize, &crate::net::dto::WebhookDto)> = webhooks
        .iter()
        .enumerate()
        .filter(|(_, hook)| crate::app::integration_name_matches(&hook.name, &webhook_query))
        .collect();
    let no_webhook_match = !webhooks.is_empty() && visible_webhooks.is_empty();
    webhook_card = webhook_card.child(
        <Input as Sizable>::with_size(Input::new(&app.webhook_list_search), Size::Small)
            .w_full(),
    );
    if webhooks.is_empty() {
        webhook_card = webhook_card.child(hint("还没有 Webhook。"));
    } else if no_webhook_match {
        webhook_card = webhook_card.child(hint("没有匹配的 Webhook。"));
    }
    for (index, hook) in visible_webhooks {
        let hook_id = hook.id.clone();
        let channel_name = app
            .remote
            .channels
            .iter()
            .find(|(_, id)| id.as_str() == hook.channel_id)
            .and_then(|(key, _)| key.split_once('/').map(|(_, name)| name.to_string()))
            .unwrap_or_else(|| crate::i18n::t("未知频道").to_string());
        let delivery = if hook.delivery_count == 0 || hook.last_delivery_at.is_empty() {
            crate::i18n::t("尚未投递").to_string()
        } else {
            if crate::i18n::is_en() {
                format!(
                    "Delivered {} · latest {}",
                    hook.delivery_count,
                    crate::net::hydrate::short_time(&hook.last_delivery_at)
                )
            } else {
                format!(
                    "已投递 {} 条 · 最近 {}",
                    hook.delivery_count,
                    crate::net::hydrate::short_time(&hook.last_delivery_at)
                )
            }
        };
        webhook_card = webhook_card.child(
            h_flex()
                .gap_3()
                .items_center()
                .px_2()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    v_flex()
                        .flex_1()
                        .gap_0()
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(format!("{} → #{}", hook.name, channel_name)),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(delivery),
                        )
                        .when(!hook.recent_deliveries.is_empty(), |el| {
                            let mut list = v_flex()
                                .mt_1()
                                .gap_0()
                                .child(
                                    div()
                                        .text_size(px(9.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t("最近投递")),
                                );
                            for delivery in &hook.recent_deliveries {
                                list = list.child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_size(px(10.))
                                                .text_color(rgb(palette::text_dim()))
                                                .child(
                                                    crate::net::hydrate::short_time(
                                                        &delivery.created_at,
                                                    )
                                                    .to_string(),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(px(10.))
                                                .text_color(rgb(palette::text_muted()))
                                                .child(delivery.content.clone()),
                                        ),
                                );
                            }
                            el.child(list)
                        }),
                )
                .child(command_action(
                    "测试",
                    format!("server-webhook-test-{index}"),
                    false,
                    Box::new({
                        let hook_id = hook_id.clone();
                        move |this, _, cx| this.test_webhook(hook_id.clone(), cx)
                    }),
                    cx,
                ))
                .child(command_action(
                    "撤销",
                    format!("server-webhook-revoke-{index}"),
                    true,
                    Box::new(move |this, _, cx| this.revoke_webhook(hook_id.clone(), cx)),
                    cx,
                )),
        );
    }

    let mut apps_card = card().child(field_label("应用目录"));
    let mut toolbar = h_flex().gap_2().items_center().flex_wrap().child(
        div().w(px(220.)).child(
            <Input as Sizable>::with_size(Input::new(&app.bot_app_search), Size::Small).w_full(),
        ),
    );
    for (key, label) in [
        ("all", "全部"),
        ("utility", "工具"),
        ("moderation", "管理"),
        ("game", "游戏"),
        ("music", "音乐"),
        ("fun", "娱乐"),
        ("other", "其他"),
    ] {
        toolbar = toolbar.child(filter_chip(
            label,
            app.bot_app_category == key,
            format!("bot-app-category-{key}"),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_bot_app_category(key, cx);
            }),
            cx,
        ));
    }
    apps_card = apps_card.child(toolbar);

    let query = app.bot_app_search.read(cx).value().trim().to_lowercase();
    let visible: Vec<&crate::net::dto::BotAppDto> = app
        .bot_apps
        .iter()
        .filter(|item| {
            (app.bot_app_category == "all" || item.category == app.bot_app_category)
                && (query.is_empty()
                    || item.name.to_lowercase().contains(&query)
                    || item.description.to_lowercase().contains(&query))
        })
        .collect();
    if visible.is_empty() {
        apps_card = apps_card.child(hint(if app.bot_apps.is_empty() {
            "还没有公开应用。开发者可在「用户设置 → 开发者」创建并送审。"
        } else {
            "没有符合搜索条件的应用。"
        }));
    }
    let server_id = app
        .remote
        .servers
        .get(&app.active_server_name())
        .cloned()
        .unwrap_or_default();
    for (index, item) in visible.into_iter().enumerate() {
        let app_id = item.id.clone();
        let installed = app
            .installed_bot_apps
            .contains(&format!("{server_id}/{app_id}"));
        apps_card = apps_card.child(
            h_flex()
                .gap_3()
                .items_center()
                .px_2()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    div()
                        .w(px(32.))
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .bg(rgb(item.icon_color))
                        .text_size(px(13.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::WHITE))
                        .child(item.name.chars().next().unwrap_or('?').to_string()),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0()
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(item.name.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(format!(
                                    "{} · ★ {:.1}（{}）· {}",
                                    item.owner_name,
                                    item.rating_average,
                                    item.rating_count,
                                    item.description
                                )),
                        )
                        .when(!item.permissions.is_empty(), |el| {
                            el.child(
                                div()
                                    .truncate()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::accent()))
                                    .child({
                                        let permissions = item
                                            .permissions
                                            .iter()
                                            .map(|permission| app_permission_label(permission))
                                            .collect::<Vec<_>>()
                                            .join("、");
                                        if crate::i18n::is_en() {
                                            format!("Permissions: {permissions}")
                                        } else {
                                            format!("权限：{permissions}")
                                        }
                                    }),
                            )
                        }),
                )
                .when(installed, |el| {
                    let mut stars = h_flex().gap_0p5().items_center().child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("评分")),
                    );
                    for score in 1..=5u32 {
                        let rate_id = app_id.clone();
                        stars = stars.child(
                            div()
                                .text_size(px(15.))
                                .text_color(rgb(palette::accent()))
                                .id(format!("app-rate-{index}-{score}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.rate_bot_app(rate_id.clone(), score, cx);
                                }))
                                .child("★"),
                        );
                    }
                    el.child(stars)
                })
                .child(
                    div()
                        .px_2()
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(if installed {
                            rgb(palette::bg_rail())
                        } else {
                            rgb(palette::accent())
                        })
                        .text_size(px(10.))
                        .text_color(if installed {
                            rgb(palette::text_dim())
                        } else {
                            rgb(palette::WHITE)
                        })
                        .id(format!("server-app-install-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !installed {
                                this.install_bot_app(app_id.clone(), cx);
                            }
                        }))
                        .child(if installed { "已安装" } else { "安装" }),
                ),
        );
    }

    page.child(bot_card).child(webhook_card).child(apps_card)
}

fn commands(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let server = app.active_server_name();
    let rows = app.commands_by_server.get(&server).cloned().unwrap_or_default();

    let mut page = shell(
        "斜杠命令",
        "自定义命令需要 MANAGE_SERVER；内置 /help 与 /shrug 对所有服务器可用。",
    );

    if let Some(note) = &app.commands_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(note.clone()),
        );
    }

    // 统计范围只影响用量数字，不影响命令本身。
    let mut range_row = h_flex().gap_1().flex_wrap().items_center().child(
        div()
            .text_size(px(11.))
            .text_color(rgb(palette::text_dim()))
            .child(crate::i18n::t("统计范围")),
    );
    for range in CommandUsageRange::ALL {
        range_row = range_row.child(filter_chip(
            range.label(),
            app.command_usage_range == range,
            format!("command-range-{}", range.label()),
            Box::new(move |this, _, cx| {
                this.set_command_usage_range(range, cx);
            }),
            cx,
        ));
    }
    page = page.child(range_row);

    let form = card()
        .child(field_label("新建命令"))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(190.))
                        .min_w_0()
                        .child(
                            <Input as Sizable>::with_size(
                                Input::new(&app.command_name_edit),
                                Size::Small,
                            )
                            .w_full(),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            <Input as Sizable>::with_size(
                                Input::new(&app.command_response_edit),
                                Size::Small,
                            )
                            .w_full(),
                        ),
                )
                .child(command_action(
                    "创建",
                    "server-command-create".to_string(),
                    false,
                    Box::new(|this, window, cx| this.create_server_command(window, cx)),
                    cx,
                )),
        )
        .child(hint("回复模板可用 {args} 插入参数，例如：开始部署 {args}"));

    let command_query = app.command_search.read(cx).value().trim().to_lowercase();
    let visible_commands: Vec<(usize, &crate::net::dto::SlashCommandDto)> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            crate::app::server_command_matches(
                &row.name,
                &row.description,
                &row.response,
                &command_query,
            )
        })
        .collect();
    let mut list = card()
        .child(field_label("现有命令"))
        .child(
            <Input as Sizable>::with_size(Input::new(&app.command_search), Size::Small).w_full(),
        );
    if rows.is_empty() {
        list = list.child(hint("还没有命令，或正在加载…"));
    } else if visible_commands.is_empty() {
        list = list.child(hint("没有匹配的命令"));
    }
    for (index, row) in visible_commands {
        let kind_label = if row.kind == "builtin" { "内置" } else { "自定义" };
        let detail = if !row.description.is_empty() {
            row.description.clone()
        } else if !row.response.is_empty() {
            row.response.clone()
        } else {
            "—".to_string()
        };
        let mut line = h_flex()
            .gap_3()
            .items_center()
            .px_2()
            .py_2()
            .rounded(px(6.))
            .bg(rgb(palette::bg_rail()))
            .child(
                div()
                    .w(px(150.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::text_primary()))
                    .child(format!("/{}", row.name)),
            )
            .child(
                div()
                    .w(px(48.))
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(kind_label),
            )
            .child(
                v_flex()
                    .w(px(120.))
                    .gap_0()
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(if row.kind == "builtin" {
                                crate::i18n::t("内置命令").to_string()
                            } else {
                                if crate::i18n::is_en() {
                                format!("Called {} times", row.use_count)
                            } else {
                                format!("已调用 {} 次", row.use_count)
                            }
                            }),
                    )
                    .when(!row.last_used_at.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_muted()))
                                .child(if crate::i18n::is_en() {
                                    format!(
                                        "Recent {}",
                                        crate::net::hydrate::short_time(&row.last_used_at)
                                    )
                                } else {
                                    format!(
                                        "最近 {}",
                                        crate::net::hydrate::short_time(&row.last_used_at)
                                    )
                                }),
                        )
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(detail),
            );
        if row.kind != "builtin" {
            let command_id = row.id.clone();
            line = line.child(command_action(
                "删除",
                format!("server-command-delete-{index}"),
                true,
                Box::new(move |this, _, cx| this.delete_server_command(command_id.clone(), cx)),
                cx,
            ));
        }
        let user_text = row
            .usage_users
            .iter()
            .map(|item| format!("{} {}", item.name, item.count))
            .collect::<Vec<_>>()
            .join(" · ");
        let channel_text = row
            .usage_channels
            .iter()
            .map(|item| format!("#{} {}", item.name, item.count))
            .collect::<Vec<_>>()
            .join(" · ");
        let mut entry = v_flex().gap_0().child(line);
        if !user_text.is_empty() || !channel_text.is_empty() {
            let mut usage_row = h_flex()
                .px_2()
                .pb_2()
                .gap_3()
                .flex_wrap()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()));
            if !user_text.is_empty() {
                usage_row = usage_row.child(if crate::i18n::is_en() {
                    format!("User: {user_text}")
                } else {
                    format!("用户：{user_text}")
                });
            }
            if !channel_text.is_empty() {
                usage_row = usage_row.child(if crate::i18n::is_en() {
                    format!("Channel: {channel_text}")
                } else {
                    format!("频道：{channel_text}")
                });
            }
            entry = entry.child(usage_row);
        }
        if !row.usage_trend.is_empty() {
            entry = entry.child(command_trend_row(&row.usage_trend, row.trend_days));
        }
        list = list.child(entry);
    }

    page.child(form).child(list)
}

/// 命令用量趋势：最多 30 根小柱子，高度按峰值归一。
fn command_trend_row(
    trend: &[crate::net::dto::CommandTrendPoint],
    days: u32,
) -> Div {
    let max = trend.iter().map(|point| point.count).max().unwrap_or(0);
    let mut bars = h_flex().gap(px(1.)).items_end().h(px(18.));
    for point in trend {
        let height = if max == 0 {
            2.0
        } else {
            2.0 + point.count as f32 / max as f32 * 16.0
        };
        bars = bars.child(
            div()
                .w(px(3.))
                .h(px(height))
                .rounded(px(1.))
                .bg(if point.count > 0 {
                    rgb(palette::accent())
                } else {
                    rgb(palette::bg_divider())
                }),
        );
    }
    h_flex()
        .px_2()
        .pb_2()
        .gap_2()
        .items_center()
        .child(
            div()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(if crate::i18n::is_en() {
                    format!("Last {days} days trend")
                } else {
                    format!("近 {days} 天趋势")
                }),
        )
        .child(bars)
        .child(
            div()
                .text_size(px(9.))
                .text_color(rgb(palette::text_muted()))
                .child(if max == 0 {
                    crate::i18n::t("暂无调用").to_string()
                } else {
                    if crate::i18n::is_en() {
                    format!("Peak {max}")
                } else {
                    format!("峰值 {max}")
                }
                }),
        )
}

/// 小型动作按钮（创建 / 删除）。
fn command_action(
    label: &'static str,
    id: String,
    danger: bool,
    handler: Box<dyn Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>)>,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    div()
        .px_3()
        .h(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(rgb(if danger {
            palette::danger()
        } else {
            palette::accent()
        }))
        .text_color(rgb(palette::WHITE))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|el| el.opacity(0.85))
        .child(crate::i18n::t(label))
        .id(id)
        .on_click(cx.listener(move |this, _, window, cx| handler(this, window, cx)))
}

fn action_button(
    title: &'static str,
    desc: &'static str,
    active: bool,
    id: &'static str,
    action: AutoModAction,
    cx: &mut Context<DiscordApp>,
) -> Stateful<Div> {
    div()
        .flex_1()
        .px_3()
        .py_2()
        .gap(px(2.))
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(if active {
            palette::accent()
        } else {
            palette::border_default()
        }))
        .bg(rgb(if active {
            palette::bg_channel_selected()
        } else {
            palette::bg_sidebar()
        }))
        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(palette::text_primary()))
                .child(title),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_muted()))
                .child(desc),
        )
        .id(id)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_automod_action(action, cx);
        }))
}

// ---------------------------------------------------------------------------
// 表情
// ---------------------------------------------------------------------------

fn templates(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell(
        "服务器模板",
        "把当前分类与频道结构保存成可分享模板；使用模板码可快速复制一套结构。需要 MANAGE_SERVER。",
    )
    .child(
        card()
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::text_primary()))
                    .child(crate::i18n::t("保存当前结构")),
            )
            .child(field_label("模板名称"))
            .child(
                div()
                    .w_full()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_composer()))
                    .child(<Input as Sizable>::with_size(
                        Input::new(&app.template_name_input),
                        Size::Small,
                    )
                    .w_full()),
            )
            .child(field_label("模板说明"))
            .child(
                div()
                    .w_full()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_composer()))
                    .child(<Input as Sizable>::with_size(
                        Input::new(&app.template_desc_input),
                        Size::Small,
                    )
                    .w_full()),
            )
            .child(
                h_flex().w_full().justify_end().child(command_action(
                    "保存为模板",
                    "template-save".to_string(),
                    false,
                    Box::new(|this, _, cx| this.save_server_template(cx)),
                    cx,
                )),
            )
            .child(hint(
                "模板只包含分类与频道，不含成员、消息与角色权限。",
            )),
    );

    if let Some(notice) = app.template_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(crate::i18n::t(notice)),
        );
    }

    let template_query = app.template_search.read(cx).value().trim().to_lowercase();
    let visible_templates: Vec<(usize, &crate::data::SavedServerTemplate)> = app
        .server_templates
        .iter()
        .enumerate()
        .filter(|(_, template)| {
            crate::app::server_template_matches(
                &template.name,
                &template.description,
                &template.code,
                &template_query,
            )
        })
        .collect();
    let mut rows = v_flex().gap_1();
    if app.server_templates.is_empty() {
        rows = rows.child(hint("还没有保存的模板。"));
    } else if visible_templates.is_empty() {
        rows = rows.child(hint("没有匹配的模板。"));
    }
    for (index, template) in visible_templates {
        let code = template.code.clone();
        let delete_id = template.id.clone();
        rows = rows.child(
            h_flex()
                .w_full()
                .px_2()
                .py(px(8.))
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(template.name.clone()),
                        )
                        .when(!template.description.is_empty(), |el| {
                            el.child(
                                div()
                                    .truncate()
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(template.description.clone()),
                            )
                        })
                        .child({
                            let stat = app
                                .template_stats
                                .iter()
                                .find(|stat| stat.id == template.id);
                            let text = match stat {
                                Some(stat) => {
                                    if let Some(last) = &stat.last_used_at {
                                        if crate::i18n::is_en() {
                                            format!(
                                                "{} in last 30d · last {}",
                                                stat.uses_30d,
                                                last.get(0..16).unwrap_or(last)
                                            )
                                        } else {
                                            format!(
                                                "近 30 天 {} 次 · 最近 {}",
                                                stat.uses_30d,
                                                last.get(0..16).unwrap_or(last)
                                            )
                                        }
                                    } else if crate::i18n::is_en() {
                                        format!("{} in last 30d", stat.uses_30d)
                                    } else {
                                        format!("近 30 天 {} 次", stat.uses_30d)
                                    }
                                }
                                None => crate::i18n::t("暂无使用记录").to_string(),
                            };
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(text)
                        })
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(format!(
                                    "{} · {} · {} {} · {} {}",
                                    template.code,
                                    if crate::i18n::is_en() {
                                        format!("{} uses", template.usage_count)
                                    } else {
                                        format!("使用 {} 次", template.usage_count)
                                    },
                                    template.categories,
                                    crate::i18n::t("个分类"),
                                    template.channels,
                                    crate::i18n::t("个频道"),
                                )),
                        ),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .text_size(px(11.))
                        .text_color(rgb(palette::accent()))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .id(format!("template-copy-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_template_code(code.clone(), cx);
                        }))
                        .child(crate::i18n::t("复制模板码")),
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
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .id(format!("template-delete-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.delete_server_template(delete_id.clone(), cx);
                        }))
                        .child(crate::i18n::t("删除")),
                ),
        );
    }
    page.child(
        card()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(if crate::i18n::is_en() {
                                format!("Saved templates ({})", app.server_templates.len())
                            } else {
                                format!("已保存模板 ({})", app.server_templates.len())
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_muted()))
                            .child(if crate::i18n::is_en() {
                                format!(
                                    "{} uses total · {} in last 30d",
                                    app.template_stats_total, app.template_stats_recent
                                )
                            } else {
                                format!(
                                    "总使用 {} 次 · 近 30 天 {} 次",
                                    app.template_stats_total, app.template_stats_recent
                                )
                            }),
                    )
                    .when(app.template_stats_total > 0, |el| {
                        let top: Vec<String> = app
                            .template_stats_top_users
                            .iter()
                            .take(3)
                            .map(|user| format!("{} {}", user.name, user.count))
                            .collect();
                        el.child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(if crate::i18n::is_en() {
                                    format!(
                                        "Created {} · Applied {} · Top: {}",
                                        app.template_stats_create,
                                        app.template_stats_apply,
                                        top.join(", ")
                                    )
                                } else {
                                    format!(
                                        "创建 {} 次 · 应用 {} 次 · 常用：{}",
                                        app.template_stats_create,
                                        app.template_stats_apply,
                                        top.join("、")
                                    )
                                }),
                        )
                    })
                    .when(
                        app.template_stats_total > 0 && !app.template_stats_daily.is_empty(),
                        |el| {
                            let max = app
                                .template_stats_daily
                                .iter()
                                .map(|day| day.count)
                                .max()
                                .unwrap_or(0)
                                .max(1) as f32;
                            let mut bars = h_flex().items_end().gap(px(2.)).h(px(24.));
                            for day in &app.template_stats_daily {
                                let height = 2.0 + 20.0 * (day.count as f32 / max);
                                bars = bars.child(
                                    div()
                                        .w(px(6.))
                                        .h(px(height))
                                        .rounded(px(1.))
                                        .bg(rgb(if day.count > 0 {
                                            palette::accent()
                                        } else {
                                            palette::bg_divider()
                                        })),
                                );
                            }
                            let first = app
                                .template_stats_daily
                                .first()
                                .map(|day| day.date.get(5..).unwrap_or(&day.date))
                                .unwrap_or("");
                            let last = app
                                .template_stats_daily
                                .last()
                                .map(|day| day.date.get(5..).unwrap_or(&day.date))
                                .unwrap_or("");
                            let label = if crate::i18n::is_en() {
                                format!("Last 14 days · {first} – {last}")
                            } else {
                                format!("近 14 天 · {first} – {last}")
                            };
                            el.child(
                                v_flex()
                                    .gap(px(2.))
                                    .child(bars)
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(label),
                                    ),
                            )
                        },
                    ),
            )
            .child(
                <Input as Sizable>::with_size(Input::new(&app.template_search), Size::Small)
                    .w_full(),
            )
            .child(rows),
    )
}

fn join_requests(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell(
        "加入申请",
        "通过发现页申请加入的成员；通过后自动成为成员并发送欢迎。需要 MANAGE_SERVER。",
    );
    if let Some(notice) = app.join_requests_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::accent()))
                .child(crate::i18n::t(notice)),
        );
    }
    if let Some(info) = &app.join_requests_info {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::accent()))
                .child(info.clone()),
        );
    }
    let mut statuses = h_flex().w_full().gap_2();
    for (value, label) in [
        ("pending", "待处理"),
        ("approved", "已通过"),
        ("rejected", "已拒绝"),
    ] {
        statuses = statuses.child(filter_chip(
            crate::i18n::t(label),
            app.join_requests_status == value,
            format!("join-requests-status-{value}"),
            Box::new(move |this, _, cx| this.set_join_requests_status(value, cx)),
            cx,
        ));
    }
    page = page.child(statuses.child(
        <Input as Sizable>::with_size(Input::new(&app.join_requests_search), Size::Small)
            .w(px(220.)),
    ));
    if app.join_requests_loading {
        page = page.child(card().child(hint("正在加载加入申请…")));
        return page;
    }
    if app.server_join_requests.is_empty() {
        let empty = match app.join_requests_status {
            "approved" => "没有已通过的加入申请。",
            "rejected" => "没有已拒绝的加入申请。",
            _ => "当前没有待处理的加入申请。",
        };
        page = page.child(card().child(hint(empty)));
        return page;
    }
    let join_query = app.join_requests_search.read(cx).value().trim().to_lowercase();
    let visible_join_requests: Vec<(usize, &crate::net::dto::JoinRequestDto)> = app
        .server_join_requests
        .iter()
        .enumerate()
        .filter(|(_, request)| crate::app::join_request_matches_query(request, &join_query))
        .collect();
    if visible_join_requests.is_empty() {
        page = page.child(card().child(hint("没有匹配的加入申请。")));
        return page;
    }
    if app.join_requests_status == "pending"
        && app.server_join_requests.len() > 1
        && !app.join_requests_has_more
    {
        page = page.child(
            h_flex().w_full().justify_end().child(filter_chip(
                crate::i18n::t("全部通过"),
                true,
                "join-requests-approve-all",
                Box::new(|this, _, cx| this.approve_all_join_requests(cx)),
                cx,
            )),
        );
    }
    let mut rows = v_flex().gap_1();
    for (index, request) in visible_join_requests {
        let approve_id = request.id.clone();
        let reject_id = request.id.clone();
        let source_questions: Vec<String> = if !request.questions.is_empty() {
            request.questions.clone()
        } else if !request.question.is_empty() {
            vec![request.question.clone()]
        } else {
            Vec::new()
        };
        let question_rows: Vec<(String, String)> = source_questions
            .into_iter()
            .enumerate()
            .map(|(qi, question)| {
                let answer = if !request.answers.is_empty() {
                    request.answers.get(qi).cloned().unwrap_or_default()
                } else if qi == 0 {
                    request.answer.clone()
                } else {
                    String::new()
                };
                (question, answer)
            })
            .collect();
        rows = rows.child(
            h_flex()
                .w_full()
                .px_2()
                .py_2()
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    div()
                        .w(px(10.))
                        .h(px(10.))
                        .rounded_full()
                        .bg(rgb(request.user.color)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(request.user.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(
                                    request
                                        .created_at
                                        .get(0..16)
                                        .unwrap_or(&request.created_at)
                                        .to_string(),
                                ),
                        )
                        .when(!question_rows.is_empty(), |col| {
                            let multiple = question_rows.len() > 1;
                            let separator = if crate::i18n::is_en() { ": " } else { "：" };
                            let mut answers_col = v_flex().gap(px(2.));
                            for (qi, (question, answer)) in question_rows.into_iter().enumerate() {
                                let answer_text = if answer.is_empty() {
                                    crate::i18n::t("未回答").to_string()
                                } else {
                                    answer
                                };
                                let line = if multiple {
                                    format!(
                                        "{}. {}{}{}",
                                        qi + 1,
                                        question,
                                        separator,
                                        answer_text
                                    )
                                } else {
                                    format!("{}{}{}", question, separator, answer_text)
                                };
                                answers_col = answers_col.child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_secondary()))
                                        .child(line),
                                );
                            }
                            col.child(answers_col)
                        }),
                )
                .when(request.status == "pending", |row| {
                    row.child(filter_chip(
                        crate::i18n::t("拒绝"),
                        false,
                        format!("join-request-reject-{index}"),
                        Box::new(move |this, window, cx| {
                            this.open_join_reject(reject_id.clone(), window, cx)
                        }),
                        cx,
                    ))
                    .child(filter_chip(
                        crate::i18n::t("通过"),
                        true,
                        format!("join-request-approve-{index}"),
                        Box::new(move |this, _, cx| {
                            this.resolve_join_request(approve_id.clone(), true, cx)
                        }),
                        cx,
                    ))
                })
                .when(request.status != "pending", |row| {
                    let label = if request.status == "approved" {
                        crate::i18n::t("已通过")
                    } else {
                        crate::i18n::t("已拒绝")
                    };
                    let mut col = v_flex().flex_shrink_0().items_end().gap(px(2.)).child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(if request.status == "approved" {
                                palette::success()
                            } else {
                                palette::danger()
                            }))
                            .child(label),
                    );
                    if !request.reject_reason.is_empty() {
                        col = col.child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_muted()))
                                .child(format!(
                                    "{}：{}",
                                    crate::i18n::t("拒绝理由"),
                                    request.reject_reason
                                )),
                        );
                    }
                    row.child(col)
                }),
        );
    }
    let mut card = card().child(rows);
    if app.join_requests_has_more {
        card = card.child(
            h_flex().w_full().justify_center().pt_2().child(filter_chip(
                crate::i18n::t(if app.join_requests_loading_more {
                    "加载中…"
                } else {
                    "加载更多"
                }),
                false,
                "join-requests-load-more",
                Box::new(|this, _, cx| this.load_more_join_requests(cx)),
                cx,
            )),
        );
    }
    page.child(card)
}

fn soundboard(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let sound_query = app.server_soundboard_search.read(cx).value().trim().to_lowercase();
    let visible_sounds: Vec<(usize, &crate::net::dto::SoundboardSoundDto)> = app
        .soundboard_sounds
        .iter()
        .enumerate()
        .filter(|(_, sound)| crate::app::soundboard_sound_matches(&sound.name, &sound_query))
        .collect();
    let mut rows = v_flex().gap_1();
    if app.soundboard_sounds.is_empty() {
        rows = rows.child(hint("还没有音效。上传 5 秒以内的 mp3/wav/m4a，成员可在语音房间播放。"));
    } else if visible_sounds.is_empty() {
        rows = rows.child(hint("没有匹配的音效"));
    }
    for (index, sound) in visible_sounds {
        let id = sound.id.clone();
        rows = rows.child(
            h_flex()
                .h(px(36.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_sidebar()))
                .child(ico(IconName::Music, Size::XSmall))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(sound.name.clone()),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!("{} KB", sound.size / 1024)),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(10.))
                        .text_color(rgb(palette::danger()))
                        .id(format!("soundboard-delete-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.delete_soundboard(id.clone(), cx);
                        }))
                        .child(crate::i18n::t("删除")),
                ),
        );
    }

    let mut page = shell(
        "音板",
        "服务器音效：上传 2MB 以内的短音频，成员在语音房间点击即可播放。管理需要 MANAGE_CHANNELS。",
    )
    .child(
        card()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(if crate::i18n::is_en() {
                                format!("Sounds ({})", app.soundboard_sounds.len())
                            } else {
                                format!("音效 ({})", app.soundboard_sounds.len())
                            }),
                    )
                    .child(command_action(
                        "上传音效",
                        "soundboard-upload".to_string(),
                        false,
                        Box::new(|this, _, cx| this.upload_soundboard(cx)),
                        cx,
                    )),
            )
            .child(
                <Input as Sizable>::with_size(
                    Input::new(&app.server_soundboard_search),
                    Size::Small,
                )
                .w_full(),
            )
            .child(rows),
    );
    if let Some(notice) = &app.soundboard_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(notice.clone()),
        );
    }
    page
}

fn emoji(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    if app.is_online() {
        let rows = app.active_server_emojis();
        let emoji_query = app.emoji_search.read(cx).value().trim().to_lowercase();
        let visible_emojis: Vec<(usize, &crate::net::dto::ServerEmojiDto)> = rows
            .iter()
            .enumerate()
            .filter(|(_, item)| crate::app::server_emoji_matches(&item.name, &emoji_query))
            .collect();
        let mut grid = h_flex().flex_wrap().gap_2();
        if rows.is_empty() {
            grid = grid.child(hint("还没有自定义表情，上传一张图片后可在消息里用 :name: 引用。"));
        } else if visible_emojis.is_empty() {
            grid = grid.child(hint("没有匹配的表情"));
        }
        for (index, item) in visible_emojis {
            let id = item.id.clone();
            let name = item.name.clone();
            let preview: AnyElement = if let Some(render) = app.emoji_images.get(&item.url) {
                img(ImageSource::Render(render.clone()))
                    .w(px(48.))
                    .h(px(48.))
                    .rounded(px(6.))
                    .into_any_element()
            } else {
                div()
                    .w(px(48.))
                    .h(px(48.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t("加载中"))
                    .into_any_element()
            };
            grid = grid.child(
                v_flex()
                    .w(px(72.))
                    .items_center()
                    .gap_1()
                    .child(preview)
                    .child(
                        div()
                            .truncate()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(format!(":{name}:")),
                    )
                    .child(
                        div()
                            .px_1()
                            .rounded(px(3.))
                            .text_size(px(9.))
                            .text_color(rgb(palette::text_dim()))
                            .hover(|el| el.text_color(rgb(palette::danger())))
                            .child(crate::i18n::t("删除"))
                            .id(format!("server-emoji-delete-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.delete_server_emoji(id.clone(), cx);
                            })),
                    ),
            );
        }

        let mut page = shell(
            "表情",
            "服务器自定义表情：消息里输入 :name: 引用。上传需要 MANAGE_SERVER。",
        )
        .child(
            card()
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(if crate::i18n::is_en() {
                                    format!("Custom emoji ({})", rows.len())
                                } else {
                                    format!("自定义表情 ({})", rows.len())
                                }),
                        )
                        .child(command_action(
                            "上传表情",
                            "server-emoji-upload".to_string(),
                            false,
                            Box::new(|this, window, cx| {
                                this.upload_server_emoji(window, cx);
                            }),
                            cx,
                        )),
                )
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.emoji_search), Size::Small)
                        .w_full(),
                )
                .child(grid),
        );
        if let Some(notice) = &app.emoji_notice {
            page = page.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(notice.clone()),
            );
        }
        return page;
    }

    let mut grid = v_flex().gap_2();
    for row in app.server_emojis.chunks(8) {
        let mut line = h_flex().gap_2();
        for &item in row {
            line = line.child(
                h_flex()
                    .w(px(64.))
                    .h(px(56.))
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .rounded(px(8.))
                    .bg(rgb(palette::bg_sidebar()))
                    .text_size(px(20.))
                    .child(item)
                    .child(
                        div()
                            .w(px(16.))
                            .h(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(3.))
                            .text_color(rgb(palette::text_dim()))
                            .hover(|el| {
                                el.bg(rgb(palette::danger()))
                                    .text_color(rgb(palette::WHITE))
                            })
                            .child(ico(IconName::X, Size::XSmall))
                            .id(format!("server-emoji-remove-{item}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_server_emoji(item, cx);
                            })),
                    ),
            );
        }
        grid = grid.child(line);
    }

    let mut removed = h_flex().flex_wrap().gap_2();
    if app.removed_server_emojis.is_empty() {
        removed = removed.child(hint("暂无已移除的表情"));
    } else {
        for &item in &app.removed_server_emojis {
            removed = removed.child(
                h_flex()
                    .h(px(28.))
                    .px_2()
                    .gap_1()
                    .items_center()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_sidebar()))
                    .text_size(px(13.))
                    .text_color(rgb(palette::text_muted()))
                    .child(item)
                    .child(ico(IconName::RotateCcw, Size::XSmall))
                    .hover(|el| el.text_color(rgb(palette::text_primary())))
                    .id(format!("server-emoji-restore-{item}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.restore_server_emoji(item, cx);
                    })),
            );
        }
    }

    shell("表情", "离线演示：自定义表情可移除与恢复。登录后可真实上传。")
        .child(card().child(grid))
        .child(
            card()
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(crate::i18n::t("已移除")),
                        )
                        .child(hint("点击表情恢复")),
                )
                .child(removed),
        )
}

// ---------------------------------------------------------------------------
// 邀请
// ---------------------------------------------------------------------------



fn voice_duration(seconds: u64) -> String {
    if crate::i18n::is_en() {
        if seconds < 60 {
            format!("{seconds}s")
        } else if seconds < 3600 {
            format!("{}m", seconds / 60)
        } else {
            format!("{}h {}m", seconds / 3600, seconds % 3600 / 60)
        }
    } else if seconds < 60 {
        format!("{seconds} 秒")
    } else if seconds < 3600 {
        format!("{} 分钟", seconds / 60)
    } else {
        format!("{} 小时 {} 分", seconds / 3600, seconds % 3600 / 60)
    }
}

fn voice_analytics_card(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut card = card().child(field_label("语音使用"));
    let mut ranges = h_flex().gap_2();
    if let Some(label) = &app.voice_analytics_filter_label {
        ranges = ranges.child(filter_chip(
            format!("{}: {} ×", crate::i18n::t("筛选"), label),
            true,
            "voice-analytics-filter-clear",
            Box::new(|this, _, cx| this.clear_voice_analytics_filter(cx)),
            cx,
        ));
    }
    for days in [7u32, 30, 90] {
        let label = if crate::i18n::is_en() {
            format!("Last {days} days")
        } else {
            format!("近 {days} 天")
        };
        ranges = ranges.child(filter_chip(
            label,
            app.voice_analytics_days == days,
            format!("voice-analytics-days-{days}"),
            Box::new(move |this, _, cx| this.set_voice_analytics_days(days, cx)),
            cx,
        ));
    }
    if app.voice_analytics.is_some() {
        ranges = ranges.child(filter_chip(
            crate::i18n::t("导出 CSV"),
            false,
            "voice-analytics-export",
            Box::new(|this, _, cx| this.export_voice_analytics_csv(cx)),
            cx,
        ));
    }
    if app.voice_sessions_total > 0 {
        let label = if app.voice_sessions_exporting {
            crate::i18n::t("正在导出会话明细…")
        } else {
            crate::i18n::t("导出明细 CSV")
        };
        ranges = ranges.child(filter_chip(
            label,
            false,
            "voice-sessions-export",
            Box::new(|this, _, cx| this.export_voice_session_details_csv(cx)),
            cx,
        ));
    }
    card = card.child(ranges);
    if let Some(data) = app.voice_analytics.as_ref() {
        let totals = &data.totals;
        card = card.child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap_4()
                .child(
                    v_flex()
                        .gap_1()
                        .child(field_label("总时长"))
                        .child(
                            div()
                                .text_size(px(16.))
                                .text_color(rgb(palette::text_primary()))
                                .child(voice_duration(totals.seconds)),
                        ),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .child(field_label("会话"))
                        .child(
                            div()
                                .text_size(px(16.))
                                .text_color(rgb(palette::text_primary()))
                                .child(format!("{}", totals.sessions)),
                        ),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .child(field_label("独立用户"))
                        .child(
                            div()
                                .text_size(px(16.))
                                .text_color(rgb(palette::text_primary()))
                                .child(format!("{}", totals.unique_users)),
                        ),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .child(field_label("平均时长"))
                        .child(
                            div()
                                .text_size(px(16.))
                                .text_color(rgb(palette::text_primary()))
                                .child(voice_duration(totals.average_seconds)),
                        ),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .child(field_label("峰值并发"))
                        .child(
                            div()
                                .text_size(px(16.))
                                .text_color(rgb(palette::text_primary()))
                                .child(format!("{}", totals.peak_concurrency)),
                        ),
                ),
        );
        let max = data.daily.iter().map(|day| day.seconds).max().unwrap_or(0).max(1);
        let mut bars = h_flex().items_end().gap(px(2.)).h(px(42.));
        for day in data.daily.iter().rev().take(30) {
            let ratio = day.seconds as f32 / max as f32;
            bars = bars.child(
                div()
                    .w(px(6.))
                    .h(px(4.0 + 38.0 * ratio))
                    .rounded(px(1.))
                    .bg(rgb(palette::accent()))
                    .id(format!("voice-usage-day-{}", day.date)),
            );
        }
        if !data.daily.is_empty() {
            card = card.child(bars);
        }
        let mut rows = v_flex().gap_1();
        for item in data.channels.iter().take(5) {
            let channel_id = item.channel_id.clone();
            let channel_name = item.name.clone();
            rows = rows.child(
                h_flex()
                    .h(px(28.))
                    .gap_2()
                    .items_center()
                    .id(format!("voice-analytics-channel-{}", item.channel_id))
                    .cursor_pointer()
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter_voice_analytics_channel(
                            channel_id.clone(),
                            channel_name.clone(),
                            cx,
                        );
                    }))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(item.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(format!(
                                "{} · {}",
                                voice_duration(item.seconds),
                                item.sessions
                            )),
                    ),
            );
        }
        if data.channels.is_empty() {
            rows = rows.child(hint("暂无语音使用记录。"));
        }
        card = card.child(rows);
        card = card.child(field_label("Top 用户"));
        let mut user_rows = v_flex().gap_1();
        for item in data.top_users.iter().take(5) {
            let user_id = item.user_id.clone();
            let user_name = item.name.clone();
            user_rows = user_rows.child(
                h_flex()
                    .h(px(28.))
                    .gap_2()
                    .items_center()
                    .id(format!("voice-analytics-user-{}", item.user_id))
                    .cursor_pointer()
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter_voice_analytics_user(
                            user_id.clone(),
                            user_name.clone(),
                            cx,
                        );
                    }))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(item.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(format!(
                                "{} · {}",
                                voice_duration(item.seconds),
                                item.sessions
                            )),
                    ),
            );
        }
        if data.top_users.is_empty() {
            user_rows = user_rows.child(hint("暂无语音用户排行。"));
        }
        card = card.child(user_rows);
        card = card.child(field_label("最近会话"));
        let mut session_rows = v_flex().gap_1();
        for item in app.voice_sessions.iter() {
            session_rows = session_rows.child(
                h_flex()
                    .h(px(34.))
                    .gap_2()
                    .items_center()
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(item.name.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(format!(
                                        "{} · {}",
                                        item.channel_name,
                                        item.left_at.get(0..10).unwrap_or("")
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(voice_duration(item.duration_secs)),
                    ),
            );
        }
        if app.voice_sessions.is_empty() {
            session_rows = session_rows.child(hint("暂无语音会话。"));
        }
        let loaded = app.voice_sessions.len() as u64;
        if loaded > 0 && loaded < app.voice_sessions_total {
            let label = if app.voice_sessions_loading {
                crate::i18n::t("正在加载会话…").to_string()
            } else {
                format!(
                    "{} ({}/{})",
                    crate::i18n::t("加载更多"),
                    loaded,
                    app.voice_sessions_total
                )
            };
            session_rows = session_rows.child(filter_chip(
                label,
                false,
                "voice-sessions-load-more",
                Box::new(|this, _, cx| this.load_more_voice_sessions(cx)),
                cx,
            ));
        } else if loaded > 0 {
            session_rows = session_rows.child(hint("已显示全部会话。"));
        }
        if let Some(note) = &app.voice_sessions_notice {
            session_rows = session_rows.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::danger()))
                    .child(note.clone()),
            );
        }
        card = card.child(session_rows);
    } else {
        card = card.child(hint("正在加载语音统计…"));
    }
    if let Some(note) = &app.voice_analytics_notice {
        card = card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::danger()))
                .child(note.clone()),
        );
    }
    if let Some(note) = &app.voice_analytics_export_notice {
        card = card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(note.clone()),
        );
    }
    if let Some(note) = &app.voice_sessions_export_notice {
        card = card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(note.clone()),
        );
    }
    card
}


fn join_flow_summary(app: &DiscordApp) -> Div {
    let server = app.active_server_ref();
    let role_names: Vec<&str> = app
        .roles
        .iter()
        .filter(|role| !role.is_everyone && server.join_role_ids.contains(&role.id))
        .map(|role| role.name.as_str())
        .collect();
    let channel = server
        .welcome_channel_id
        .as_deref()
        .and_then(|id| {
            app.remote.channels.iter().find_map(|(key, value)| {
                (value.as_str() == id)
                    .then(|| key.split_once('/').map(|(_, name)| name.to_string()))
                    .flatten()
            })
        })
        .or_else(|| server.welcome_channel_id.clone());
    let roles_text = if role_names.is_empty() {
        crate::i18n::t("未配置").to_string()
    } else {
        role_names.join("、")
    };
    let channel_text = channel
        .map(|name| format!("#{name}"))
        .unwrap_or_else(|| crate::i18n::t("未配置").to_string());
    let notify_text = if server.join_notify {
        crate::i18n::t("开启").to_string()
    } else {
        crate::i18n::t("关闭").to_string()
    };
    let body = if crate::i18n::is_en() {
        format!(
            "Role auto-assign: {roles_text} · Welcome channel: {channel_text} · Notify owner: {notify_text}"
        )
    } else {
        format!(
            "自动角色：{roles_text} · 欢迎频道：{channel_text} · 通知所有者：{notify_text}"
        )
    };
    div()
        .px_2()
        .py_1()
        .rounded(px(4.))
        .bg(rgb(palette::bg_rail()))
        .text_size(px(11.))
        .text_color(rgb(palette::text_secondary()))
        .child(format!("{}: {body}", crate::i18n::t("入群预览")))
}

fn member_source_label(source: &str) -> String {
    match source {
        "create" => crate::i18n::t("创建服务器").to_string(),
        "invite" => crate::i18n::t("邀请").to_string(),
        "discover" => crate::i18n::t("发现页").to_string(),
        _ => crate::i18n::t("其它").to_string(),
    }
}

fn member_analytics_card(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut card = card().child(field_label("成员增长"));
    let mut ranges = h_flex().gap_2();
    for days in [7u32, 30, 90] {
        let label = if crate::i18n::is_en() {
            format!("Last {days} days")
        } else {
            format!("近 {days} 天")
        };
        ranges = ranges.child(filter_chip(
            label,
            app.member_analytics_days == days,
            format!("member-analytics-days-{days}"),
            Box::new(move |this, _, cx| this.set_member_analytics_days(days, cx)),
            cx,
        ));
    }
    if let Some(source) = &app.member_analytics_source {
        ranges = ranges.child(filter_chip(
            format!("{}: {} ×", crate::i18n::t("筛选"), member_source_label(source)),
            true,
            "member-analytics-source-clear",
            Box::new(|this, _, cx| this.clear_member_analytics_source(cx)),
            cx,
        ));
    }
    if app.member_analytics.is_some() {
        ranges = ranges.child(filter_chip(
            crate::i18n::t("导出 CSV"),
            false,
            "member-analytics-export",
            Box::new(|this, _, cx| this.export_member_analytics_csv(cx)),
            cx,
        ));
    }
    card = card.child(ranges);
    let Some(data) = app.member_analytics.as_ref() else {
        return card.child(hint("正在加载成员增长…"));
    };
    card = card.child(
        h_flex()
            .w_full()
            .gap_4()
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label("加入"))
                    .child(
                        div()
                            .text_size(px(16.))
                            .text_color(rgb(palette::success()))
                            .child(format!("{}", data.totals.joins)),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label("离开"))
                    .child(
                        div()
                            .text_size(px(16.))
                            .text_color(rgb(palette::danger()))
                            .child(format!("{}", data.totals.leaves)),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label("净增"))
                    .child(
                        div()
                            .text_size(px(16.))
                            .text_color(rgb(if data.totals.net >= 0 {
                                palette::text_primary()
                            } else {
                                palette::danger()
                            }))
                            .child(format!("{:+}", data.totals.net)),
                    ),
            ),
    );
    let max = data
        .daily
        .iter()
        .map(|day| day.joins.max(day.leaves))
        .max()
        .unwrap_or(0)
        .max(1);
    let mut bars = h_flex().items_end().gap(px(2.)).h(px(42.));
    for day in data.daily.iter().rev().take(30) {
        let ratio = day.joins as f32 / max as f32;
        bars = bars.child(
            div()
                .w(px(6.))
                .h(px(4.0 + 38.0 * ratio))
                .rounded(px(1.))
                .bg(rgb(palette::accent()))
                .id(format!("member-growth-day-{}", day.date)),
        );
    }
    if !data.daily.is_empty() {
        card = card.child(bars);
    }
    let mut sources = v_flex().gap_1();
    for item in data.sources.iter().take(5) {
        let label = member_source_label(&item.source);
        let source = item.source.clone();
        sources = sources.child(
            h_flex()
                .h(px(24.))
                .gap_2()
                .items_center()
                .id(format!("member-source-{}", item.source))
                .cursor_pointer()
                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.filter_member_analytics_source(source.clone(), cx);
                }))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!("{}", item.count)),
                ),
        );
    }
    if data.sources.is_empty() {
        sources = sources.child(hint("暂无成员变动记录。"));
    }
    card.child(sources)
}

fn invite_analytics_card(app: &DiscordApp) -> Div {
    let Some(data) = app.invite_analytics.as_ref() else {
        return v_flex();
    };
    let mut rows = v_flex().gap_1();
    for item in data.invites.iter().take(6) {
        rows = rows.child(
            h_flex()
                .h(px(28.))
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(90.))
                        .truncate()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(item.code.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(item.creator_name.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(if crate::i18n::is_en() {
                            format!("{} times / {} people", item.joins, item.unique_users)
                        } else {
                            format!("{} 次 / {} 人", item.joins, item.unique_users)
                        }),
                ),
        );
    }
    if data.invites.is_empty() {
        rows = rows.child(hint("还没有邀请使用记录。"));
    }
    let mut leaders = v_flex().gap_1();
    for (index, item) in data.leaderboard.iter().take(5).enumerate() {
        leaders = leaders.child(
            h_flex()
                .h(px(28.))
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(18.))
                        .text_size(px(11.))
                        .text_color(rgb(if index == 0 {
                            palette::accent()
                        } else {
                            palette::text_dim()
                        }))
                        .child(format!("#{}", index + 1)),
                )
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(item.name.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if crate::i18n::is_en() {
                            format!("{} people / {} times", item.unique_users, item.joins)
                        } else {
                            format!("{} 人 / {} 次", item.unique_users, item.joins)
                        }),
                ),
        );
    }
    if data.leaderboard.is_empty() {
        leaders = leaders.child(hint("还没有邀请排行数据。"));
    }
    card()
        .child(field_label("邀请增长"))
        .child(
            h_flex()
                .gap_4()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(if crate::i18n::is_en() {
                        format!("{} joined total", data.total_joins)
                    } else {
                        format!("累计加入 {} 人", data.total_joins)
                    }),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(if crate::i18n::is_en() {
                        format!("Unique users {}", data.unique_users)
                    } else {
                        format!("去重用户 {}", data.unique_users)
                    }),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::accent()))
                        .child(if crate::i18n::is_en() {
                            format!("Last 7 days {}", data.last_7_days)
                        } else {
                            format!("近 7 天 {}", data.last_7_days)
                        }),
                ),
        )
        .child(rows)
        .child(field_label("邀请排行榜"))
        .child(leaders)
}

fn invites(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let list = app.server_invites();
    let copied_code = app.invite_copied_code.clone();
    let invite_query = app.invite_list_search.read(cx).value().trim().to_lowercase();
    let visible_invites: Vec<(usize, &crate::data::Invite)> = list
        .iter()
        .enumerate()
        .filter(|(_, invite)| {
            crate::app::invite_matches_query(
                &invite.code,
                invite.inviter,
                &invite.channel,
                &invite_query,
            )
        })
        .collect();

    // 邀请频道：链接的落地页，只列文字频道。
    let mut channels = h_flex().flex_wrap().gap_2();
    for (index, name) in app.invite_channel_options().iter().enumerate() {
        let selected = app.invite_channel == *name;
        let target = name.clone();
        channels = channels.child(filter_chip(
            format!("#{name}"),
            selected,
            format!("invite-channel-{index}"),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_invite_channel(target.clone(), cx);
            }),
            cx,
        ));
    }

    let mut expiries = h_flex().flex_wrap().gap_2();
    for expiry in InviteExpiry::ALL {
        let selected = app.invite_expiry == expiry;
        expiries = expiries.child(filter_chip(
            expiry.label(),
            selected,
            format!("invite-expiry-{}", expiry.label()),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_invite_expiry(expiry, cx);
            }),
            cx,
        ));
    }

    let mut limits = h_flex().flex_wrap().gap_2();
    for max in [0u32, 1, 5, 10, 25] {
        let selected = app.invite_max_uses == max;
        limits = limits.child(filter_chip(
            if max == 0 {
                crate::i18n::t("不限").to_string()
            } else {
                if crate::i18n::is_en() {
                format!("{max} times")
            } else {
                format!("{max} 次")
            }
            },
            selected,
            format!("invite-limit-{max}"),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_invite_max_uses(max, cx);
            }),
            cx,
        ));
    }

    let create_button = h_flex()
        .h(px(32.))
        .px_4()
        .gap_1()
        .items_center()
        .rounded(px(6.))
        .bg(rgb(palette::accent()))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(palette::WHITE))
        .hover(|el| el.bg(rgb(palette::accent_hover())))
        .child(ico(IconName::Plus, Size::XSmall))
        .child(crate::i18n::t("生成并复制链接"))
        .id("invite-create")
        .on_click(cx.listener(|this, _, _, cx| {
            this.create_invite(cx);
        }));

    // 已有邀请：一行一条，右侧复制与撤销。
    let mut rows = v_flex().w_full().gap(px(2.));
    if list.is_empty() {
        rows = rows.child(
            h_flex()
                .w_full()
                .py(px(20.))
                .justify_center()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("还没有邀请链接，先在上面生成一条吧")),
        );
    } else if visible_invites.is_empty() {
        rows = rows.child(
            h_flex()
                .w_full()
                .py(px(20.))
                .justify_center()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的邀请链接")),
        );
    }
    for (index, invite) in visible_invites {
        let code = invite.code.clone();
        let copied = copied_code.as_deref() == Some(code.as_str());
        let copy_code = code.clone();
        let revoked_code = code.clone();

        let mut uses = v_flex().w(px(80.)).flex_shrink_0().gap(px(2.)).child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(invite.uses_label()),
        );
        if let Some(status) = invite.status() {
            uses = uses.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::danger()))
                    .child(status),
            );
        }

        rows = rows.child(
            h_flex()
                .w_full()
                .items_center()
                .gap_3()
                .px(px(12.))
                .py(px(10.))
                .rounded(px(6.))
                .hover(|el| el.bg(rgb(palette::bg_rail())))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(rgb(palette::accent()))
                                .child(invite.link()),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(if crate::i18n::is_en() {
                                format!("{} invites · #{}", invite.inviter, invite.channel)
                            } else {
                                format!("{} 邀请 · #{}", invite.inviter, invite.channel)
                            }),
                        ),
                )
                .child(uses)
                .child(
                    div()
                        .w(px(116.))
                        .flex_shrink_0()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(if invite.expired() {
                            rgb(palette::danger())
                        } else {
                            rgb(palette::text_muted())
                        })
                        .child(invite.expiry_label()),
                )
                .child(
                    h_flex()
                        .h(px(26.))
                        .px_2()
                        .gap_1()
                        .items_center()
                        .rounded(px(4.))
                        .text_size(px(11.))
                        .text_color(if copied {
                            rgb(palette::success())
                        } else {
                            rgb(palette::text_secondary())
                        })
                        .hover(|el| {
                            el.bg(rgb(palette::bg_channel_hover()))
                                .text_color(rgb(palette::text_primary()))
                        })
                        .child(ico(IconName::Copy, Size::XSmall))
                        .child(if copied { "已复制" } else { "复制" })
                        .id(format!("invite-copy-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_invite_link(&copy_code, cx);
                        })),
                )
                .child(danger_icon_button(
                    IconName::Trash,
                    Size::XSmall,
                    px(26.),
                    format!("invite-revoke-{index}"),
                    Box::new(move |this: &mut DiscordApp, _, cx| {
                        this.revoke_invite(&revoked_code, cx);
                    }),
                    cx,
                )),
        );
    }

    shell("邀请", "生成邀请链接发给朋友，他们就能加入这个服务器。")
        .child(
            card()
                .child(field_label("创建邀请链接"))
                .child(
                    v_flex()
                        .gap(px(14.))
                        .child(
                            v_flex()
                                .gap_2()
                                .child(chip_label("邀请频道"))
                                .child(channels),
                        )
                        .child(
                            v_flex()
                                .gap_2()
                                .child(chip_label("有效期"))
                                .child(expiries),
                        )
                        .child(
                            v_flex()
                                .gap_2()
                                .child(chip_label("最大使用次数"))
                                .child(limits),
                        ),
                )
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(create_button)
                        .child(hint("生成后链接直接写入剪贴板")),
                ),
        )
        .child(member_analytics_card(app, cx))
        .child(invite_analytics_card(app))
        .child(voice_analytics_card(app, cx))
        .child(
            card()
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(crate::i18n::t("已创建的邀请")),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .h(px(18.))
                                        .flex()
                                        .items_center()
                                        .rounded_full()
                                        .bg(rgb(palette::bg_rail()))
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_muted()))
                                        .child(if crate::i18n::is_en() {
                                        format!("{}", list.len())
                                    } else {
                                        format!("{} 条", list.len())
                                    }),
                                ),
                        )
                        .child(
                            h_flex()
                                .h(px(28.))
                                .px_2()
                                .gap_1()
                                .items_center()
                                .rounded(px(4.))
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| {
                                    el.bg(rgb(palette::bg_channel_hover()))
                                        .text_color(rgb(palette::text_primary()))
                                })
                                .child(ico(IconName::UserPlus, Size::XSmall))
                                .child(crate::i18n::t("邀请弹层"))
                                .id("server-invite-open-dialog")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_invite(window, cx);
                                })),
                        ),
                )
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.invite_list_search), Size::Small)
                        .w_full(),
                )
                .child(rows)
                .child(hint("撤销后链接立即失效；已过期 / 已用完的记录只作为留档")),
        )
}

// ---------------------------------------------------------------------------
// 审核日志
// ---------------------------------------------------------------------------

/// 类别对应的行首图标。
fn audit_icon(kind: AuditKind) -> IconName {
    match kind {
        AuditKind::Server => IconName::Server,
        AuditKind::Channel => IconName::Hash,
        AuditKind::Role => IconName::Shield,
        AuditKind::Member => IconName::Users,
        AuditKind::Invite => IconName::Link,
        AuditKind::Emoji => IconName::FaceSlightlySmiling,
    }
}

fn audit_target_label(app: &DiscordApp, entry: &crate::data::AuditEntry) -> Option<String> {
    if entry.target.is_empty() {
        return None;
    }
    match entry.kind {
        crate::data::AuditKind::Role => app
            .roles
            .iter()
            .find(|role| role.id == entry.target)
            .map(|role| role.name.clone()),
        crate::data::AuditKind::Channel => app
            .remote
            .channels
            .iter()
            .find_map(|(key, value)| {
                (value == &entry.target)
                    .then(|| key.split_once('/').map(|(_, name)| name.to_string()))
                    .flatten()
            }),
        crate::data::AuditKind::Member => app
            .remote
            .members
            .iter()
            .find_map(|(key, value)| {
                (value == &entry.target)
                    .then(|| key.split_once('/').map(|(_, name)| name.to_string()))
                    .flatten()
            }),
        _ => None,
    }
    .or_else(|| Some(entry.target.clone()))
}

fn audit(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let newest = app.audit_newest_seq();
    let total = app.audit_count(None);
    let entries = app.audit_visible();

    // 筛选条：全部 + 五个类别，各带条数。
    let mut filters = h_flex().flex_wrap().gap_2();
    filters = filters.child(filter_chip(
        if crate::i18n::is_en() {
            format!("All {total}")
        } else {
            format!("全部 {total}")
        },
        app.audit_filter.is_none(),
        "audit-filter-all",
        Box::new(|this: &mut DiscordApp, _, cx| {
            this.set_audit_filter(None, cx);
        }),
        cx,
    ));
    for (index, kind) in AuditKind::ALL.into_iter().enumerate() {
        filters = filters.child(filter_chip(
            format!("{} {}", kind.label(), app.audit_count(Some(kind))),
            app.audit_filter == Some(kind),
            format!("audit-filter-{index}"),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_audit_filter(Some(kind), cx);
            }),
            cx,
        ));
    }
    for (index, range) in AuditRange::ALL.into_iter().enumerate() {
        filters = filters.child(filter_chip(
            crate::i18n::t(range.label()),
            app.audit_range == range,
            format!("audit-range-{index}"),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_audit_range(range, cx);
            }),
            cx,
        ));
    }
    if let Some(target) = &app.audit_target_filter {
        let label = app
            .audit
            .iter()
            .find(|entry| &entry.target == target)
            .and_then(|entry| audit_target_label(app, entry))
            .unwrap_or_else(|| target.clone());
        filters = filters.child(filter_chip(
            format!("{}: {label} ×", crate::i18n::t("筛选")),
            true,
            "audit-target-clear",
            Box::new(|this: &mut DiscordApp, _, cx| {
                this.set_audit_target_filter(None, cx);
            }),
            cx,
        ));
    }
    if let Some(actor) = &app.audit_actor_filter {
        filters = filters.child(filter_chip(
            format!("{}: {actor} ×", crate::i18n::t("筛选")),
            true,
            "audit-actor-clear",
            Box::new(|this: &mut DiscordApp, _, cx| {
                this.set_audit_actor_filter(None, cx);
            }),
            cx,
        ));
    }
    filters = filters.child(
        <Input as Sizable>::with_size(Input::new(&app.audit_search), Size::Small)
            .w(px(170.)),
    );

    // 标题行：左侧条数说明，右侧清空按钮。
    let mut header = h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(if crate::i18n::is_en() {
                            if entries.len() == total {
                                format!("{total} entries")
                            } else {
                                format!("{} / {total} entries", entries.len())
                            }
                        } else if entries.len() == total {
                            format!("共 {total} 条")
                        } else {
                            format!("{} / {total} 条", entries.len())
                        }),
                )
                .child(hint("只保留最近 200 条")),
        );
    let mut actions = h_flex()
        .gap_2()
        .items_center()
        .child(
            h_flex()
                .h(px(28.))
                .px_2()
                .gap(px(6.))
                .items_center()
                .rounded(px(4.))
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::Download, Size::XSmall))
                .child(crate::i18n::t("导出 CSV"))
                .id("audit-export")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.export_audit_log(cx);
                })),
        );
    if total > 0 {
        actions = actions.child(
            h_flex()
                .h(px(28.))
                .px_2()
                .gap(px(6.))
                .items_center()
                .rounded(px(4.))
                .text_size(px(12.))
                .text_color(rgb(palette::danger()))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::Trash, Size::XSmall))
                .child(crate::i18n::t("清空日志"))
                .id("audit-clear")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.clear_audit(cx);
                })),
        );
        actions = actions.child(
            h_flex()
                .h(px(28.))
                .px_2()
                .gap_1()
                .items_center()
                .rounded(px(4.))
                .text_size(px(11.))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::Trash, Size::XSmall))
                .child(crate::i18n::t("清理 30 天前"))
                .id("audit-prune")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.prune_audit(30, cx);
                })),
        );
    }
    header = header.child(actions);

    // 日志列表：一行一条，最新的在最上面。
    let mut rows = v_flex().w_full().gap(px(2.));
    if entries.is_empty() {
        rows = rows.child(
            h_flex()
                .w_full()
                .py(px(24.))
                .justify_center()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(if total == 0 {
                    "日志是空的：改名、建频道、改角色这些操作都会记在这里"
                } else {
                    "这个筛选下还没有记录"
                }),
        );
    }
    for (entry_index, entry) in entries.iter().enumerate() {
        rows = rows.child(
            h_flex()
                .w_full()
                .items_center()
                .gap_3()
                .px(px(12.))
                .py(px(10.))
                .rounded(px(6.))
                .hover(|el| el.bg(rgb(palette::bg_rail())))
                .child(
                    div()
                        .w(px(30.))
                        .h(px(30.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .bg(rgb(entry.kind.color()))
                        .text_color(rgb(palette::WHITE))
                        .child(ico(audit_icon(entry.kind), Size::Small)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_size(px(13.))
                                        .text_color(rgb(palette::text_primary()))
                                        .child(entry.action.clone()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(rgb(palette::text_muted()))
                                        .child(entry.detail.clone()),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(
                                    div()
                                        .font_weight(FontWeight::MEDIUM)
                                        .hover(|el| el.text_color(rgb(palette::accent())))
                                        .id(format!("audit-actor-{entry_index}"))
                                        .on_click(cx.listener({
                                            let actor = entry.actor.clone();
                                            move |this, _, _, cx| {
                                                this.set_audit_actor_filter(
                                                    Some(actor.clone()),
                                                    cx,
                                                );
                                            }
                                        }))
                                        .child(entry.actor.clone()),
                                )
                                .child("·")
                                .child(entry.display_time(newest))
                                .when(!entry.target.is_empty(), |el| {
                                    let label = audit_target_label(app, entry)
                                        .unwrap_or_else(|| entry.target.clone());
                                    let target = entry.target.clone();
                                    el.child("·").child(
                                        div()
                                            .text_color(rgb(palette::text_link()))
                                            .hover(|el| el.text_color(rgb(palette::accent())))
                                            .id(format!("audit-target-{entry_index}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.set_audit_target_filter(
                                                    Some(target.clone()),
                                                    cx,
                                                );
                                            }))
                                            .child(label),
                                    )
                                    .child("·")
                                    .child(
                                        div()
                                            .text_color(rgb(palette::text_link()))
                                            .hover(|el| el.text_color(rgb(palette::accent())))
                                            .id(format!("audit-target-open-{entry_index}"))
                                            .on_click(cx.listener({
                                                let entry = (*entry).clone();
                                                move |this, _, window, cx| {
                                                    this.open_audit_target(&entry, window, cx);
                                                }
                                            }))
                                            .child(crate::i18n::t("打开")),
                                    )
                                }),
                        ),
                ),
        );
    }

    if app.audit_has_more {
        let label = if app.audit_loading {
            crate::i18n::t("正在加载…").to_string()
        } else {
            format!("{} ({})", crate::i18n::t("加载更多"), entries.len())
        };
        rows = rows.child(filter_chip(
            label,
            false,
            "audit-load-more",
            Box::new(|this, _, cx| this.load_more_audit(cx)),
            cx,
        ));
    }

    let mut permission_rows = v_flex().gap_1();
    for (index, entry) in app.permission_changes.iter().take(20).enumerate() {
        let scope = if entry.scope == "channel" {
            if crate::i18n::is_en() {
                format!("Channel #{}", entry.channel_name)
            } else {
                format!("频道 #{}", entry.channel_name)
            }
        } else {
            crate::i18n::t("服务器权限").to_string()
        };
        let mut details = v_flex().gap_0();
        for change in &entry.changes {
            let role_name = app
                .roles
                .iter()
                .find(|role| role.id == change.role_id)
                .map(|role| role.name.clone())
                .unwrap_or_else(|| change.role_id.clone());
            let state = |value: &str| match value {
                "allow" => "允许",
                "deny" => "拒绝",
                _ => "继承",
            };
            details = details.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(format!(
                        "{} · {}：{} → {}",
                        role_name,
                        change.permission,
                        state(&change.before),
                        state(&change.after)
                    )),
            );
        }
        permission_rows = permission_rows.child(
            v_flex()
                .gap_0p5()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_primary()))
                                .child(format!("{} · {}", entry.actor_name, scope)),
                        )
                        .child(
                            div()
                                .text_size(px(9.))
                                .text_color(rgb(palette::text_dim()))
                                .child(
                                    entry
                                        .created_at
                                        .get(0..16)
                                        .unwrap_or("")
                                        .replace('T', " "),
                                ),
                        ),
                )
                .child(details)
                .id(format!("permission-change-{index}")),
        );
    }
    if app.permission_changes.is_empty() {
        permission_rows = permission_rows.child(hint("还没有权限变更记录。"));
    }
    let permission_card = card()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(field_label("权限差异"))
                .child(
                    h_flex()
                        .h(px(26.))
                        .px_2()
                        .gap_1()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("permission-changes-export")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_permission_changes(cx);
                        }))
                        .child(ico(IconName::Download, Size::XSmall))
                        .child(crate::i18n::t("导出差异 CSV")),
                ),
        )
        .when(app.permission_change_notice.is_some(), |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(app.permission_change_notice.clone().unwrap_or_default()),
            )
        })
        .child(permission_rows);

    shell(
        "审核日志",
        "记录本机的服务器、频道、角色、邀请与表情变更，按操作时间倒序排列。",
    )
    .child(permission_card)
    .child(
        card()
            .child(filters)
            .child(header)
            .when(app.audit_export_notice.is_some(), |el| {
                el.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(app.audit_export_notice.clone().unwrap_or_default()),
                )
            })
            .child(rows),
    )
}

// ---------------------------------------------------------------------------
// 申诉
// ---------------------------------------------------------------------------

fn appeals(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let appeal_query = app.server_appeals_search.read(cx).value().trim().to_lowercase();
    let visible_appeals: Vec<&crate::net::dto::AppealDto> = app
        .server_appeals
        .iter()
        .filter(|item| {
            crate::app::appeal_matches_query(
                &item.name,
                &item.reason,
                &item.review_note,
                &appeal_query,
            )
        })
        .collect();
    let no_appeal_match = !app.server_appeals.is_empty() && visible_appeals.is_empty();
    let mut rows = v_flex().gap_2();
    for item in visible_appeals {
        let id = item.id.clone();
        let approve_id = id.clone();
        let reject_id = id.clone();
        let pending = item.status == "pending";
        rows = rows.child(
            v_flex()
                .gap_1()
                .p_3()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(avatar(
                            item.name.chars().next().unwrap_or('?'),
                            item.color,
                            px(24.),
                            false,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(12.5))
                                .text_color(rgb(palette::text_primary()))
                                .child(item.name.clone()),
                        )
                        .child(
                            div()
                                .px_1()
                                .rounded(px(3.))
                                .bg(rgb(palette::bg_channel_hover()))
                                .text_size(px(10.))
                                .text_color(rgb(if pending {
                                    palette::accent()
                                } else if item.status == "approved" {
                                    palette::success()
                                } else {
                                    palette::text_dim()
                                }))
                                .child(if pending {
                                    "待处理"
                                } else if item.status == "approved" {
                                    "已通过"
                                } else {
                                    "已拒绝"
                                }),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(item.reason.clone()),
                )
                .when(pending, |el| {
                    el.child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .h(px(26.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::danger()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::WHITE))
                                    .id(format!("appeal-reject-{id}"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.review_server_appeal(
                                            reject_id.clone(),
                                            "rejected".into(),
                                            cx,
                                        );
                                    }))
                                    .child(crate::i18n::t("拒绝")),
                            )
                            .child(
                                div()
                                    .h(px(26.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::accent()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::WHITE))
                                    .id(format!("appeal-approve-{id}"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.review_server_appeal(
                                            approve_id.clone(),
                                            "approved".into(),
                                            cx,
                                        );
                                    }))
                                    .child(crate::i18n::t("通过并解封")),
                            ),
                    )
                }),
        );
    }
    if app.server_appeals.is_empty() {
        rows = rows.child(hint("暂无申诉。被封禁用户可从发现页加入失败弹窗提交。"));
    } else if no_appeal_match {
        rows = rows.child(hint("没有匹配的申诉。"));
    }
    shell("申诉", "审核封禁申诉；通过后自动解除封禁并通知用户。")
        .child(
            card()
                .when(app.server_appeals_notice.is_some(), |el| {
                    el.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(palette::text_secondary()))
                            .child(app.server_appeals_notice.clone().unwrap_or_default()),
                    )
                })
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.server_appeals_search), Size::Small)
                        .w_full(),
                )
                .child(rows),
        )
}

// ---------------------------------------------------------------------------
// 事件订阅
// ---------------------------------------------------------------------------

fn event_subscriptions(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let eventsub_query = app.eventsub_search.read(cx).value().trim().to_lowercase();
    let visible_subscriptions: Vec<&crate::net::dto::EventSubscriptionDto> = app
        .event_subscriptions
        .iter()
        .filter(|item| {
            crate::app::event_subscription_matches(&item.url, &item.events, &eventsub_query)
        })
        .collect();
    let no_subscription_match =
        !app.event_subscriptions.is_empty() && visible_subscriptions.is_empty();
    let mut rows = v_flex().gap_1();
    for item in visible_subscriptions {
        let id = item.id.clone();
        rows = rows.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_1()
                .rounded(px(5.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.5))
                                .text_color(rgb(palette::text_primary()))
                                .child(item.url.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(if item.last_status.is_some_and(|s| s >= 400) {
                                    palette::danger()
                                } else {
                                    palette::text_dim()
                                }))
                                .child(match item.last_status {
                                    Some(status) => if crate::i18n::is_en() {
                                        format!("Last delivery HTTP {status}")
                                    } else {
                                        format!("上次投递 HTTP {status}")
                                    },
                                    None => crate::i18n::t("尚未投递").to_string(),
                                }),
                        ),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(10.))
                        .text_color(rgb(if item.active {
                            palette::success()
                        } else {
                            palette::text_dim()
                        }))
                        .child(if item.active { "启用" } else { "停用" }),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(10.))
                        .text_color(rgb(palette::danger()))
                        .id(format!("eventsub-delete-{id}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.delete_event_subscription(id.clone(), cx);
                        }))
                        .child(crate::i18n::t("删除")),
                ),
        );
    }
    if app.event_subscriptions.is_empty() {
        rows = rows.child(hint("还没有事件订阅。"));
    } else if no_subscription_match {
        rows = rows.child(hint("没有匹配的事件订阅。"));
    }
    shell(
        "事件订阅",
        "把服务器 GatewayEvent 以 HMAC-SHA256 签名 POST 到外部 URL；同一事件只投递一次。",
    )
    .child(
        card()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        <Input as Sizable>::with_size(Input::new(&app.eventsub_url_input), Size::Small)
                            .flex_1(),
                    )
                    .child(
                        <Input as Sizable>::with_size(Input::new(&app.eventsub_secret_input), Size::Small)
                            .w(px(180.)),
                    )
                    .child(
                        div()
                            .h(px(28.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::accent()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::WHITE))
                            .id("eventsub-create")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.create_event_subscription(cx);
                            }))
                            .child(crate::i18n::t("创建")),
                    ),
            )
            .when(app.eventsub_notice.is_some(), |el| {
                el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(app.eventsub_notice.clone().unwrap_or_default()),
                )
            })
            .child(
                <Input as Sizable>::with_size(Input::new(&app.eventsub_search), Size::Small)
                    .w_full(),
            )
            .child(rows),
    )
}

// ---------------------------------------------------------------------------
// 成员
// ---------------------------------------------------------------------------

fn members(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let query = app.member_search.read(cx).value().trim().to_string();
    let visible = app.filtered_members(cx);
    let total = app.members.len();

    // 搜索行：图标 + 输入框 + 条数（有内容时多一个清除按钮）。
    let mut search = h_flex()
        .w_full()
        .gap_2()
        .items_center()
        .px_3()
        .h(px(36.))
        .rounded(px(6.))
        .bg(rgb(palette::bg_rail()))
        .child(ico(IconName::Search, Size::Small))
        .child(<Input as Sizable>::with_size(Input::new(&app.member_search), Size::Small).flex_1())
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .text_color(rgb(palette::text_muted()))
                .child(if crate::i18n::is_en() {
                    format!("{total} members total")
                } else {
                    format!("共 {total} 位成员")
                }),
        )
        .child(filter_chip(
            crate::i18n::t("导出 CSV"),
            false,
            "members-export",
            Box::new(|this: &mut DiscordApp, _, cx| this.export_members_csv(cx)),
            cx,
        ))
        .child(filter_chip(
            crate::i18n::t("导出审核备注"),
            false,
            "members-export-notes",
            Box::new(|this: &mut DiscordApp, _, cx| this.copy_server_member_notes_csv(cx)),
            cx,
        ))
        .child(filter_chip(
            crate::i18n::t("清理旧备注"),
            false,
            "members-prune-notes",
            Box::new(|this: &mut DiscordApp, window, cx| {
                this.open_member_notes_prune(window, cx)
            }),
            cx,
        ));
    if !query.is_empty() {
        search = search.child(
            div()
                .w(px(22.))
                .h(px(22.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .text_color(rgb(palette::text_dim()))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::X, Size::XSmall))
                .id("member-search-clear")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.clear_member_search(window, cx);
                })),
        );
    }

    // 筛选条：全部 / 每个角色 / 无角色，各带人数。
    let mut filters = h_flex().flex_wrap().gap_2();
    filters = filters.child(filter_chip(
        if crate::i18n::is_en() {
            format!("All {}", app.member_count_of(&MemberFilter::All))
        } else {
            format!("全部 {}", app.member_count_of(&MemberFilter::All))
        },
        app.member_filter == MemberFilter::All,
        "member-filter-all",
        Box::new(|this: &mut DiscordApp, _, cx| {
            this.set_member_filter(MemberFilter::All, cx);
        }),
        cx,
    ));
    for (index, role) in app.roles.iter().enumerate() {
        let name = role.name.clone();
        let selected = app.member_filter == MemberFilter::Role(name.clone());
        let count = app.member_count_of(&MemberFilter::Role(name.clone()));
        let target = name.clone();
        filters = filters.child(filter_chip(
            format!("{name} {count}"),
            selected,
            format!("member-filter-role-{index}"),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_member_filter(MemberFilter::Role(target.clone()), cx);
            }),
            cx,
        ));
    }
    filters = filters.child(filter_chip(
        if crate::i18n::is_en() {
            format!("No role {}", app.member_count_of(&MemberFilter::NoRole))
        } else {
            format!("无角色 {}", app.member_count_of(&MemberFilter::NoRole))
        },
        app.member_filter == MemberFilter::NoRole,
        "member-filter-none",
        Box::new(|this: &mut DiscordApp, _, cx| {
            this.set_member_filter(MemberFilter::NoRole, cx);
        }),
        cx,
    ));
    let recent_label = if crate::i18n::is_en() {
        format!("New (7d) {}", app.member_count_of(&MemberFilter::Recent))
    } else {
        format!("新成员（7 天） {}", app.member_count_of(&MemberFilter::Recent))
    };
    filters = filters.child(filter_chip(
        recent_label,
        app.member_filter == MemberFilter::Recent,
        "member-filter-recent",
        Box::new(|this: &mut DiscordApp, _, cx| {
            this.set_member_filter(MemberFilter::Recent, cx);
        }),
        cx,
    ));
    let long_label = if crate::i18n::is_en() {
        format!("Long-term (30d) {}", app.member_count_of(&MemberFilter::LongTerm))
    } else {
        format!("老成员（30 天） {}", app.member_count_of(&MemberFilter::LongTerm))
    };
    filters = filters.child(filter_chip(
        long_label,
        app.member_filter == MemberFilter::LongTerm,
        "member-filter-long",
        Box::new(|this: &mut DiscordApp, _, cx| {
            this.set_member_filter(MemberFilter::LongTerm, cx);
        }),
        cx,
    ));
    filters = filters.child(filter_chip(
        crate::i18n::t("默认排序"),
        app.member_sort == MemberSort::Default,
        "member-sort-default",
        Box::new(|this: &mut DiscordApp, _, cx| {
            this.set_member_sort(MemberSort::Default, cx);
        }),
        cx,
    ));
    filters = filters.child(filter_chip(
        crate::i18n::t("最近加入"),
        app.member_sort == MemberSort::Recent,
        "member-sort-recent",
        Box::new(|this: &mut DiscordApp, _, cx| {
            this.set_member_sort(MemberSort::Recent, cx);
        }),
        cx,
    ));

    // 成员行：头像 + 昵称/原名 + 角色 badge + 加入时间 + 三个操作。
    let mut rows = v_flex().w_full().gap(px(2.));
    if visible.is_empty() {
        rows = rows.child(
            h_flex()
                .w_full()
                .py(px(24.))
                .justify_center()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(if total == 0 {
                    "服务器里还没有成员"
                } else {
                    "没有匹配的成员，换个关键词或筛选试试"
                }),
        );
    }
    for &index in &visible {
        let Some(member) = app.members.get(index) else {
            continue;
        };
        let name = member.name.to_string();
        let nick_name = name.clone();
        let kick_name = name.clone();
        let ban_name = name.clone();
        let aliased = member.nick.is_some();

        let mut title_row = h_flex()
            .gap_2()
            .items_center()
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette::text_primary()))
                    .child(member.display().to_string()),
            );
        if aliased {
            title_row = title_row.child(
                div()
                    .flex_shrink_0()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(format!("@{name}")),
            );
        }
        if let Some(role) = member.role {
            title_row = title_row.child(
                h_flex()
                    .flex_shrink_0()
                    .h(px(18.))
                    .px_2()
                    .gap_1()
                    .items_center()
                    .rounded_full()
                    .bg(rgb(palette::bg_rail()))
                    .child(
                        div()
                            .w(px(6.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(rgb(app.role_color(role))),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(role.to_string()),
                    ),
            );
        }

        rows = rows.child(
            h_flex()
                .w_full()
                .items_center()
                .gap_3()
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .hover(|el| el.bg(rgb(palette::bg_rail())))
                .child(avatar(
                    member.name.chars().next().unwrap_or('?'),
                    member.color,
                    px(32.),
                    member.online,
                ))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(title_row)
                        .child(
                            h_flex()
                                .gap_1()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(member.joined_label())
                                .child("·")
                                .child(if member.online { "在线" } else { "离线" }),
                        ),
                )
                .child(icon_button(
                    IconName::Pen,
                    Size::XSmall,
                    px(28.),
                    format!("member-nick-{index}"),
                    false,
                    Box::new(move |this: &mut DiscordApp, window, cx| {
                        this.open_member_nick(nick_name.clone(), window, cx);
                    }),
                    cx,
                ))
                .child(danger_icon_button(
                    IconName::UserMinus,
                    Size::XSmall,
                    px(28.),
                    format!("member-kick-{index}"),
                    Box::new(move |this: &mut DiscordApp, _, cx| {
                        this.kick_member(&kick_name, cx);
                    }),
                    cx,
                ))
                .child(danger_icon_button(
                    IconName::Ban,
                    Size::XSmall,
                    px(28.),
                    format!("member-ban-{index}"),
                    Box::new(move |this: &mut DiscordApp, _, cx| {
                        this.ban_member(&ban_name, cx);
                    }),
                    cx,
                )),
        );
    }

    // 封禁列表：一行一条，右侧撤销。
    let mut ban_rows = v_flex().w_full().gap(px(2.));
    if app.bans.is_empty() {
        ban_rows = ban_rows.child(
            h_flex()
                .w_full()
                .py(px(16.))
                .justify_center()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有被封禁的用户")),
        );
    }
    for (index, ban) in app.bans.iter().enumerate() {
        let target = ban.name.clone();
        ban_rows = ban_rows.child(
            h_flex()
                .w_full()
                .items_center()
                .gap_3()
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .hover(|el| el.bg(rgb(palette::bg_rail())))
                .child(avatar(
                    ban.name.chars().next().unwrap_or('?'),
                    0x80848e,
                    px(28.),
                    false,
                ))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(ban.name.clone()),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(ban.reason_label().to_string())
                                .child("·")
                                .child(ban.time_label())
                                .child("·")
                                .child(format!("by {}", ban.by)),
                        ),
                )
                .child(
                    div()
                        .h(px(26.))
                        .px_2()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_link()))
                        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                        .child(crate::i18n::t("撤销封禁"))
                        .id(format!("member-unban-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.unban_member(&target, cx);
                        })),
                ),
        );
    }

    shell(
        "成员",
        "搜索、改昵称、移出或封禁成员；封禁记录只在本机留存，可随时撤销。",
    )
    .child(
        card()
            .child(search)
            .child(filters)
            .when(app.member_notes_batch_notice.is_some(), |el| {
                el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::accent()))
                        .child(
                            app.member_notes_batch_notice
                                .clone()
                                .unwrap_or_default(),
                        ),
                )
            })
            .child(rows),
    )
    .child(
        card()
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(crate::i18n::t("封禁列表")),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_muted()))
                            .child(if crate::i18n::is_en() {
                                format!("{} banned", app.bans.len())
                            } else {
                                format!("{} 人", app.bans.len())
                            }),
                    ),
            )
            .child(ban_rows),
    )
}

// ---------------------------------------------------------------------------
// 服务器加成
// ---------------------------------------------------------------------------

/// 三个等级的门槛与特权。门槛复用 `BOOST_TIERS`，改数值只改一处。
const BOOST_PERKS: [(u32, &str, [&str; 3]); 3] = [
    (
        BOOST_TIERS[0],
        "等级 1",
        ["自定义服务器邀请链接", "128 kbps 语音音质", "50 个自定义表情槽位"],
    ),
    (
        BOOST_TIERS[1],
        "等级 2",
        ["1080p 60fps 画面分享", "服务器横幅与背景", "100 个自定义表情槽位"],
    ),
    (
        BOOST_TIERS[2],
        "等级 3",
        ["384 kbps 语音音质", "动画服务器图标", "无限自定义表情槽位"],
    ),
];

fn boost(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let boost = app.active_boost();
    let count = boost.count();
    let level = boost.level();
    let remaining = boost.remaining();
    let mine = boost.boosted_by("你");

    let next_text = if crate::i18n::is_en() {
        match remaining {
            Some(left) => format!("{left} more boosts to level {}", level + 1),
            None => "Max level reached — thanks to every booster".to_string(),
        }
    } else {
        match remaining {
            Some(left) => format!("再 {left} 次加成升到等级 {}", level + 1),
            None => "已经是最高等级，感谢每一位加成者".to_string(),
        }
    };
    let bar = div()
        .relative()
        .w_full()
        .h(px(8.))
        .rounded(px(4.))
        .bg(rgb(palette::bg_divider()))
        .child(
            div()
                .w(relative(boost.progress().clamp(0.0, 1.0)))
                .h_full()
                .rounded(px(4.))
                .bg(rgb(palette::accent())),
        );

    // 主按钮：没加成时显示「加成此服务器」，已加成时可撤销。
    let (label, bg, fg) = if mine {
        ("撤销我的加成", palette::bg_channel_selected(), palette::text_primary())
    } else {
        ("加成此服务器", palette::accent(), palette::WHITE)
    };
    let toggle = div()
        .flex_shrink_0()
        .h(px(36.))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .bg(rgb(bg))
        .hover(|el| el.opacity(0.9))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(fg))
        .child(crate::i18n::t(label))
        .id("boost-toggle")
        .on_click(cx.listener(|this, _, _, cx| this.toggle_boost(cx)));

    let mut page = shell(
        "加成",
        "成员用加成把服务器升到更高等级，解锁更好的音质、画质与表情槽位。",
    );

    if let Some(notice) = app.boost_notice.clone() {
        page = page.child(
            h_flex()
                .w_full()
                .px_3()
                .h(px(32.))
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .border_1()
                .border_color(rgb(palette::accent()))
                .text_size(px(12.))
                .text_color(rgb(palette::text_primary()))
                .child(ico(IconName::Sparkles, Size::XSmall).text_color(rgb(palette::accent())))
                .child(div().flex_1().child(notice))
                .child(
                    div()
                        .w(px(18.))
                        .h(px(18.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                        .child(ico(IconName::X, Size::XSmall))
                        .id("boost-notice-close")
                        .on_click(cx.listener(|this, _, _, cx| this.dismiss_boost_notice(cx))),
                ),
        );
    }

    // 等级总览：大数字 + 进度条 + 加成按钮。
    page = page.child(
        div()
            .w_full()
            .p(px(20.))
            .rounded(px(10.))
            .bg(rgb(palette::bg_reaction_mine()))
            .child(
                h_flex()
                    .gap_4()
                    .items_center()
                    .child(
                        div()
                            .w(px(56.))
                            .h(px(56.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(16.))
                            .bg(rgb(palette::accent()))
                            .child(
                                ico(IconName::Sparkles, Size::Large)
                                    .text_color(rgb(palette::WHITE)),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(18.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(palette::text_primary()))
                                            .child(if crate::i18n::is_en() {
                                            format!("Level {level}")
                                        } else {
                                            format!("等级 {level}")
                                        }),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py(px(1.))
                                            .rounded(px(10.))
                                            .bg(rgb(palette::accent()))
                                            .text_size(px(11.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(palette::WHITE))
                                            .child(if crate::i18n::is_en() {
                                                format!("{count} boosts")
                                            } else {
                                                format!("{count} 次加成")
                                            }),
                                    ),
                            )
                            .child(bar)
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(next_text),
                            ),
                    )
                    .child(toggle),
            ),
    );

    // 三级特权：已达成的卡片用品牌色描边并列出已解锁。
    let mut tiers = h_flex().w_full().gap_3();
    for (threshold, title, perks) in BOOST_PERKS.iter() {
        let reached = count >= *threshold;
        let left = threshold.saturating_sub(count);
        let mut list = v_flex().gap_1();
        for perk in perks.iter() {
            list = list.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        ico(
                            if reached {
                                IconName::Check
                            } else {
                                IconName::Circle
                            },
                            Size::XSmall,
                        )
                        .text_color(rgb(if reached {
                            palette::success()
                        } else {
                            palette::text_dim()
                        })),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(if reached {
                                palette::text_secondary()
                            } else {
                                palette::text_muted()
                            }))
                            .child(*perk),
                    ),
            );
        }

        tiers = tiers.child(
            v_flex()
                .flex_1()
                .p(px(14.))
                .gap_3()
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .border_1()
                .border_color(rgb(if reached {
                    palette::accent()
                } else {
                    palette::border_default()
                }))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(*title),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(if crate::i18n::is_en() {
                                    format!("{threshold} boosts")
                                } else {
                                    format!("{threshold} 次加成")
                                }),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(if reached {
                            palette::success()
                        } else {
                            palette::text_dim()
                        }))
                        .child(if crate::i18n::is_en() {
                            if reached {
                                "Unlocked".to_string()
                            } else {
                                format!("{left} more")
                            }
                        } else if reached {
                            "已解锁".to_string()
                        } else {
                            format!("还差 {left} 次")
                        }),
                )
                .child(list),
        );
    }
    page = page.child(tiers);

    // 加成者列表。
    let mut people = h_flex().flex_wrap().gap_2();
    for booster in boost.boosters.iter() {
        let letter = booster
            .name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .next()
            .unwrap_or('?');
        people = people.child(
            h_flex()
                .w(px(160.))
                .gap_2()
                .items_center()
                .px_2()
                .py(px(6.))
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(avatar(letter, booster.color, px(28.), true))
                .child(
                    v_flex()
                        .min_w_0()
                        .gap(px(1.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(palette::text_primary()))
                                .child(booster.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(booster.time_label()),
                        ),
                ),
        );
    }
    if count == 0 {
        people = people.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t("还没有人加成，服务器停在等级 0。")),
        );
    }

    page.child(
        v_flex()
            .w_full()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(crate::i18n::t("加成者")),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_muted()))
                            .child(if crate::i18n::is_en() {
                                format!("{count} total")
                            } else {
                                format!("共 {count} 人次")
                            }),
                    ),
            )
            .child(people)
            .child(hint("Demo 里只有你能加成或撤销，其他人是种子数据。")),
    )
}


fn reports(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell("举报", "成员提交的举报会进入这里，处置结果会通知举报人。");
    page = page.child(
        h_flex()
            .w_full()
            .gap_2()
            .items_center()
            .child(filter_chip(
                "待处理",
                app.reports_filter == "pending",
                "reports-filter-pending",
                Box::new(|this, _, cx| this.set_reports_filter("pending", cx)),
                cx,
            ))
            .child(filter_chip(
                "全部",
                app.reports_filter == "all",
                "reports-filter-all",
                Box::new(|this, _, cx| this.set_reports_filter("all", cx)),
                cx,
            ))
            .child(
                <Input as Sizable>::with_size(Input::new(&app.reports_search), Size::Small)
                    .w(px(200.)),
            ),
    );
    if let Some(notice) = &app.reports_notice {
        page = page.child(
            div()
                .w_full()
                .px(px(16.))
                .py(px(12.))
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(notice.clone()),
        );
    }
    let report_query = app.reports_search.read(cx).value().trim().to_lowercase();
    let visible_reports: Vec<(usize, &crate::net::dto::ReportDto)> = app
        .server_reports
        .iter()
        .enumerate()
        .filter(|(_, report)| {
            crate::app::report_matches_query(
                &report.reporter,
                &report.reason,
                &report.detail,
                &report_query,
            )
        })
        .collect();
    if app.server_reports.is_empty() {
        page = page.child(card().child(hint("没有符合条件的举报")));
        return page;
    }
    if visible_reports.is_empty() {
        page = page.child(card().child(hint("没有匹配的举报")));
        return page;
    }
    for (index, report) in visible_reports {
        let id = report.id.clone();
        let pending = report.status == "pending";
        let is_message = report.target_kind == "message";
        let mut card_body = v_flex()
            .gap_1()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(format!(
                                "{} · {}",
                                match report.target_kind.as_str() {
                                    "message" => "消息",
                                    "user" => "用户",
                                    _ => "服务器",
                                },
                                report.status
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(if crate::i18n::is_en() {
                                format!(
                                    "Reporter {} · {} reports",
                                    report.reporter, report.count
                                )
                            } else {
                                format!("举报人 {} · {} 次", report.reporter, report.count)
                            }),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(rgb(palette::text_primary()))
                    .child(if crate::i18n::is_en() {
                        format!("Reason: {}", report.reason)
                    } else {
                        format!("原因：{}", report.reason)
                    }),
            );
        if !report.detail.is_empty() {
            card_body = card_body.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(report.detail.clone()),
            );
        }
        if pending {
            let resolve_id = id.clone();
            let delete_id = id.clone();
            let reject_id = id.clone();
            let escalate_id = id.clone();
            card_body = card_body.child(
                h_flex()
                    .gap_2()
                    .child(report_action_button(
                        "解决",
                        true,
                        "report-resolve",
                        Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                            this.act_on_report(resolve_id.clone(), "resolve", false, cx);
                        }),
                        cx,
                    ))
                    .when(is_message, |el| {
                        el.child(report_action_button(
                            "解决并删除消息",
                            false,
                            "report-resolve-delete",
                            Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                                this.act_on_report(delete_id.clone(), "resolve", true, cx);
                            }),
                            cx,
                        ))
                    })
                    .child(report_action_button(
                        "驳回",
                        false,
                        "report-reject",
                        Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                            this.act_on_report(reject_id.clone(), "reject", false, cx);
                        }),
                        cx,
                    ))
                    .child(report_action_button(
                        "升级",
                        false,
                        "report-escalate",
                        Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                            this.act_on_report(escalate_id.clone(), "escalate", false, cx);
                        }),
                        cx,
                    )),
            );
        }
        let _ = index;
        page = page.child(card().child(card_body));
    }
    page
}


fn report_action_button(
    label: &'static str,
    primary: bool,
    id: &'static str,
    handler: Box<crate::ui::widgets::ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> Stateful<Div> {
    div()
        .h(px(30.))
        .px_3()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(rgb(if primary {
            palette::accent()
        } else {
            palette::bg_channel_hover()
        }))
        .text_color(rgb(if primary {
            palette::WHITE
        } else {
            palette::text_secondary()
        }))
        .hover(|el| el.opacity(0.9))
        .id(id)
        .on_click(cx.listener(move |this, _, window, cx| handler(this, window, cx)))
        .child(label)
}


fn retention_row(
    label: &'static str,
    hint: &'static str,
    value: u32,
    field: &'static str,
    cx: &mut Context<DiscordApp>,
) -> Div {
    h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_primary()))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(hint),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(64.))
                        .text_size(px(12.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(if crate::i18n::is_en() {
                            format!("{value} days")
                        } else {
                            format!("{value} 天")
                        }),
                )
                .child(danger_icon_button(
                    IconName::Minus,
                    Size::XSmall,
                    px(24.),
                    format!("retention-{field}-minus"),
                    Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                        this.bump_retention(field, -30);
                        cx.notify();
                    }),
                    cx,
                ))
                .child(danger_icon_button(
                    IconName::Plus,
                    Size::XSmall,
                    px(24.),
                    format!("retention-{field}-plus"),
                    Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                        this.bump_retention(field, 30);
                        cx.notify();
                    }),
                    cx,
                )),
        )
}

fn retention(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell(
        "保留与法务",
        "设置消息/附件/审计日志的保留天数；法务持有中的内容不会被保留策略或审核删除。",
    );
    if let Some(notice) = &app.retention_notice {
        page = page.child(
            div()
                .w_full()
                .px(px(16.))
                .py(px(12.))
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(notice.clone()),
        );
    }
    page = page.child(
        card()
            .child(hint("0 表示不自动清理。"))
            .child(retention_row(
                "消息保留",
                "超过天数的消息会被清理任务删除",
                app.retention_message_days,
                "message",
                cx,
            ))
            .child(retention_row(
                "附件保留",
                "孤儿附件与过期附件文件",
                app.retention_attachment_days,
                "attachment",
                cx,
            ))
            .child(retention_row(
                "审计日志保留",
                "后台审核日志的保留窗口",
                app.retention_audit_days,
                "audit",
                cx,
            ))
            .child(
                h_flex()
                    .w_full()
                    .justify_end()
                    .child(report_action_button(
                        "保存策略",
                        true,
                        "retention-save",
                        Box::new(|this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                            this.save_retention(cx);
                        }),
                        cx,
                    )),
            ),
    );

    let mut kind_row = h_flex().gap_2();
    for (kind, label) in [("message", "消息"), ("channel", "频道"), ("user", "用户")] {
        kind_row = kind_row.child(filter_chip(
            label,
            app.hold_kind == kind,
            match kind {
                "message" => "hold-kind-message",
                "channel" => "hold-kind-channel",
                _ => "hold-kind-user",
            },
            Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                this.set_hold_kind(kind, cx);
            }),
            cx,
        ));
    }

    let hold_query = app.legal_holds_search.read(cx).value().trim().to_lowercase();
    let visible_holds: Vec<&crate::net::dto::LegalHoldDto> = app
        .legal_holds
        .iter()
        .filter(|hold| {
            crate::app::legal_hold_matches(
                &hold.target_kind,
                &hold.target_id,
                &hold.note,
                &hold_query,
            )
        })
        .collect();
    let no_hold_match = !app.legal_holds.is_empty() && visible_holds.is_empty();
    let mut holds = v_flex().gap_2();
    if app.legal_holds.is_empty() {
        holds = holds.child(hint("当前没有法务持有"));
    } else if no_hold_match {
        holds = holds.child(hint("没有匹配的法务持有。"));
    }
    for hold in visible_holds {
        let id = hold.id.clone();
        holds = holds.child(
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .justify_between()
                .p_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgb(palette::text_primary()))
                                .child(format!("{} · {}", hold.target_kind, hold.target_id)),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(if hold.note.is_empty() {
                                    crate::i18n::t("无备注").to_string()
                                } else {
                                    hold.note.clone()
                                }),
                        ),
                )
                .child(report_action_button(
                    "解除",
                    false,
                    "legal-hold-delete",
                    Box::new(move |this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                        this.delete_legal_hold(id.clone(), cx);
                    }),
                    cx,
                )),
        );
    }

    page.child(
        card()
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::text_primary()))
                    .child(crate::i18n::t("法务持有")),
            )
            .child(hint("持有期间对应内容不会被删除；需要 MANAGE_SERVER。"))
            .child(
                <Input as Sizable>::with_size(Input::new(&app.legal_holds_search), Size::Small)
                    .w_full(),
            )
            .child(kind_row)
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .child(
                        <Input as Sizable>::with_size(
                            Input::new(&app.hold_target_input),
                            Size::Small,
                        )
                        .w_full(),
                    )
                    .child(
                        <Input as Sizable>::with_size(Input::new(&app.hold_note_input), Size::Small)
                            .w_full(),
                    )
                    .child(report_action_button(
                        "添加",
                        true,
                        "legal-hold-create",
                        Box::new(|this: &mut DiscordApp, _: &mut Window, cx: &mut Context<DiscordApp>| {
                            this.create_legal_hold(cx);
                        }),
                        cx,
                    )),
            )
            .child(holds),
    )
}

fn automod_trigger_chip(
    label: &'static str,
    active: bool,
    trigger: &'static str,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    div()
        .h(px(28.))
        .px_3()
        .flex()
        .items_center()
        .rounded_full()
        .bg(rgb(if active {
            palette::accent()
        } else {
            palette::bg_rail()
        }))
        .text_size(px(11.))
        .text_color(rgb(if active {
            palette::WHITE
        } else {
            palette::text_secondary()
        }))
        .id(format!("automod-trigger-{trigger}"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_automod_trigger(trigger, cx);
        }))
        .child(label)
}

fn app_permission_label(permission: &str) -> &str {
    match permission {
        "VIEW_CHANNEL" => "查看频道",
        "SEND_MESSAGES" => "发送消息",
        "READ_MESSAGE_HISTORY" => "读取历史",
        "EMBED_LINKS" => "嵌入链接",
        "ATTACH_FILES" => "上传附件",
        "ADD_REACTIONS" => "添加反应",
        "MANAGE_MESSAGES" => "管理消息",
        "MANAGE_SERVER" => "管理服务器",
        "CONNECT" => "连接语音",
        "SPEAK" => "语音说话",
        "USE_APPLICATION_COMMANDS" => "使用命令",
        _ => permission,
    }
}

fn automod_holiday_chip(
    label: &'static str,
    active: bool,
    mode: &'static str,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    div()
        .h(px(26.))
        .px_3()
        .flex()
        .items_center()
        .rounded_full()
        .bg(rgb(if active {
            palette::accent()
        } else {
            palette::bg_rail()
        }))
        .text_size(px(11.))
        .text_color(rgb(if active {
            palette::WHITE
        } else {
            palette::text_secondary()
        }))
        .id(format!("automod-holiday-mode-{mode}"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_automod_holiday_mode(mode, cx);
        }))
        .child(label)
}

fn item_section_label(text: &'static str) -> Div {
    div()
        .pt_2()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(palette::text_secondary()))
        .child(text)
}

fn oncall_view_chip(
    label: &'static str,
    view: &'static str,
    active: bool,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    div()
        .h(px(22.))
        .px_2()
        .flex()
        .items_center()
        .rounded(px(4.))
        .bg(rgb(if active {
            palette::bg_channel_selected()
        } else {
            palette::bg_rail()
        }))
        .text_size(px(10.))
        .text_color(rgb(if active {
            palette::text_primary()
        } else {
            palette::text_muted()
        }))
        .id(format!("oncall-view-{view}"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_oncall_view(view, cx);
        }))
        .child(label)
}

fn oncall_stats_chip(
    label: &'static str,
    days: u32,
    active_days: u32,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    div()
        .h(px(22.))
        .px_2()
        .flex()
        .items_center()
        .rounded(px(4.))
        .bg(rgb(if days == active_days {
            palette::bg_channel_selected()
        } else {
            palette::bg_rail()
        }))
        .text_size(px(10.))
        .text_color(rgb(if days == active_days {
            palette::text_primary()
        } else {
            palette::text_muted()
        }))
        .id(format!("oncall-stats-{days}"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_oncall_stats_days(days, cx);
        }))
        .child(label)
}

fn duration_label(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    if crate::i18n::is_en() {
        if hours == 0 {
            format!("{rest} min")
        } else if rest == 0 {
            format!("{hours} h")
        } else {
            format!("{hours} h {rest} min")
        }
    } else if hours == 0 {
        format!("{rest} 分钟")
    } else if rest == 0 {
        format!("{hours} 小时")
    } else {
        format!("{hours} 小时 {rest} 分")
    }
}
