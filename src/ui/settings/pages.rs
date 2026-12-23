//! 设置页各分类内容：只渲染状态与发起业务调用，不持有自身状态。

use gpui_kit::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::{DiscordApp, DndSchedule, SettingsSection, ThemeChoice};
use crate::ui::{avatar, filter_chip, toggle_row};
use crate::ui::ico;
use crate::ui::theme::palette;

/// 可选的头像颜色（与服务器图标色板同一套取值）。
const AVATAR_COLORS: [u32; 8] = [
    0x5865f2, 0xeb459e, 0x57f287, 0xfaa61c, 0xf23f43, 0x00a8fc, 0x9b59b6, 0x1abc9c,
];

/// 分类内容分发。各页面函数统一返回 Div，避免分支类型不一致。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    match app.settings_section {
        SettingsSection::Account => account(app, cx),
        SettingsSection::Privacy => privacy(app, cx),
        SettingsSection::Appearance => appearance(app, cx),
        SettingsSection::ServerFolders => server_folders(app, cx),
        SettingsSection::VoiceVideo => voice_video(app, cx),
        SettingsSection::Notifications => notifications(app, cx),
        SettingsSection::TextImage => text_image(app, cx),
        SettingsSection::Keybinds => keybinds(),
        SettingsSection::Language => language(app, cx),
        SettingsSection::Data => data(app, cx),
        SettingsSection::Support => support(app, cx),
        SettingsSection::Developer => developer(app, cx),
        SettingsSection::AppReview => app_review(app, cx),
        SettingsSection::ServerReview => server_review(app, cx),
        SettingsSection::TemplateReview => template_review(app, cx),
        SettingsSection::OpsDashboard => ops_dashboard(app, cx),
    }
}

// ---------------------------------------------------------------------------
/// 自定义状态自动清除时长（分钟，0 = 永久）。
const STATUS_DURATIONS: [(&str, u32); 6] = [
    ("30 分钟", 30),
    ("1 小时", 60),
    ("4 小时", 240),
    ("24 小时", 1440),
    ("7 天", 10080),
    ("永不", 0),
];

/// 服务器文件夹可选颜色（与服务器图标色板一致）。
const FOLDER_COLORS: [u32; 8] = [
    0x5865F2, 0xEB459E, 0x57F287, 0xFAA61C, 0xF23F43, 0x00A8FC, 0x9B59B6, 0x1ABC9C,
];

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
                        .child(crate::i18n::t(title)),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t(desc)),
                ),
        )
}

fn group(title: &'static str) -> Div {
    div()
        .pt(px(8.))
        .child(crate::ui::section_label(crate::i18n::t(title)))
}

fn info_row(label: &'static str, value: impl Into<SharedString>) -> Div {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(palette::text_secondary()))
                .child(crate::i18n::t(label)),
        )
        .child(
            div()
                .max_w(px(460.))
                .text_size(px(14.))
                .text_color(rgb(palette::text_primary()))
                .truncate()
                .child(value.into()),
        )
}

fn note_row(text: &'static str) -> Div {
    h_flex()
        .w_full()
        .gap(px(8.))
        .px(px(16.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .text_size(px(12.))
        .text_color(rgb(palette::text_muted()))
        .child(ico(IconName::Info, Size::XSmall))
        .child(crate::i18n::t(text))
}

type ClickHandler = dyn Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>) + 'static;

fn small_button(
    symbol: &'static str,
    id: String,
    handler: Box<ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> Stateful<Div> {
    div()
        .w(px(26.))
        .h(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .bg(rgb(palette::bg_channel_hover()))
        .text_size(px(14.))
        .text_color(rgb(palette::text_primary()))
        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
        .child(crate::i18n::t(symbol))
        .id(id)
        .on_click(cx.listener(move |this, _, window, cx| {
            handler(this, window, cx);
            cx.notify();
        }))

}

/// 音量行：进度条 + 加减按钮，每次调整 5%。
fn volume_row(
    label: &'static str,
    value: u8,
    dec_id: String,
    inc_id: String,
    dec: Box<ClickHandler>,
    inc: Box<ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> Div {
    let width = 160.0;
    let fill = width * value as f32 / 100.0;

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            v_flex()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t(label)),
                )
                .child(
                    div()
                        .w(px(width))
                        .h(px(6.))
                        .rounded_full()
                        .bg(rgb(palette::bg_toolbar_hover()))
                        .child(
                            div()
                                .w(px(fill))
                                .h(px(6.))
                                .rounded_full()
                                .bg(rgb(palette::accent())),
                        ),
                ),
        )
        .child(
            h_flex()
                .items_center()
                .gap(px(8.))
                .child(small_button("−", dec_id, dec, cx))
                .child(
                    h_flex()
                        .w(px(38.))
                        .justify_center()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(format!("{value}%")),
                )
                .child(small_button("+", inc_id, inc, cx)),
        )
}

// ---------------------------------------------------------------------------
// 各分类页面
// ---------------------------------------------------------------------------

fn account(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    // 头像颜色：与服务器图标色板同源的一套固定取值。
    let mut swatches = h_flex().gap_2();
    for (index, value) in AVATAR_COLORS.iter().enumerate() {
        let selected = *value == app.me.color;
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
                .id(format!("account-color-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_avatar_color(picked, cx);
                })),
        );
    }

    let mut page = shell("账户", "管理你的个人信息与资料展示，改动保存后立刻反映到侧栏用户栏。");
    page = page.child(group("资料预览")).child(
        h_flex()
            .w_full()
            .gap(px(16.))
            .items_center()
            .px(px(16.))
            .py(px(20.))
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(avatar(app.me.initial(), app.me.color, px(72.), false))
            .child(
                v_flex()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(app.me.display_name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_muted()))
                            .child(app.me.username.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(rgb(palette::text_secondary()))
                            .child(if app.me.bio.is_empty() {
                                "还没有填写「关于我」".to_string()
                            } else {
                                app.me.bio.clone()
                            }),
                    )
                    .when(!app.me.custom_status.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(palette::accent()))
                                .child(app.me.custom_status.clone()),
                        )
                    })
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .items_center()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_muted()))
                            .child(
                                div()
                                    .w(px(8.))
                                    .h(px(8.))
                                    .rounded_full()
                                    .bg(rgb(app.my_status.color())),
                            )
                            .child(app.my_status.label()),
                    ),
            ),
    );

    page = page
        .child(group("头像颜色"))
        .child(swatches)
        .child(group("账户信息"))
        .child(form_field(
            "显示名称",
            "显示在消息、用户栏与资料卡上；留空会保存失败",
            <Input as Sizable>::with_size(Input::new(&app.account_name_input), Size::Small).w_full(),
        ))
        .child(form_field(
            "用户名",
            "全局唯一，好友可以通过用户名找到你",
            <Input as Sizable>::with_size(Input::new(&app.account_username_input), Size::Small)
                .w_full(),
        ))
        .child(form_field(
            "邮箱",
            "用于登录与通知，不会公开展示",
            <Input as Sizable>::with_size(Input::new(&app.account_email_input), Size::Small)
                .w_full(),
        ))
        .child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(if app.email_verified {
                                    "邮箱已验证"
                                } else {
                                    "邮箱尚未验证"
                                }),
                        )
                        .child(
                            div()
                                .px_2()
                                .h(px(26.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(if app.email_verified {
                                    rgb(palette::bg_rail())
                                } else {
                                    rgb(palette::accent())
                                })
                                .text_size(px(11.))
                                .text_color(if app.email_verified {
                                    rgb(palette::text_dim())
                                } else {
                                    rgb(palette::WHITE)
                                })
                                .id("account-send-verify")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.send_email_verification(cx)
                                }))
                                .child(if app.email_verified {
                                    "已验证"
                                } else {
                                    "发送验证邮件"
                                }),
                        ),
                )
                .when(!app.email_verified, |el| {
                    el.child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                <Input as Sizable>::with_size(
                                    Input::new(&app.email_token_input),
                                    Size::Small,
                                )
                                .flex_1(),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .h(px(28.))
                                    .flex()
                                    .items_center()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_primary()))
                                    .id("account-verify-email")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.verify_email_code(cx)
                                    }))
                                    .child(crate::i18n::t("验证")),
                            ),
                    )
                })
                .when(app.email_verify_notice.is_some(), |el| {
                    el.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(app.email_verify_notice.clone().unwrap_or_default()),
                    )
                }),
        )
        .child(form_field(
            "关于我",
            "一句话介绍，显示在资料卡上",
            <Input as Sizable>::with_size(Input::new(&app.account_bio_input), Size::Small).w_full(),
        ))
        .child(
            form_field(
                "自定义状态",
                "显示在好友列表、成员列表与资料卡上；留空即清除",
                <Input as Sizable>::with_size(Input::new(&app.account_status_input), Size::Small)
                    .w_full(),
            )
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_1()
                    .children(STATUS_DURATIONS.iter().enumerate().map(
                        |(index, (label, minutes))| {
                            let value = *minutes;
                            filter_chip(
                                crate::i18n::t(label),
                                app.custom_status_duration == Some(value),
                                format!("status-duration-{index}"),
                                Box::new(move |this, _, cx| {
                                    this.set_custom_status_duration(value, cx)
                                }),
                                cx,
                            )
                        },
                    )),
            )
            .child({
                let custom_active = app.custom_status_duration.is_some_and(|minutes| {
                    minutes > 0
                        && !STATUS_DURATIONS
                            .iter()
                            .any(|(_, preset)| *preset == minutes)
                });
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .w(px(180.))
                            .child(<Input as Sizable>::with_size(
                                Input::new(&app.custom_status_custom_input),
                                Size::Small,
                            )
                            .w_full()),
                    )
                    .child(filter_chip(
                        crate::i18n::t("应用自定义"),
                        custom_active,
                        "status-duration-custom",
                        Box::new(|this, _, cx| this.apply_custom_status_minutes(cx)),
                        cx,
                    ))
                    .child(filter_chip(
                        crate::i18n::t("清除状态"),
                        false,
                        "status-clear",
                        Box::new(|this, window, cx| this.clear_custom_status(window, cx)),
                        cx,
                    ))
            })
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_muted()))
                    .child(crate::i18n::t(
                        "不选择则保留当前过期时间；选择「永不」取消自动清除。",
                    )),
            )
            .when(app.me.custom_status_expires_at.is_some(), |el| {
                el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::accent()))
                        .child(crate::i18n::t("当前状态已设置自动清除")),
                )
            }),
        )
        .child(info_row("手机号", "已绑定 · 不可修改（演示）"));

    let mut actions = h_flex().w_full().gap_2().items_center();
    actions = actions.child(action_button(
        "保存改动",
        true,
        "account-save",
        Box::new(|this, _, cx| this.save_account(cx)),
        cx,
    ));
    actions = actions.child(action_button(
        "重置",
        false,
        "account-reset",
        Box::new(|this, window, cx| this.reset_account_form(window, cx)),
        cx,
    ));
    if app.is_online() {
        actions = actions.child(action_button(
            "退出登录",
            false,
            "account-logout",
            Box::new(|this, _, cx| this.logout(cx)),
            cx,
        ));
    }
    if let Some(notice) = app.account_notice {
        actions = actions.child(
            div()
                .text_size(px(12.))
                .text_color(if notice == "已保存" {
                    rgb(palette::success())
                } else {
                    rgb(palette::text_muted())
                })
                .child(notice),
        );
    }

    page.child(actions)
        .child(note_row("资料只保存在内存里，重启应用会恢复初始值。"))
}

fn privacy(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell("隐私与安全", "控制谁可以与你互动以及你分享的信息。");
    page = page.child(group("互动")).child(toggle_row(
        "允许 @提及",
        "被提及时在消息中高亮显示你的名字。",
        app.mention_pings,
        "settings-privacy-mentions",
        Box::new(|this, _, _| this.toggle_mention_pings()),
        cx,
    ));
    page = page.child(toggle_row(
        "私信通知",
        "收到新私信时显示系统通知。",
        app.notifications_on,
        "settings-privacy-dm-notify",
        Box::new(|this, _, _| this.toggle_notifications()),
        cx,
    ));
    if let Some(note) = &app.security_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(note.clone()),
        );
    }

    // ---- 已登录设备 ----
    let session_query = app
        .security_sessions_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_sessions: Vec<(usize, &crate::net::dto::SessionInfoDto)> = app
        .security_sessions
        .iter()
        .enumerate()
        .filter(|(_, session)| {
            crate::app::security_session_matches_query(
                &session.device,
                &session.ip,
                &session_query,
            )
        })
        .collect();
    let mut sessions = v_flex().gap(px(8.));
    if app.security_sessions.is_empty() {
        sessions = sessions.child(note_row(crate::i18n::t("正在加载，或当前没有其它会话。")));
    } else if visible_sessions.is_empty() {
        sessions = sessions.child(note_row("没有匹配的已登录设备。"));
    }
    for (index, session) in visible_sessions {
        let session_id = session.id.clone();
        let device = if session.device.trim().is_empty() {
            "未知设备".to_string()
        } else {
            session.device.chars().take(60).collect()
        };
        sessions = sessions.child(
            h_flex()
                .justify_between()
                .items_center()
                .px_3()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    v_flex()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(device),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(format!("{} · {}", session.ip, session.created_at)),
                        ),
                )
                .child(small_button(
                    "撤销",
                    format!("security-session-{index}"),
                    Box::new(move |this, _, cx| {
                        this.revoke_security_session(session_id.clone(), cx)
                    }),
                    cx,
                )),
        );
    }
    page = page
        .child(group("已登录设备"))
        .child(
            <Input as Sizable>::with_size(Input::new(&app.security_sessions_search), Size::Small)
                .w_full(),
        )
        .child(sessions)
        .child(
        h_flex().w_full().justify_end().child(small_button(
            "退出全部设备",
            "security-logout-all".into(),
            Box::new(|this, _, cx| this.logout_everywhere(cx)),
            cx,
        )),
    );

    // ---- 修改密码 ----
    page = page.child(group("修改密码")).child(
        v_flex()
            .gap(px(8.))
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .child(<Input as Sizable>::with_size(
                                Input::new(&app.old_password_edit),
                                Size::Small,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(<Input as Sizable>::with_size(
                                Input::new(&app.new_password_edit),
                                Size::Small,
                            )),
                    )
                    .child(small_button(
                        "保存",
                        "security-password-save".into(),
                        Box::new(|this, window, cx| this.change_account_password(window, cx)),
                        cx,
                    )),
            )
            .child(note_row("修改密码会撤销其它设备会话。")),
    );

    // ---- 双因素认证 ----
    let mut twofa = v_flex().gap(px(8.));
    if app.twofa_enabled {
        twofa = twofa
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::success()))
                    .child(crate::i18n::t("已启用：登录时需要 TOTP 验证码")),
            )
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(220.))
                            .child(<Input as Sizable>::with_size(
                                Input::new(&app.twofa_code_edit),
                                Size::Small,
                            )),
                    )
                    .child(small_button(
                        "关闭 2FA",
                        "security-2fa-disable".into(),
                        Box::new(|this, window, cx| this.disable_two_factor(window, cx)),
                        cx,
                    )),
            );
    } else if let Some((secret, url)) = &app.twofa_secret {
        twofa = twofa
            .child(note_row("用验证器录入下面的密钥（或打开 otpauth 链接），再输入 6 位验证码。"))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_link()))
                    .child(if crate::i18n::is_en() {
                        format!("Secret: {secret}")
                    } else {
                        format!("密钥：{secret}")
                    }),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_dim()))
                    .child(url.clone()),
            )
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(220.))
                            .child(<Input as Sizable>::with_size(
                                Input::new(&app.twofa_code_edit),
                                Size::Small,
                            )),
                    )
                    .child(small_button(
                        "启用",
                        "security-2fa-enable".into(),
                        Box::new(|this, window, cx| this.enable_two_factor(window, cx)),
                        cx,
                    )),
            );
    } else {
        twofa = twofa.child(small_button(
            "开始设置 2FA",
            "security-2fa-setup".into(),
            Box::new(|this, _, cx| this.start_two_factor(cx)),
            cx,
        ));
    }
    if !app.recovery_codes.is_empty() {
        twofa = twofa.child(note_row("恢复码（只显示一次，请妥善保存）：")).child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_secondary()))
                .child(app.recovery_codes.join("  ·  ")),
        );
    }
    page = page.child(group("双因素认证")).child(twofa);

    // ---- 安全审计 ----
    let mut audit = v_flex().gap(px(4.));
    if app.security_audit.is_empty() {
        audit = audit.child(note_row("暂无安全审计记录。"));
    }
    for entry in app.security_audit.iter().take(10) {
        audit = audit.child(
            h_flex()
                .gap(px(8.))
                .px_3()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    div()
                        .w(px(150.))
                        .text_size(px(12.))
                        .text_color(if entry.success {
                            rgb(palette::text_primary())
                        } else {
                            rgb(palette::danger())
                        })
                        .child(entry.event.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!("{} · {}", entry.ip, entry.created_at)),
                ),
        );
    }
    page = page.child(group("安全审计")).child(audit);

    page
}

fn appearance(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell("外观", "调整主题与消息的显示方式。");

    page = page.child(group("主题"));
    let mut themes = h_flex().w_full().gap(px(12.));
    let choices: [(ThemeChoice, IconName, &str); 3] = [
        (ThemeChoice::Dark, IconName::Moon, "dark"),
        (ThemeChoice::Light, IconName::Sun, "light"),
        (ThemeChoice::System, IconName::Monitor, "system"),
    ];
    for (choice, icon, slug) in choices {
        let selected = app.theme_choice == choice;
        themes = themes.child(
            v_flex()
                .w(px(120.))
                .h(px(84.))
                .gap(px(8.))
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .border_1()
                .border_color(if selected {
                    rgb(palette::accent())
                } else {
                    rgb(palette::border_default())
                })
                .bg(rgb(palette::bg_sidebar()))
                .text_color(if selected {
                    rgb(palette::text_link())
                } else {
                    rgb(palette::text_secondary())
                })
                .child(ico(icon, Size::Medium))
                .child(
                    div()
                        .text_size(px(13.))
                        .child(choice.label()),
                )
                .id(format!("settings-theme-{slug}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_theme(choice, window, cx);
                })),
        );
    }
    page = page
        .child(themes)
        .child(note_row("深色 / 浅色会立即切换整界面配色；「跟随系统」在 Demo 中等同深色。"));

    page = page.child(group("消息")).child(toggle_row(
        "紧凑消息",
        "减少消息之间的间距，一屏显示更多内容。",
        app.compact_messages,
        "settings-appearance-compact",
        Box::new(|this, _, _| this.toggle_compact_messages()),
        cx,
    ));
    page = page.child(toggle_row(
        "显示时间戳",
        "在作者名旁显示消息发送时间。",
        app.show_timestamps,
        "settings-appearance-timestamps",
        Box::new(|this, _, _| this.toggle_show_timestamps()),
        cx,
    ));
    page = page.child(
        div()
            .mt(px(8.))
            .px(px(16.))
            .py(px(8.))
            .w(px(140.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .bg(rgb(palette::danger()))
            .text_color(rgb(palette::WHITE))
            .text_size(px(13.))
            .child(crate::i18n::t("恢复默认设置"))
            .id("settings-reset")
            .on_click(cx.listener(|this, _, _, cx| {
                this.reset_settings();
                cx.notify();
            })),
    );
    page
}

/// 设备行：左侧标签 + 当前设备名，右侧「切换」按钮。
fn device_row(
    label: &'static str,
    value: Option<String>,
    id: String,
    handler: Box<ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> Div {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            v_flex()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t(label)),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(value.unwrap_or_else(|| {
                            if crate::i18n::is_en() {
                                "No device detected".into()
                            } else {
                                "未检测到设备".into()
                            }
                        })),
                ),
        )
        .child(small_button(crate::i18n::t("切换"), id, handler, cx))
}

fn voice_video(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell("声音与视频", "选择设备并调整输入与输出音量。");

    page = page.child(group("设备")).child(
        v_flex()
            .gap(px(8.))
            .child(device_row(
                "输入设备",
                app.voice_input_device.as_ref().map(|(_, name)| name.clone()),
                "settings-input-device".into(),
                Box::new(|this, _, cx| this.cycle_input_device(cx)),
                cx,
            ))
            .child(device_row(
                "输出设备",
                app.voice_output_device.as_ref().map(|(_, name)| name.clone()),
                "settings-output-device".into(),
                Box::new(|this, _, cx| this.cycle_output_device(cx)),
                cx,
            ))
            .child(
                div()
                    .px(px(16.))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_dim()))
                    .child(
                        app.voice_device_note
                            .clone()
                            .unwrap_or_else(|| {
                                crate::i18n::t(
                                    "设备列表在加入语音后可用；若系统拒绝麦克风权限，请到 系统设置 → 隐私与安全性 → 麦克风 开启。",
                                )
                                .to_string()
                            }),
                    ),
            ),
    );

    let camera_value = if app.voice_handle.is_some() {
        app.camera_device_label()
    } else {
        crate::i18n::t("加入语音后可选择").to_string()
    };
    let camera_note = app.voice_camera_note.clone().unwrap_or_else(|| {
        if cfg!(target_os = "macos") {
            crate::i18n::t("加入语音后可切换摄像头与画质；本端预览默认水平镜像。").into()
        } else {
            crate::i18n::t("当前平台暂不支持摄像头发布，仅 macOS 提供原生采集。").into()
        }
    });
    page = page.child(group("摄像头")).child(
        v_flex()
            .gap(px(8.))
            .child(device_row(
                "摄像头",
                Some(camera_value),
                "settings-camera-device".into(),
                Box::new(|this, _, cx| this.cycle_camera_device(cx)),
                cx,
            ))
            .child(device_row(
                "画质",
                Some(match app.voice_camera_actual {
                    Some((width, height))
                        if (width, height) != app.voice_camera_quality.dims() =>
                    {
                        if crate::i18n::is_en() {
                            format!(
                                "{} · actual {width}×{height}",
                                app.voice_camera_quality.label()
                            )
                        } else {
                            format!(
                                "{} · 实际 {width}×{height}",
                                app.voice_camera_quality.label()
                            )
                        }
                    }
                    _ => app.voice_camera_quality.label().to_string(),
                }),
                "settings-camera-quality".into(),
                Box::new(|this, _, cx| this.cycle_camera_quality(cx)),
                cx,
            ))
            .child(
                h_flex()
                    .px(px(16.))
                    .py(px(12.))
                    .justify_between()
                    .rounded(px(8.))
                    .bg(rgb(palette::bg_sidebar()))
                    .child(
                        v_flex()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(rgb(palette::text_primary()))
                                    .child(crate::i18n::t("摄像头预览")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(crate::i18n::t("加入语音前检查画面、设备与权限")),
                            ),
                    )
                    .child(
                        div()
                            .id("settings-camera-preview")
                            .px_3()
                            .py_1()
                            .rounded(px(4.))
                            .bg(if app.camera_preview_open {
                                rgb(palette::danger())
                            } else {
                                rgb(palette::accent())
                            })
                            .text_size(px(12.))
                            .text_color(rgb(palette::WHITE))
                            .hover(|el| el.opacity(0.9))
                            .child(if app.camera_preview_open { "关闭" } else { "预览" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_camera_preview(cx)
                            })),
                    ),
            )
            .child(
                div()
                    .px(px(16.))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_dim()))
                    .child(camera_note),
            ),
    );

    page = page.child(group("屏幕共享")).child(
        v_flex()
            .gap(px(2.))
            .child(device_row(
                "帧率",
                Some(app.screen_fps.label().to_string()),
                "settings-screen-fps".into(),
                Box::new(|this, _, cx| this.cycle_screen_fps(cx)),
                cx,
            ))
            .child(toggle_row(
                "共享系统音频",
                "共享屏幕时同时发送系统声音；需要 macOS 13 及以上。",
                app.screen_share_audio,
                "settings-screen-audio",
                Box::new(|this, _, cx| this.toggle_screen_share_audio(cx)),
                cx,
            ))
            .child(
                div()
                    .px(px(16.))
                    .pb(px(8.))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t("系统音频在部分应用或受版权保护的内容上可能不可用。")),
            ),
    );

    page = page.child(group("音量")).child(volume_row(
        "输入音量",
        app.input_volume,
        "settings-input-volume-dec".into(),
        "settings-input-volume-inc".into(),
        Box::new(|this, _, _| this.adjust_input_volume(-5)),
        Box::new(|this, _, _| this.adjust_input_volume(5)),
        cx,
    ));
    page = page.child(volume_row(
        "输出音量",
        app.output_volume,
        "settings-output-volume-dec".into(),
        "settings-output-volume-inc".into(),
        Box::new(|this, _, _| this.adjust_output_volume(-5)),
        Box::new(|this, _, _| this.adjust_output_volume(5)),
        cx,
    ));
    page = page.child(volume_row(
        "音板音量",
        app.soundboard_volume,
        "settings-soundboard-volume-dec".into(),
        "settings-soundboard-volume-inc".into(),
        Box::new(|this, _, _| this.adjust_soundboard_volume(-5)),
        Box::new(|this, _, _| this.adjust_soundboard_volume(5)),
        cx,
    ));
    page = page.child(toggle_row(
        "音板静音",
        "仅本机静音音板与远端音效，不影响其他声音。",
        app.soundboard_muted,
        "settings-soundboard-muted",
        Box::new(|this, _, cx| this.toggle_soundboard_muted(cx)),
        cx,
    ));
    page = page.child(group("语音输入")).child(
        v_flex()
            .gap(px(2.))
            .child(volume_row(
                "输入灵敏度",
                app.input_sensitivity,
                "settings-input-sensitivity-dec".into(),
                "settings-input-sensitivity-inc".into(),
                Box::new(|this, _, _| this.adjust_input_sensitivity(-5)),
                Box::new(|this, _, _| this.adjust_input_sensitivity(5)),
                cx,
            ))
            .child(
                div()
                    .px(px(16.))
                    .pb(px(8.))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t(
                        "灵敏度越高，越轻的声音也会被判定为语音。",
                    )),
            )
            .child(toggle_row(
                "按键说话",
                "开启后默认静音，按住所选按键临时开麦；输入框聚焦时不触发。",
                app.push_to_talk,
                "settings-voice-ptt",
                Box::new(|this, _, cx| {
                    let next = !this.push_to_talk;
                    this.set_push_to_talk(next, cx);
                }),
                cx,
            ))
            .child(device_row(
                "按键说话按键",
                Some(if app.ptt_key_capture {
                    crate::i18n::t("请按下新按键…（Esc 取消）").to_string()
                } else {
                    app.ptt_key_label()
                }),
                "settings-voice-ptt-key".into(),
                Box::new(|this, _, cx| this.toggle_ptt_key_capture(cx)),
                cx,
            ))
            .child(device_row(
                "松手延迟",
                Some(app.ptt_release_label()),
                "settings-voice-ptt-release".into(),
                Box::new(|this, _, cx| this.cycle_ptt_release(cx)),
                cx,
            ))
            .child(
                div()
                    .px(px(16.))
                    .pb(px(8.))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t(
                        "点击切换后按下需要的键录制，可带 Ctrl/Alt/Shift/Cmd 修饰键（Esc 取消）；松手延迟为松开后保持开麦的时长。",
                    )),
            ),
    );
    let processing_note = match app.voice_audio_processing {
        Some(info) => {
            if crate::i18n::is_en() {
                format!(
                    "Current: echo cancellation {} · noise suppression {} · auto gain {} (hardware preferred)",
                    info.echo_label(),
                    info.noise_label(),
                    info.gain_label()
                )
            } else {
                format!(
                    "当前：回声消除 {} · 降噪 {} · 自动增益 {}（优先硬件）",
                    info.echo_label(),
                    info.noise_label(),
                    info.gain_label()
                )
            }
        }
        None => crate::i18n::t(
            "加入语音后显示当前生效的处理方式；优先使用系统硬件处理。",
        )
        .to_string(),
    };
    page = page.child(group("音频处理")).child(
        v_flex()
            .gap(px(2.))
            .child(toggle_row(
                "回声消除",
                "抑制扬声器外放被麦克风重新采集的回声。",
                app.echo_cancellation,
                "settings-voice-echo",
                Box::new(|this, _, cx| {
                    let next = !this.echo_cancellation;
                    this.set_echo_cancellation(next, cx);
                }),
                cx,
            ))
            .child(toggle_row(
                "噪音抑制",
                "抑制键盘、风扇与环境噪声。",
                app.noise_suppression,
                "settings-voice-noise",
                Box::new(|this, _, cx| {
                    let next = !this.noise_suppression;
                    this.set_noise_suppression(next, cx);
                }),
                cx,
            ))
            .child(toggle_row(
                "自动增益",
                "自动调整麦克风音量，让说话音量保持稳定。",
                app.auto_gain_control,
                "settings-voice-gain",
                Box::new(|this, _, cx| {
                    let next = !this.auto_gain_control;
                    this.set_auto_gain_control(next, cx);
                }),
                cx,
            ))
            .child(
                div()
                    .px(px(16.))
                    .pb(px(8.))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_dim()))
                    .child(processing_note),
            ),
    );
    let recording = app.mic_test_session.is_some();
    let status = if recording {
        if crate::i18n::is_en() {
            format!(
                "Recording · {} / {} s",
                app.mic_test_seconds, app.mic_test_limit
            )
        } else {
            format!("录音中 · {} / {} 秒", app.mic_test_seconds, app.mic_test_limit)
        }
    } else if let Some((_, duration)) = &app.mic_test_result {
        if crate::i18n::is_en() {
            format!(
                "Recorded {:.1}s · peak {}%",
                *duration as f64 / 1000.0,
                app.mic_test_peak
            )
        } else {
            format!(
                "已录制 {:.1} 秒 · 峰值 {}%",
                *duration as f64 / 1000.0,
                app.mic_test_peak
            )
        }
    } else {
        crate::i18n::t("使用系统默认麦克风；测试会自动结束并保存回放。").to_string()
    };
    let level = app.mic_test_levels.last().copied().unwrap_or(0);
    let threshold = app.input_sensitivity_threshold();
    let speaking = app.mic_test_is_speaking();
    let mut meter = h_flex().gap(px(2.));
    for index in 0..20 {
        let active = (index + 1) * 5 <= usize::from(level);
        let over_threshold = index * 5 + 3 >= usize::from(threshold);
        meter = meter.child(
            div()
                .w(px(8.))
                .h(px(6.))
                .rounded(px(1.))
                .bg(rgb(if !active {
                    palette::bg_rail()
                } else if over_threshold {
                    palette::accent()
                } else {
                    palette::text_dim()
                })),
        );
    }
    let vad_status = format!(
        "{} {}% · {}",
        crate::i18n::t("灵敏度门限"),
        threshold,
        crate::i18n::t(if speaking {
            "检测到语音"
        } else {
            "环境安静"
        })
    );
    let mic_row = h_flex()
        .px(px(16.))
        .py(px(12.))
        .justify_between()
        .items_center()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            v_flex()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("麦克风测试")),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(status),
                ),
        )
        .child(
            div()
                .id("settings-mic-test")
                .px_3()
                .py_1()
                .rounded(px(4.))
                .bg(if recording {
                    rgb(palette::danger())
                } else {
                    rgb(palette::accent())
                })
                .text_size(px(12.))
                .text_color(rgb(palette::WHITE))
                .hover(|el| el.opacity(0.9))
                .child(crate::i18n::t(if recording { "停止" } else { "开始测试" }))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_mic_test(cx))),
        );
    page = page.child(group("麦克风测试")).child(
        v_flex()
            .gap(px(2.))
            .child(mic_row)
            .child(
                h_flex()
                    .px(px(16.))
                    .pb(px(8.))
                    .gap_2()
                    .items_center()
                    .child(meter)
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(if speaking {
                                palette::success()
                            } else {
                                palette::text_dim()
                            }))
                            .child(vad_status),
                    )
                    .when(app.mic_test_result.is_some() && !recording, |el| {
                        el.child(
                            div()
                                .id("settings-mic-playback")
                                .px_2()
                                .py_1()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(crate::i18n::t("回放"))
                                .on_click(cx.listener(|this, _, _, _| this.play_mic_test())),
                        )
                    }),
            )
            .when(app.mic_test_note.is_some(), |el| {
                el.child(
                    div()
                        .px(px(16.))
                        .pb(px(8.))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_dim()))
                        .child(app.mic_test_note.clone().unwrap_or_default()),
                )
            }),
    );

    let mut muted_members: Vec<String> = app.voice_local_muted.iter().cloned().collect();
    muted_members.sort();
    let local_muted_query = app
        .voice_local_muted_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_muted_members: Vec<String> = muted_members
        .iter()
        .filter(|name| crate::app::voice_local_muted_matches(name, &local_muted_query))
        .cloned()
        .collect();
    let no_local_muted_match = !muted_members.is_empty() && visible_muted_members.is_empty();
    let mut muted_section = v_flex().gap(px(8.));
    if muted_members.is_empty() {
        muted_section = muted_section.child(note_row("没有本地静音的成员"));
    } else if no_local_muted_match {
        muted_section = muted_section.child(note_row("没有匹配的已静音成员。"));
    } else {
        for (index, name) in visible_muted_members.iter().enumerate() {
            let target = name.clone();
            muted_section = muted_section.child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(px(16.))
                    .py(px(10.))
                    .rounded(px(8.))
                    .bg(rgb(palette::bg_sidebar()))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(palette::text_primary()))
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_composer()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(crate::i18n::t("取消静音"))
                            .id(format!("settings-voice-unmute-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.unmute_voice_local_member(target.clone(), cx);
                            })),
                    ),
            );
        }
        muted_section = muted_section.child(
            div()
                .px(px(16.))
                .child(
                    div()
                        .px_3()
                        .py(px(6.))
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_composer()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(crate::i18n::t("全部取消本地静音"))
                        .id("settings-voice-unmute-all")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_voice_local_muted(cx);
                        })),
                ),
        );
    }
    page = page
        .child(group("本地静音的成员"))
        .child(
            <Input as Sizable>::with_size(Input::new(&app.voice_local_muted_search), Size::Small)
                .w_full(),
        )
        .child(muted_section);

    page = page.child(group("通知")).child(toggle_row(
        "通知音效",
        "收到消息或来电时播放提示音。",
        app.notification_sound,
        "settings-voice-sound",
        Box::new(|this, _, _| this.toggle_notification_sound()),
        cx,
    ));
    page
}

fn notifications(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell("通知", "选择你希望收到哪些提醒。");
    page = page.child(toggle_row(
        "桌面通知",
        "在新消息到达时显示系统通知。",
        app.notifications_on,
        "settings-notify-desktop",
        Box::new(|this, _, _| this.toggle_notifications()),
        cx,
    ));
    page = page.child(toggle_row(
        "系统通知",
        "在 macOS 通知中心显示提及与私信提醒。",
        app.desktop_notifications,
        "settings-notify-system",
        Box::new(|this, _, _| this.toggle_desktop_notifications()),
        cx,
    ));
    page = page.child(toggle_row(
        "通知音效",
        "播放提示音前检查系统音量。",
        app.notification_sound,
        "settings-notify-sound",
        Box::new(|this, _, _| this.toggle_notification_sound()),
        cx,
    ));
    page = page.child(toggle_row(
        "@提及提醒",
        "被其他成员提及时特别提醒。",
        app.mention_pings,
        "settings-notify-mentions",
        Box::new(|this, _, _| this.toggle_mention_pings()),
        cx,
    ));
    page = page
        .child(group("免打扰时段"))
        .child(info_row(
            "当前状态",
            if app.dnd_active() {
                if crate::i18n::is_en() {
                    format!(
                        "DND: {} · {}",
                        app.dnd_range_label(),
                        app.dnd_days_label()
                    )
                } else {
                    format!(
                        "免打扰中：{} · {}",
                        app.dnd_range_label(),
                        app.dnd_days_label()
                    )
                }
            } else if app.dnd_enabled {
                if crate::i18n::is_en() {
                    format!(
                        "Inactive: {} · {}",
                        app.dnd_range_label(),
                        app.dnd_days_label()
                    )
                } else {
                    format!(
                        "未生效：{} · {}",
                        app.dnd_range_label(),
                        app.dnd_days_label()
                    )
                }
            } else {
                "关闭".to_string()
            },
        ));
    let mut chips = h_flex().gap_1().flex_wrap();
    for schedule in DndSchedule::ALL {
        chips = chips.child(filter_chip(
            schedule.label(),
            app.dnd_preset_active(schedule),
            format!("settings-dnd-{}", schedule.key()),
            Box::new(move |this, _, _| this.set_dnd_preset(schedule)),
            cx,
        ));
    }
    page = page
        .child(chips)
        .child(hour_row(
            "开始时间",
            app.dnd_start_hour,
            "settings-dnd-start-dec".into(),
            "settings-dnd-start-inc".into(),
            Box::new(|this, _, _| this.adjust_dnd_start(-1)),
            Box::new(|this, _, _| this.adjust_dnd_start(1)),
            cx,
        ))
        .child(hour_row(
            "结束时间",
            app.dnd_end_hour,
            "settings-dnd-end-dec".into(),
            "settings-dnd-end-inc".into(),
            Box::new(|this, _, _| this.adjust_dnd_end(-1)),
            Box::new(|this, _, _| this.adjust_dnd_end(1)),
            cx,
        ));
    let mut days = h_flex().gap_1().flex_wrap().child(
        div()
            .text_size(px(11.))
            .text_color(rgb(palette::text_dim()))
            .child(crate::i18n::t("生效日期")),
    );
    for (index, label) in ["一", "二", "三", "四", "五", "六", "日"].iter().enumerate() {
        let day = index as u8;
        days = days.child(filter_chip(
            if crate::i18n::is_en() {
                match *label {
                    "一" => "Mon".to_string(),
                    "二" => "Tue".to_string(),
                    "三" => "Wed".to_string(),
                    "四" => "Thu".to_string(),
                    "五" => "Fri".to_string(),
                    "六" => "Sat".to_string(),
                    _ => "Sun".to_string(),
                }
            } else {
                format!("周{label}")
            },
            app.dnd_day_selected(day),
            format!("settings-dnd-day-{index}"),
            Box::new(move |this, _, _| this.toggle_dnd_day(day)),
            cx,
        ));
    }
    page = page
        .child(days)
        .child(note_row(
            "开始与结束相同表示全天免打扰；未选任何日期时不会生效。仅抑制消息提示音，未读、收件箱、角标与来电铃声不受影响。",
        ));
    let muted_query = app.muted_targets_search.read(cx).value().trim().to_lowercase();
    let muted_sources: Vec<(usize, String, String)> = app
        .muted_notification_targets
        .iter()
        .enumerate()
        .map(|(index, key)| (index, key.clone(), app.muted_target_label(key)))
        .filter(|(_, key, label)| crate::app::muted_target_matches(key, label, &muted_query))
        .collect();
    let no_muted_match = !app.muted_notification_targets.is_empty() && muted_sources.is_empty();
    page = page
        .child(group("已静音的通知来源"))
        .child(
            <Input as Sizable>::with_size(Input::new(&app.muted_targets_search), Size::Small)
                .w_full(),
        )
        .child(
        v_flex()
            .gap(px(8.))
            .when(app.muted_notification_targets.is_empty(), |el| {
                el.child(note_row("没有被静音的通知来源"))
            })
            .when(no_muted_match, |el| {
                el.child(note_row("没有匹配的已静音来源。"))
            })
            .when(!muted_sources.is_empty(), |_el| {
                let mut rows = v_flex().gap(px(8.));
                for (index, key, label) in &muted_sources {
                    let target = key.clone();
                    rows = rows.child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .px(px(16.))
                            .py(px(10.))
                            .rounded(px(8.))
                            .bg(rgb(palette::bg_sidebar()))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(rgb(palette::text_primary()))
                                    .child(label.clone()),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_composer()))
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                    .child(crate::i18n::t("取消静音"))
                                    .id(format!("settings-unmute-notify-{index}"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.unmute_notification_target(target.clone(), cx);
                                    })),
                            ),
                    );
                }
                rows.child(
                    div()
                        .px(px(16.))
                        .child(
                            div()
                                .px_3()
                                .py(px(6.))
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_composer()))
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(crate::i18n::t("全部取消静音"))
                                .id("settings-clear-muted-notify")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_muted_notification_targets(cx);
                                })),
                        ),
                )
            }),
    );
    page
}

/// 整点时间行：− / 22:00 / +，每次调整 1 小时。
fn hour_row(
    label: &'static str,
    hour: u8,
    dec_id: String,
    inc_id: String,
    dec: Box<ClickHandler>,
    inc: Box<ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> Div {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(palette::text_primary()))
                .child(label),
        )
        .child(
            h_flex()
                .items_center()
                .gap(px(8.))
                .child(small_button("−", dec_id, dec, cx))
                .child(
                    div()
                        .w(px(64.))
                        .text_center()
                        .text_size(px(14.))
                        .text_color(rgb(palette::text_primary()))
                        .child(format!("{hour:02}:00")),
                )
                .child(small_button("+", inc_id, inc, cx)),
        )
}

fn text_image(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell("文字与图片", "控制聊天区中内容与媒体的展示。");
    page = page.child(toggle_row(
        "显示表情回应",
        "在消息下方显示已有的表情回应。",
        app.show_emoji,
        "settings-text-emoji",
        Box::new(|this, _, _| this.toggle_show_emoji()),
        cx,
    ));
    page = page.child(toggle_row(
        "显示时间戳",
        "在消息作者旁显示发送时间。",
        app.show_timestamps,
        "settings-text-timestamps",
        Box::new(|this, _, _| this.toggle_show_timestamps()),
        cx,
    ));
    page = page
        .child(group("图片与附件"))
        .child(toggle_row(
            "自动预览图片附件",
            "在消息中自动加载图片附件的缩略图；关闭后仅显示占位，点击卡片仍可查看。",
            app.auto_preview_attachments,
            "settings-auto-preview-attachments",
            Box::new(|this, _, _| this.toggle_auto_preview_attachments()),
            cx,
        ))
        .child(note_row(
            "关闭后不会自动请求图片缩略图，可减少流量与误加载；点击附件卡片仍会按需加载预览。",
        ));
    page
}

/// 键盘快捷键速查：与 `DiscordApp::handle_shortcut` / 输入框行为保持一致。
const KEYBOARD_SHORTCUTS: &[(&str, &str)] = &[
    ("Enter", "发送消息 / 保存编辑 / 发送话题回复 / 选择搜索结果"),
    ("Shift + Enter", "输入框内换行"),
    ("Ctrl/⌘ + K", "打开或关闭频道 / 私信快速切换器"),
    ("Ctrl/⌘ + ,", "打开或关闭用户设置"),
    ("Ctrl/⌘ + /", "打开帮助中心"),
    ("↑ / ↓", "快速切换器里循环选择目标"),
    ("Alt + ↓ / Alt + ↑", "跳到下一条 / 上一条 @提及"),
    ("Esc", "按最上层优先关闭浮层或整屏页面"),
];

/// 鼠标与触控操作速查。
const POINTER_ACTIONS: &[(&str, &str)] = &[
    ("点击作者名", "打开用户资料卡"),
    ("点击齿轮", "打开用户设置"),
    ("点击标题栏 ⌘K", "打开快速切换器"),
    ("点击标题栏 @N", "跳到下一条提及"),
    ("点击 ⋯ 或右键消息", "打开消息操作菜单"),
    ("点击「N 条未读 · 定位」", "回到第一条未读"),
    ("点击「N 条新消息 · 跳到最新」", "跳到会话底部并标记已读"),
    ("点击 GIF 图标", "搜索并发送 GIF"),
    ("点击标题栏 ?", "打开帮助中心"),
];

fn shortcut_row(keys: &str, description: &str) -> Div {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(14.))
                .text_color(rgb(palette::text_message()))
                .child(description.to_string()),
        )
        .child(
            div()
                .flex_shrink_0()
                .px(px(8.))
                .py(px(4.))
                .rounded(px(4.))
                .bg(rgb(palette::bg_channel_hover()))
                .text_size(px(12.))
                .text_color(rgb(palette::text_primary()))
                .child(keys.to_string()),
        )
}

fn keybinds() -> Div {
    let mut page = shell(
        "快捷键",
        "常用操作的键盘与鼠标入口。macOS 使用 ⌘，Windows / Linux 使用 Ctrl。",
    )
    .child(group("键盘"));
    for (keys, description) in KEYBOARD_SHORTCUTS {
        page = page.child(shortcut_row(keys, description));
    }
    page = page.child(group("鼠标与触控"));
    for (keys, description) in POINTER_ACTIONS {
        page = page.child(shortcut_row(keys, description));
    }
    page.child(note_row("快捷键与鼠标操作会随新功能持续补充。"))
}

fn template_review(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell(
        "模板审核",
        "处理用户对公开服务器模板的举报；下架后模板不再出现在目录与按码创建中。",
    );
    if let Some(notice) = app.template_review_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::accent()))
                .child(crate::i18n::t(notice)),
        );
    }
    if app.template_review_loading {
        page = page.child(note_row("正在加载模板举报…"));
        return page;
    }
    if app.template_review_reports.is_empty() {
        page = page.child(note_row("当前没有待处理的模板举报。"));
        return page;
    }

    for (index, report) in app.template_review_reports.iter().enumerate() {
        let report_id_takedown = report.id.clone();
        let report_id_reject = report.id.clone();
        let mut card = v_flex()
            .w_full()
            .gap_2()
            .p_4()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap_2()
                            .items_center()
                            .child(ico(IconName::LayoutTemplate, Size::Small))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::text_primary()))
                                    .child(format!(
                                        "{} · {}",
                                        report.template.name, report.template.code
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(if report.template.taken_down {
                                crate::i18n::t("已下架")
                            } else {
                                crate::i18n::t("公开中")
                            }),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_muted()))
                    .child(format!(
                        "{}：{} · {}",
                        crate::i18n::t("举报人"),
                        report.reporter.name,
                        report.created_at.get(0..16).unwrap_or(&report.created_at)
                    )),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(format!("{}：{}", crate::i18n::t("原因"), report.reason)),
            );
        if !report.detail.is_empty() {
            card = card.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_muted()))
                    .child(report.detail.clone()),
            );
        }
        card = card.child(
            h_flex()
                .w_full()
                .justify_end()
                .gap_2()
                .child(filter_chip(
                    crate::i18n::t("驳回"),
                    false,
                    format!("template-report-reject-{index}"),
                    Box::new(move |this, _, cx| {
                        this.resolve_template_report(report_id_reject.clone(), "reject", cx)
                    }),
                    cx,
                ))
                .child(filter_chip(
                    crate::i18n::t("下架模板"),
                    true,
                    format!("template-report-takedown-{index}"),
                    Box::new(move |this, _, cx| {
                        this.resolve_template_report(report_id_takedown.clone(), "takedown", cx)
                    }),
                    cx,
                )),
        );
        page = page.child(card);
    }
    page
}

fn server_folders(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell(
        "服务器文件夹",
        "把服务器收进文件夹，服务器栏会按文件夹分组折叠展示。",
    )
    .child(
        h_flex()
            .w_full()
            .justify_end()
            .child(filter_chip(
                crate::i18n::t("新建文件夹"),
                false,
                "server-folder-create",
                Box::new(|this, window, cx| this.open_create_server_folder(window, cx)),
                cx,
            )),
    );

    if let Some(notice) = &app.folder_notice {
        page = page.child(
            h_flex()
                .w_full()
                .gap(px(8.))
                .px(px(16.))
                .py(px(12.))
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .text_size(px(12.))
                .text_color(rgb(palette::danger()))
                .child(ico(IconName::Info, Size::XSmall))
                .child(notice.clone()),
        );
    }

    if app.server_folders.is_empty() {
        page = page.child(note_row(
            "还没有文件夹。新建后可以把服务器拖进同一个分组。",
        ));
    }

    for (folder_index, folder) in app.server_folders.iter().enumerate() {
        let rename_id = folder.id.clone();
        let collapse_id = folder.id.clone();
        let delete_id = folder.id.clone();
        let name = folder.name.clone();
        let collapsed = folder.collapsed;
        let member_names = folder.server_names.clone();
        let member_count = member_names.len();
        let folder_count = app.server_folders.len();

        let mut actions = h_flex().flex_shrink_0().gap_2();
        if folder_index > 0 {
            actions = actions.child(filter_chip(
                crate::i18n::t("上移"),
                false,
                format!("server-folder-up-{folder_index}"),
                Box::new(move |this, _, cx| {
                    this.move_server_folder(folder_index, -1, cx)
                }),
                cx,
            ));
        }
        if folder_index + 1 < folder_count {
            actions = actions.child(filter_chip(
                crate::i18n::t("下移"),
                false,
                format!("server-folder-down-{folder_index}"),
                Box::new(move |this, _, cx| {
                    this.move_server_folder(folder_index, 1, cx)
                }),
                cx,
            ));
        }
        actions = actions
            .child(filter_chip(
                crate::i18n::t("重命名"),
                false,
                format!("server-folder-rename-{folder_index}"),
                Box::new(move |this, window, cx| {
                    this.open_server_folder_rename(rename_id.clone(), window, cx)
                }),
                cx,
            ))
            .child(filter_chip(
                if collapsed {
                    crate::i18n::t("展开")
                } else {
                    crate::i18n::t("折叠")
                },
                collapsed,
                format!("server-folder-collapse-{folder_index}"),
                Box::new(move |this, _, cx| {
                    this.toggle_server_folder_collapsed(collapse_id.clone(), cx)
                }),
                cx,
            ))
            .child(filter_chip(
                crate::i18n::t("删除"),
                false,
                format!("server-folder-delete-{folder_index}"),
                Box::new(move |this, _, cx| {
                    this.delete_server_folder(delete_id.clone(), cx)
                }),
                cx,
            ));

        let mut card = v_flex()
            .w_full()
            .gap(px(10.))
            .p(px(16.))
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .min_w_0()
                            .child(ico(IconName::Folder, Size::Small))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::text_primary()))
                                    .child(name),
                            ),
                    )
                    .child(actions),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_muted()))
                    .child(format!(
                        "{} · {} 个服务器",
                        crate::i18n::t(if collapsed { "已折叠" } else { "已展开" }),
                        member_count
                    )),
            );

        let folder_color = folder.color;
        let mut color_row = h_flex().gap_1();
        for (color_index, color) in FOLDER_COLORS.iter().enumerate() {
            let value = *color;
            color_row = color_row.child(
                div()
                    .w(px(18.))
                    .h(px(18.))
                    .rounded_full()
                    .bg(rgb(value))
                    .border_2()
                    .border_color(rgb(if folder_color == value {
                        palette::text_primary()
                    } else {
                        palette::bg_chat()
                    }))
                    .hover(|el| el.border_color(rgb(palette::text_secondary())))
                    .id(format!("server-folder-{folder_index}-color-{color_index}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_server_folder_color(folder_index, value, cx);
                    })),
            );
        }
        card = card
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_secondary()))
                            .child(crate::i18n::t("文件夹颜色")),
                    )
                    .child(color_row),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::text_secondary()))
                    .child(crate::i18n::t("成员（按顺序）")),
            );

        if member_names.is_empty() {
            card = card.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t("还没有成员；用下方服务器芯片加入。")),
            );
        } else {
            let mut members = v_flex().w_full().gap(px(6.));
            for (order_index, member) in member_names.iter().enumerate() {
                let up_name = member.clone();
                let down_name = member.clone();
                let remove_name = member.clone();
                let mut row_actions = h_flex().flex_shrink_0().gap_1();
                if order_index > 0 {
                    row_actions = row_actions.child(filter_chip(
                        crate::i18n::t("上移"),
                        false,
                        format!("server-folder-{folder_index}-member-up-{order_index}"),
                        Box::new(move |this, _, cx| {
                            this.move_folder_server(folder_index, up_name.clone(), -1, cx)
                        }),
                        cx,
                    ));
                }
                if order_index + 1 < member_count {
                    row_actions = row_actions.child(filter_chip(
                        crate::i18n::t("下移"),
                        false,
                        format!("server-folder-{folder_index}-member-down-{order_index}"),
                        Box::new(move |this, _, cx| {
                            this.move_folder_server(folder_index, down_name.clone(), 1, cx)
                        }),
                        cx,
                    ));
                }
                row_actions = row_actions.child(filter_chip(
                    crate::i18n::t("移出"),
                    false,
                    format!("server-folder-{folder_index}-member-remove-{order_index}"),
                    Box::new(move |this, _, cx| {
                        this.set_folder_server(folder_index, remove_name.clone(), false, cx)
                    }),
                    cx,
                ));
                members = members.child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_chat()))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_primary()))
                                .child(member.clone()),
                        )
                        .child(row_actions),
                );
            }
            card = card.child(members);
        }

        let mut addable = h_flex().flex_wrap().gap_2();
        let mut addable_count = 0usize;
        for (server_index, server) in app.servers.iter().enumerate() {
            if member_names.iter().any(|value| value == &server.name) {
                continue;
            }
            addable_count += 1;
            let server_name = server.name.clone();
            addable = addable.child(filter_chip(
                server.name.clone(),
                false,
                format!("server-folder-{folder_index}-add-{server_index}"),
                Box::new(move |this, _, cx| {
                    this.set_folder_server(folder_index, server_name.clone(), true, cx)
                }),
                cx,
            ));
        }
        if addable_count > 0 {
            card = card
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_secondary()))
                        .child(crate::i18n::t("加入服务器")),
                )
                .child(addable);
        }
        page = page.child(card);
    }

    page.child(note_row(
        "一个服务器只能属于一个文件夹；未加入文件夹的服务器继续单独显示。",
    ))
}

fn language(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell("语言", "选择界面显示语言；英文翻译仍在逐步覆盖。").child(group("界面语言"));
    for (index, language) in crate::i18n::Language::ALL.iter().enumerate() {
        let name = language.label();
        let selected = app.language == *language;
        let value = *language;
        page = page.child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .px(px(16.))
                .py(px(14.))
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .id(format!("settings-language-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_language(value, cx);
                }))
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(if selected {
                            rgb(palette::text_primary())
                        } else {
                            rgb(palette::text_muted())
                        })
                        .child(name),
                )
                .when(selected, |el| {
                    el.child(ico(IconName::Check, Size::Small).text_color(rgb(palette::accent())))
                }),
        );
    }
    page = page.child(note_row(
        "English UI is rolling out; settings content may still show Chinese.",
    ));
    page = page.child(group("翻译目标语言"));
    let options = [
        ("", "跟随界面"),
        ("auto", "自动（中↔英）"),
        ("zh", "中文"),
        ("en", "English"),
        ("ja", "日本語"),
        ("ko", "한국어"),
        ("fr", "Français"),
        ("de", "Deutsch"),
        ("es", "Español"),
        ("ru", "Русский"),
    ];
    let mut chips = h_flex().flex_wrap().gap_2();
    for (code, label) in options {
        let selected = app.translation_target == code;
        let value = code.to_string();
        chips = chips.child(crate::ui::filter_chip(
            label,
            selected,
            format!("translation-target-{code}"),
            Box::new(move |this, _, cx| {
                this.set_translation_target(value.clone(), cx);
            }),
            cx,
        ));
    }
    page = page
        .child(chips)
        .child(note_row("仅影响消息翻译的目标语言，不改变界面语言。"))
        .child(toggle_row(
            "翻译时隐藏原文",
            "开启后已翻译消息只显示译文，原文仍可通过关闭开关查看。",
            app.translation_hide_original,
            "translation-hide-original",
            Box::new(|this, _, cx| {
                this.set_translation_hide_original(!this.translation_hide_original, cx)
            }),
            cx,
        ))
        .child(
            h_flex()
                .w_full()
                .items_center()
                .gap_2()
                .child(filter_chip(
                    crate::i18n::t("全部展开原文"),
                    false,
                    "translation-reveal-all",
                    Box::new(|this, _, cx| this.reveal_all_translations(cx)),
                    cx,
                ))
                .child(filter_chip(
                    crate::i18n::t("全部收起原文"),
                    false,
                    "translation-collapse-all",
                    Box::new(|this, _, cx| this.collapse_all_translations(cx)),
                    cx,
                ))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t(
                            "作用于本次运行已加载的消息；新消息默认隐藏原文。",
                        )),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .justify_end()
                .child(crate::ui::filter_chip(
                    crate::i18n::t("重置翻译偏好"),
                    false,
                    "translation-reset",
                    Box::new(|this, _, cx| this.reset_translation_preferences(cx)),
                    cx,
                )),
        );
    if let Some(note) = &app.language_notice {
        page = page.child(
            h_flex()
                .w_full()
                .gap(px(8.))
                .px(px(16.))
                .py(px(12.))
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .text_size(px(12.))
                .text_color(rgb(palette::danger()))
                .child(ico(IconName::Info, Size::XSmall))
                .child(note.clone()),
        );
    }
    page
}

/// 带标题与说明的输入行。
/// 数据与存储：本地快照的位置、规模，以及手动保存 / 恢复示例数据。
fn data(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let (messages, channels) = app.snapshot_size();
    let note = app
        .persist_note
        .unwrap_or("每次内容变化后会自动写入快照，无需手动保存");

    let mut page = shell(
        "数据与存储",
        "消息、频道、好友与个人资料保存在本机 JSON 快照里，重启后自动恢复。",
    )
    .child(group("本地快照"));

    page = page
        .child(info_row("快照文件", app.snapshot_path()))
        .child(info_row(
            "内容规模",
            if crate::i18n::is_en() {
                format!("{messages} messages · {channels} channels")
            } else {
                format!("{messages} 条消息 · {channels} 个频道")
            },
        ))
        .child(info_row("自动保存", "已开启（内容变化即写入）"))
        .child(info_row("最近一次操作", note));

    page = page.child(group("维护")).child(
        h_flex()
            .w_full()
            .gap(px(12.))
            .child(action_button(
                "立即保存",
                true,
                "settings-data-save",
                Box::new(|this, _, cx| this.persist_now(cx)),
                cx,
            ))
            .child(action_button(
                "恢复示例数据",
                false,
                "settings-data-reset",
                Box::new(|this, window, cx| this.reset_local_data(window, cx)),
                cx,
            )),
    );

    page = page.child(group("图片缓存")).child(
        v_flex()
            .w_full()
            .gap(px(12.))
            .child(info_row(
                "已缓存图片",
                if crate::i18n::is_en() {
                    format!("{} / 256", app.image_cache_len())
                } else {
                    format!("{} 张 / 上限 256", app.image_cache_len())
                },
            ))
            .child(
                h_flex().w_full().child(action_button(
                    "清空图片缓存",
                    false,
                    "settings-data-clear-images",
                    Box::new(|this, _, cx| this.clear_image_cache(cx)),
                    cx,
                )),
            ),
    );

    page = page.child(group("浏览位置"))
        .child(info_row("位置文件", app.scroll_memory_path_display()))
        .child(info_row(
            "已记忆会话",
            if crate::i18n::is_en() {
                format!("{}", app.scroll_memory_count())
            } else {
                format!("{} 个", app.scroll_memory_count())
            },
        ))
        .child(
            h_flex().w_full().child(action_button(
                "清除浏览位置",
                false,
                "settings-data-clear-scroll",
                Box::new(|this, _, cx| this.clear_scroll_memory(cx)),
                cx,
            )),
        );

    page = page.child(group("偏好设置"))
        .child(info_row(
            "导出内容",
            "主题 / 通知 / 音量 / 显示选项（不含消息与服务器内容）",
        ))
        .child(
            h_flex()
                .w_full()
                .gap(px(12.))
                .child(action_button(
                    "导出偏好",
                    true,
                    "settings-preferences-export",
                    Box::new(|this, _, cx| this.export_preferences(cx)),
                    cx,
                ))
                .child(action_button(
                    "导入偏好",
                    false,
                    "settings-preferences-import",
                    Box::new(|this, window, cx| this.import_preferences(window, cx)),
                    cx,
                )),
        );
    if let Some(notice) = &app.preferences_notice {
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

    page = page.child(group("隐私与账号")).child(
        v_flex()
            .w_full()
            .gap(px(12.))
            .child(info_row(
                "导出账号数据",
                "资料、所在服务器、最近 1000 条消息与附件元数据（JSON）",
            ))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(12.))
                    .child(action_button(
                        "导出我的数据",
                        true,
                        "settings-data-export-account",
                        Box::new(|this, _, cx| this.export_my_data(cx)),
                        cx,
                    ))
                    .child(
                        div()
                            .h(px(34.))
                            .px_4()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .border_1()
                            .border_color(rgb(palette::danger()))
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::danger()))
                            .hover(|el| el.bg(rgb(palette::danger())).text_color(rgb(palette::WHITE)))
                            .id("settings-data-delete-account")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_delete_account(cx);
                            }))
                            .child(crate::i18n::t("删除账号")),
                    ),
            ),
    );
    if app.show_delete_account {
        page = page.child(
            v_flex()
                .w_full()
                .gap(px(10.))
                .p(px(14.))
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(palette::danger()))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::danger()))
                        .child(crate::i18n::t("删除账号不可撤销：消息会被软删，资料匿名化，所有会话立即失效。")),
                )
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.delete_password_input), Size::Small)
                        .w_full(),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_end()
                        .gap_2()
                        .child(action_button(
                            "取消",
                            false,
                            "settings-data-delete-cancel",
                            Box::new(|this, _, cx| this.toggle_delete_account(cx)),
                            cx,
                        ))
                        .child(
                            div()
                                .h(px(34.))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::danger()))
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::WHITE))
                                .hover(|el| el.opacity(0.9))
                                .id("settings-data-delete-confirm")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.confirm_delete_account(window, cx);
                                }))
                                .child(crate::i18n::t("永久删除")),
                        ),
                ),
        );
    }
    if let Some(notice) = &app.privacy_notice {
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

    page.child(note_row(
        "恢复示例数据会删除本地快照并清空所有改动（消息、频道、好友、资料），且无法撤销。",
    ))
    .child(note_row(
        "浏览位置只记录每个会话顶部消息的 id，不包含消息正文；清除后下次打开会话会回到最新。",
    ))
    .child(note_row(
        "浮层展开状态、输入框焦点、正在播放的语音连接不做持久化；草稿与通话状态也只在本次运行内有效。",
    ))
}

fn form_field(label: &'static str, hint: &'static str, input: impl IntoElement) -> Div {
    v_flex()
        .w_full()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_secondary()))
                .child(crate::i18n::t(label)),
        )
        .child(
            div()
                .w_full()
                .rounded(px(6.))
                .bg(rgb(palette::bg_composer()))
                .child(input),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t(hint)),
        )
}

/// 表单动作按钮：主按钮用品牌色。
fn action_button(
    label: &'static str,
    primary: bool,
    id: &'static str,
    handler: Box<ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> Stateful<Div> {
    div()
        .h(px(34.))
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(rgb(if primary {
            palette::accent()
        } else {
            palette::bg_channel_hover()
        }))
        .text_color(rgb(if primary {
            palette::WHITE
        } else {
            palette::text_primary()
        }))
        .hover(|el| {
            el.bg(rgb(if primary {
                palette::accent_hover()
            } else {
                palette::bg_toolbar_hover()
            }))
        })
        .child(crate::i18n::t(label))
        .id(id)
        .on_click(cx.listener(move |this, _, window, cx| {
            handler(this, window, cx);
            cx.notify();
        }))
}

#[cfg(test)]
mod tests {
    use super::{KEYBOARD_SHORTCUTS, POINTER_ACTIONS};

    #[test]
    fn shortcuts_page_covers_keyboard_handlers() {
        for expected in ["Ctrl/⌘ + K", "Alt + ↓ / Alt + ↑", "Esc", "Enter"] {
            assert!(
                KEYBOARD_SHORTCUTS.iter().any(|(keys, _)| *keys == expected),
                "缺少快捷键说明：{expected}"
            );
        }
    }

    #[test]
    fn shortcuts_page_covers_new_navigation_entries() {
        for expected in ["点击标题栏 @N", "点击「N 条未读 · 定位」"] {
            assert!(
                POINTER_ACTIONS.iter().any(|(action, _)| *action == expected),
                "缺少操作说明：{expected}"
            );
        }
    }
}

fn support(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell(
        "支持与状态",
        "查看服务状态、提交问题工单，并跟踪处理进度。",
    );

    let version = v_flex()
        .w_full()
        .gap_2()
        .p_3()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(if crate::i18n::is_en() {
                            format!("Version {}", env!("CARGO_PKG_VERSION"))
                        } else {
                            format!("当前版本 {}", env!("CARGO_PKG_VERSION"))
                        }),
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
                        .id("check-update")
                        .on_click(cx.listener(|this, _, _, cx| this.check_for_updates(cx)))
                        .child(crate::i18n::t(if app.update_checking {
                            "检查中…"
                        } else {
                            "检查更新"
                        })),
                ),
        )
        .when(app.update_notice.is_some(), |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(app.update_notice.clone().unwrap_or_default()),
            )
        })
        .when(
            app.release_info
                .as_ref()
                .is_some_and(|info| info.version != env!("CARGO_PKG_VERSION")),
            |el| {
                let url = app
                    .release_info
                    .as_ref()
                    .map(|info| info.url.clone())
                    .unwrap_or_default();
                el.child(
                    h_flex()
                        .gap_2()
                        .items_center()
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
                                .id("open-update-download")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if cfg!(target_os = "macos") {
                                        this.download_update(cx);
                                    } else {
                                        crate::ui::chat::messages::open_external(&url);
                                    }
                                }))
                                .child(if cfg!(target_os = "macos") {
                                    if app.update_downloading {
                                        "下载中…"
                                    } else {
                                        "下载并安装"
                                    }
                                } else {
                                    "打开下载页"
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(
                                    app.release_info
                                        .as_ref()
                                        .map(|info| info.notes.clone())
                                        .unwrap_or_default(),
                                ),
                        ),
                )
            },
        );
    page = page.child(version);

    let mut status_rows = v_flex().gap_1();
    if let Some(status) = app.service_status.as_ref() {
        status_rows = status_rows.child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if status.status == "operational" {
                    rgb(palette::success())
                } else {
                    rgb(palette::danger())
                })
                .child(crate::i18n::t(if status.status == "operational" {
                    "所有系统运行正常"
                } else {
                    "部分系统降级"
                })),
        );
        for component in &status.components {
            status_rows = status_rows.child(
                h_flex()
                    .h(px(26.))
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(8.))
                            .h(px(8.))
                            .rounded_full()
                            .bg(rgb(if component.status == "operational" {
                                palette::success()
                            } else {
                                palette::danger()
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(component.name.clone()),
                    )
                    .when(component.detail.is_some(), |el| {
                        el.child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(component.detail.clone().unwrap_or_default()),
                        )
                    }),
            );
        }
    } else {
        status_rows = status_rows.child(note_row(crate::i18n::t("正在获取服务状态…")));
    }
    page = page.child(
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(group("服务状态"))
            .child(status_rows),
    );

    let mut sla_chips = h_flex().gap_2();
    for days in [7u32, 30, 90] {
        let active = app.sla_days == days;
        sla_chips = sla_chips.child(
            div()
                .h(px(24.))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(4.))
                .bg(rgb(if active {
                    palette::accent()
                } else {
                    palette::bg_rail()
                }))
                .text_size(px(10.))
                .text_color(rgb(if active {
                    palette::WHITE
                } else {
                    palette::text_secondary()
                }))
                .id(format!("sla-days-{days}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_sla_days(days, cx);
                }))
                .child(if crate::i18n::is_en() {
                    format!("Last {days} days")
                } else {
                    format!("近 {days} 天")
                }),
        );
    }
    let mut sla_rows = v_flex().gap_1();
    if let Some(sla) = &app.service_sla {
        for component in &sla.components {
            let color = if component.checks == 0 {
                palette::text_dim()
            } else if component.uptime >= 99.0 {
                palette::success()
            } else if component.uptime >= 95.0 {
                palette::accent()
            } else {
                palette::danger()
            };
            sla_rows = sla_rows.child(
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
                            .child(component.name.clone()),
                    )
                    .child(
                        div()
                            .w(px(70.))
                            .text_size(px(11.))
                            .text_color(rgb(color))
                            .child(if component.checks == 0 {
                                crate::i18n::t("暂无采样").to_string()
                            } else {
                                format!("{:.2}%", component.uptime)
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(if crate::i18n::is_en() {
                                format!(
                                    "{} checks · {} incidents",
                                    component.checks, component.incidents
                                )
                            } else {
                                format!(
                                    "{} 次检查 · {} 次降级",
                                    component.checks, component.incidents
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(if component.status == "operational" {
                                palette::success()
                            } else {
                                palette::danger()
                            }))
                            .child(crate::i18n::t(if component.status == "operational" {
                                "正常"
                            } else {
                                "降级"
                            })),
                    ),
            );
        }
        let mut daily_bars = h_flex().items_end().gap(px(1.)).h(px(34.));
        for day in sla.daily.iter().filter(|day| day.checks > 0) {
            let ratio = (day.uptime / 100.0).clamp(0.0, 1.0);
            daily_bars = daily_bars.child(
                div()
                    .w(px(5.))
                    .h(px(2.0 + 30.0 * ratio))
                    .rounded(px(1.))
                    .bg(rgb(if day.uptime >= 99.0 {
                        palette::success()
                    } else if day.uptime >= 95.0 {
                        palette::accent()
                    } else {
                        palette::danger()
                    }))
                    .id(format!("sla-day-{}", day.date)),
            );
        }
        sla_rows = sla_rows.child(
            v_flex()
                .gap_1()
                .pt_1()
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_muted()))
                        .child(if crate::i18n::is_en() {
                            format!(
                                "Daily uptime · sampled {}",
                                sla.generated_at.get(0..16).unwrap_or("").replace('T', " ")
                            )
                        } else {
                            format!(
                                "每日可用率 · 采样 {}",
                                sla.generated_at.get(0..16).unwrap_or("").replace('T', " ")
                            )
                        }),
                )
                .child(daily_bars),
        );
        if !sla.incidents.is_empty() {
            let mut incident_rows = v_flex().gap_1();
            for incident in sla.incidents.iter().take(5) {
                let duration = if incident.ended_at.is_some() {
                    if crate::i18n::is_en() {
                        format!("{} min", incident.duration_minutes)
                    } else {
                        if crate::i18n::is_en() {
                            format!("{} min", incident.duration_minutes)
                        } else {
                            format!("{} 分钟", incident.duration_minutes)
                        }
                    }
                } else {
                    crate::i18n::t("进行中").to_string()
                };
                incident_rows = incident_rows.child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgb(if incident.ended_at.is_some() {
                            palette::bg_rail()
                        } else {
                            palette::bg_mention()
                        }))
                        .child(
                            div()
                                .w(px(110.))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(
                                    incident
                                        .started_at
                                        .get(0..16)
                                        .unwrap_or("")
                                        .replace('T', " "),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .truncate()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(incident.detail.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(if incident.ended_at.is_some() {
                                    palette::success()
                                } else {
                                    palette::danger()
                                }))
                                .child(duration),
                        ),
                );
            }
            sla_rows = sla_rows.child(
                v_flex()
                    .gap_1()
                    .pt_1()
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_muted()))
                            .child(crate::i18n::t("最近降级")),
                    )
                    .child(incident_rows),
            );
        }
    } else if let Some(note) = &app.sla_notice {
        sla_rows = sla_rows.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(note.clone()),
        );
    } else {
        sla_rows = sla_rows.child(note_row(crate::i18n::t("正在加载可用率…")));
    }
    page = page.child(
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(group("可用率 / SLA"))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(sla_chips)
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
                                    .id("sla-export")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_sla_csv(cx);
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
                                    .id("sla-weekly")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.copy_sla_weekly(cx);
                                    }))
                                    .child(crate::i18n::t("复制周报")),
                            ),
                    ),
            )
            .child(sla_rows),
    );

    let mut categories = h_flex().flex_wrap().gap_2();
    for (key, label) in [
        ("bug", "问题反馈"),
        ("account", "账号"),
        ("security", "安全"),
        ("other", "其他"),
    ] {
        categories = categories.child(filter_chip(
            label,
            app.support_category == key,
            format!("support-category-{key}"),
            Box::new(move |this: &mut DiscordApp, _, cx| {
                this.set_support_category(key, cx);
            }),
            cx,
        ));
    }

    let mut form = v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
        .child(group("提交工单"))
        .child(categories)
        .child(form_field(
            "标题",
            "一句话说明问题，例如「语音通话无法加入」",
            <Input as Sizable>::with_size(Input::new(&app.support_subject), Size::Small).w_full(),
        ))
        .child(form_field(
            "描述",
            "复现步骤、发生时间、期望结果与相关截图说明",
            <Input as Sizable>::with_size(Input::new(&app.support_body), Size::Small).w_full(),
        ))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(note_row("提交后会通过账号邮箱联系你"))
                .child(
                    div()
                        .h(px(30.))
                        .px_4()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::WHITE))
                        .id("support-submit")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_support_ticket(cx);
                        }))
                        .child(crate::i18n::t("提交工单")),
                ),
        );
    if let Some(notice) = &app.support_notice {
        form = form.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(notice.clone()),
        );
    }
    page = page.child(form);

    let ticket_query = app.support_tickets_search.read(cx).value().trim().to_lowercase();
    let visible_tickets: Vec<&crate::net::dto::SupportTicketDto> = app
        .support_tickets
        .iter()
        .filter(|ticket| {
            crate::app::support_ticket_matches_query(&ticket.subject, &ticket.body, &ticket_query)
        })
        .collect();
    let mut tickets = v_flex().gap_1();
    if app.support_tickets.is_empty() {
        tickets = tickets.child(note_row("你还没有提交过工单。"));
    } else if visible_tickets.is_empty() {
        tickets = tickets.child(note_row("没有匹配的工单。"));
    }
    for ticket in visible_tickets {
        tickets = tickets.child(
            h_flex()
                .h(px(30.))
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(64.))
                        .text_size(px(10.))
                        .text_color(if ticket.status == "open" {
                            rgb(palette::accent())
                        } else {
                            rgb(palette::text_dim())
                        })
                        .child(if ticket.status == "open" {
                            "处理中"
                        } else {
                            "已关闭"
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(ticket.subject.clone()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(ticket.created_at.get(0..16).unwrap_or("").replace('T', " ")),
                ),
        );
    }
    page.child(
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(group("我的工单"))
            .child(
                <Input as Sizable>::with_size(Input::new(&app.support_tickets_search), Size::Small)
                    .w_full(),
            )
            .child(tickets),
    )
}

// ---------------------------------------------------------------------------
// 开发者 / 应用审核
// ---------------------------------------------------------------------------

const APP_PERMISSIONS: [(&str, &str); 11] = [
    ("VIEW_CHANNEL", "查看频道"),
    ("SEND_MESSAGES", "发送消息"),
    ("READ_MESSAGE_HISTORY", "读取历史"),
    ("EMBED_LINKS", "嵌入链接"),
    ("ATTACH_FILES", "上传附件"),
    ("ADD_REACTIONS", "添加反应"),
    ("MANAGE_MESSAGES", "管理消息"),
    ("MANAGE_SERVER", "管理服务器"),
    ("CONNECT", "连接语音"),
    ("SPEAK", "语音说话"),
    ("USE_APPLICATION_COMMANDS", "使用命令"),
];

fn app_category_label(category: &str) -> &'static str {
    match category {
        "game" => "游戏",
        "music" => "音乐",
        "moderation" => "管理",
        "utility" => "工具",
        "fun" => "娱乐",
        _ => "其他",
    }
}

fn app_status_label(status: &str) -> (&'static str, u32) {
    match status {
        "approved" => ("已上架", palette::success()),
        "pending" => ("审核中", palette::accent()),
        "rejected" => ("未通过", palette::danger()),
        _ => ("草稿", palette::text_dim()),
    }
}

fn developer(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut page = shell(
        "开发者",
        "创建 Bot 应用、提交应用目录审核；通过后服务器管理员可以安装。",
    );

    if let Some(note) = &app.dev_app_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(note.clone()),
        );
    }

    let mut categories = h_flex().flex_wrap().gap_2();
    for (key, label) in [
        ("utility", "工具"),
        ("moderation", "管理"),
        ("game", "游戏"),
        ("music", "音乐"),
        ("fun", "娱乐"),
        ("other", "其他"),
    ] {
        let selected = app.dev_app_category == key;
        categories = categories.child(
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
                .id(format!("dev-category-{key}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_dev_app_category(key, cx);
                }))
                .child(label),
        );
    }

    let mut permission_chips = h_flex().flex_wrap().gap_2();
    for (key, label) in APP_PERMISSIONS {
        let selected = app.dev_app_permissions.iter().any(|item| item == key);
        permission_chips = permission_chips.child(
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
                .id(format!("dev-perm-{key}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_dev_app_permission(key, cx);
                }))
                .child(label),
        );
    }

    page = page.child(
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(group("创建应用"))
            .child(form_field(
                "名称",
                "展示在应用目录中的名称",
                <Input as Sizable>::with_size(Input::new(&app.dev_app_name_input), Size::Small)
                    .w_full(),
            ))
            .child(form_field(
                "描述",
                "至少 20 字，说明应用做什么、需要哪些权限",
                <Input as Sizable>::with_size(
                    Input::new(&app.dev_app_description_input),
                    Size::Small,
                )
                .w_full(),
            ))
            .child(form_field(
                "官网 / 文档",
                "可选，必须为 http/https",
                <Input as Sizable>::with_size(Input::new(&app.dev_app_website_input), Size::Small)
                    .w_full(),
            ))
            .child(categories)
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::text_secondary()))
                    .child(crate::i18n::t("需要的权限")),
            )
            .child(permission_chips)
            .child(
                h_flex().justify_end().child(
                    div()
                        .h(px(30.))
                        .px_4()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::WHITE))
                        .id("dev-create-app")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.create_developer_app(cx);
                        }))
                        .child(crate::i18n::t("创建应用")),
                ),
            ),
    );

    if let Some((name, secret)) = &app.dev_app_secret {
        let value = secret.clone();
        page = page.child(
            h_flex()
                .gap_2()
                .items_center()
                .p_3()
                .rounded(px(8.))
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
                                format!("{name} client_secret (shown once)")
                            } else {
                                format!("{name} 的 client_secret（只显示一次）")
                            }),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(secret.clone()),
                        ),
                )
                .child(
                    div()
                        .h(px(26.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_channel_hover()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_primary()))
                        .id("dev-copy-secret")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(value.clone()));
                            this.dev_app_notice = Some("client_secret 已复制".into());
                            cx.notify();
                        }))
                        .child(crate::i18n::t("复制")),
                ),
        );
    }

    let dev_query = app.dev_apps_search.read(cx).value().trim().to_lowercase();
    let visible_dev_apps: Vec<(usize, &crate::net::dto::BotAppDto)> = app
        .developer_apps
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            crate::app::bot_app_matches_query(
                &item.name,
                &item.description,
                &item.owner_name,
                &dev_query,
            )
        })
        .collect();
    let mut apps = v_flex().gap_1();
    if app.developer_apps.is_empty() {
        apps = apps.child(note_row("还没有创建应用。"));
    } else if visible_dev_apps.is_empty() {
        apps = apps.child(note_row("没有匹配的应用。"));
    }
    for (index, item) in visible_dev_apps {
        let submit_id = item.id.clone();
        let withdraw_id = item.id.clone();
        let analytics_id = item.id.clone();
        let status = app_status_label(&item.review_status);
        let can_submit = matches!(item.review_status.as_str(), "draft" | "rejected");
        let can_withdraw = matches!(item.review_status.as_str(), "pending" | "approved");
        apps = apps.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_2()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    div()
                        .w(px(30.))
                        .h(px(30.))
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
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(rgb(palette::text_primary()))
                                        .child(item.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(status.1))
                                        .child(status.0),
                                ),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(format!(
                                    "{} · {} 项权限 · ★ {:.1}（{}）· 安装 {}",
                                    app_category_label(&item.category),
                                    item.permissions.len(),
                                    item.rating_average,
                                    item.rating_count,
                                    item.installations
                                )),
                        )
                        .when(!item.review_note.is_empty(), |el| {
                            el.child(
                                div()
                                    .truncate()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::danger()))
                                    .child(if crate::i18n::is_en() {
                                        format!("Review note: {}", item.review_note)
                                    } else {
                                        format!("审核意见：{}", item.review_note)
                                    }),
                            )
                        }),
                )
                .when(can_submit, |el| {
                    el.child(
                        div()
                            .h(px(26.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::accent()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::WHITE))
                            .id(format!("dev-submit-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.submit_developer_app(submit_id.clone(), cx);
                            }))
                            .child(crate::i18n::t("送审")),
                    )
                })
                .when(can_withdraw, |el| {
                    el.child(
                        div()
                            .h(px(26.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_channel_hover()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .id(format!("dev-withdraw-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.withdraw_developer_app(withdraw_id.clone(), cx);
                            }))
                            .child(crate::i18n::t("下架")),
                    )
                })
                .child(
                    div()
                        .h(px(26.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_channel_hover()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .id(format!("dev-analytics-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.load_developer_analytics(analytics_id.clone(), cx);
                        }))
                        .child(crate::i18n::t("分析")),
                ),
        );
    }
    page = page.child(
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(group("我的应用"))
            .child(
                <Input as Sizable>::with_size(Input::new(&app.dev_apps_search), Size::Small)
                    .w_full(),
            )
            .child(apps),
    );

    if let Some(app_id) = &app.dev_analytics_app {
        let app_name = app
            .developer_apps
            .iter()
            .find(|item| item.id == *app_id)
            .map(|item| item.name.clone())
            .unwrap_or_else(|| "应用分析".into());
        let mut analytics_card = v_flex()
            .w_full()
            .gap_3()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(group("应用分析"))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(app_name.clone()),
                            )
                            .child(day_chip(crate::i18n::t("近 7 天"), app.dev_analytics_days == 7, 7, cx))
                            .child(day_chip(crate::i18n::t("近 30 天"), app.dev_analytics_days == 30, 30, cx)),
                    ),
            );
        if let Some(data) = &app.dev_analytics {
            let stats = [
                ("总安装", data.total_installations),
                ("活跃安装", data.active_installations),
                ("新增安装", data.new_installations),
                ("发送消息", data.total_messages),
            ];
            let mut stat_rows = h_flex().gap_3().flex_wrap();
            for (label, value) in stats {
                stat_rows = stat_rows.child(
                    v_flex()
                        .gap_0p5()
                        .px_3()
                        .py_2()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_rail()))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_muted()))
                                .child(label),
                        )
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(value.to_string()),
                        ),
                );
            }
            analytics_card = analytics_card.child(stat_rows);

            let max_messages = data
                .daily
                .iter()
                .map(|day| day.messages)
                .max()
                .unwrap_or(0)
                .max(1);
            let mut bars = v_flex().gap_1();
            for day in &data.daily {
                let ratio = day.messages as f32 / max_messages as f32;
                bars = bars.child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .w(px(78.))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(day.date.clone()),
                        )
                        .child(
                            div().w(px(180.)).h(px(8.)).rounded_full().bg(rgb(palette::bg_rail())).child(
                                div()
                                    .w(px(2.0 + 178.0 * ratio))
                                    .h(px(8.))
                                    .rounded_full()
                                    .bg(rgb(palette::accent())),
                            ),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(day.messages.to_string()),
                        )
                        .when(day.installations > 0, |el| {
                            el.child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::success()))
                                    .child(if crate::i18n::is_en() {
                                        format!("+{} installs", day.installations)
                                    } else {
                                        format!("+{} 安装", day.installations)
                                    }),
                            )
                        }),
                );
            }
            analytics_card = analytics_card.child(
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(crate::i18n::t("每日消息")),
                    )
                    .child(bars),
            );

            if !data.servers.is_empty() {
                let mut server_rows = v_flex().gap_1();
                for row in &data.servers {
                    server_rows = server_rows.child(
                        h_flex()
                            .justify_between()
                            .items_center()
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
                                            .text_size(px(11.))
                                            .text_color(rgb(if row.active {
                                                palette::success()
                                            } else {
                                                palette::text_dim()
                                            }))
                                            .child(if row.active { "●" } else { "○" }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::text_primary()))
                                            .child(row.server_name.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(if crate::i18n::is_en() {
                                        format!("{} messages", row.messages)
                                    } else {
                                        format!("{} 条消息", row.messages)
                                    }),
                            ),
                    );
                }
                analytics_card = analytics_card.child(
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(crate::i18n::t("服务器使用")),
                        )
                        .child(server_rows),
                );
            }
        } else if let Some(note) = &app.dev_analytics_notice {
            analytics_card = analytics_card.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(note.clone()),
            );
        } else {
            analytics_card = analytics_card.child(note_row(crate::i18n::t("正在加载分析…")));
        }
        page = page.child(analytics_card);
    }
    page
}

fn day_chip(
    label: &'static str,
    active: bool,
    days: u32,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    div()
        .h(px(24.))
        .px_2()
        .flex()
        .items_center()
        .rounded(px(4.))
        .bg(rgb(if active {
            palette::accent()
        } else {
            palette::bg_rail()
        }))
        .text_size(px(10.))
        .text_color(rgb(if active {
            palette::WHITE
        } else {
            palette::text_secondary()
        }))
        .id(format!("dev-analytics-days-{days}"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_developer_analytics_days(days, cx);
        }))
        .child(label)
}

fn app_review(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    if !app.me.platform_admin {
        return shell("应用审核", "只有平台管理员可以访问此页面。");
    }
    let mut page = shell(
        "应用审核",
        "审核开发者的应用上架申请；通过后立即进入应用目录。",
    );
    if let Some(note) = &app.app_review_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(note.clone()),
        );
    }
    page = page.child(form_field(
        "审核意见",
        "拒绝时必填，会随通知发送给开发者",
        <Input as Sizable>::with_size(Input::new(&app.app_review_note), Size::Small).w_full(),
    ));

    let review_query = app.app_review_search.read(cx).value().trim().to_lowercase();
    let visible_review_apps: Vec<(usize, &crate::net::dto::BotAppDto)> = app
        .app_review_queue
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            crate::app::bot_app_matches_query(
                &item.name,
                &item.description,
                &item.owner_name,
                &review_query,
            )
        })
        .collect();
    let mut rows = v_flex().gap_1();
    if app.app_review_queue.is_empty() {
        rows = rows.child(note_row("当前没有待审应用。"));
    } else if visible_review_apps.is_empty() {
        rows = rows.child(note_row("没有匹配的待审应用。"));
    }
    for (index, item) in visible_review_apps {
        let reject_id = item.id.clone();
        let approve_id = item.id.clone();
        rows = rows.child(
            v_flex()
                .gap_1()
                .p_3()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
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
                                        .child(format!(
                                            "{} · {} · {}",
                                            item.name,
                                            app_category_label(&item.category),
                                            item.owner_name
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(format!(
                                            "提交于 {}",
                                            item.submitted_at
                                                .as_deref()
                                                .unwrap_or("")
                                                .get(0..16)
                                                .unwrap_or("")
                                                .replace('T', " ")
                                        )),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(item.description.clone()),
                )
                .when(!item.website_url.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::accent()))
                            .child(item.website_url.clone()),
                    )
                })
                .child(
                    h_flex()
                        .gap_2()
                        .justify_end()
                        .child(
                            div()
                                .h(px(26.))
                                .px_3()
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_channel_hover()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::danger()))
                                .id(format!("review-reject-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.review_developer_app(reject_id.clone(), false, cx);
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
                                .bg(rgb(palette::success()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::WHITE))
                                .id(format!("review-approve-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.review_developer_app(approve_id.clone(), true, cx);
                                }))
                                .child(crate::i18n::t("通过")),
                        ),
                ),
        );
    }
    page.child(
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(group("待审队列"))
            .child(
                <Input as Sizable>::with_size(Input::new(&app.app_review_search), Size::Small)
                    .w_full(),
            )
            .child(rows),
    )
}

// ---------------------------------------------------------------------------
// 服务器发现页审核
// ---------------------------------------------------------------------------

fn server_review(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    if !app.me.platform_admin {
        return shell("服务器审核", "只有平台管理员可以访问此页面。");
    }
    let mut page = shell(
        "服务器审核",
        "审核服务器上架发现页的申请；通过后才会出现在公开目录。",
    );
    if let Some(note) = &app.server_review_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(note.clone()),
        );
    }
    page = page.child(form_field(
        "审核意见",
        "拒绝时必填，会随通知发送给服务器所有者",
        <Input as Sizable>::with_size(Input::new(&app.server_review_note), Size::Small).w_full(),
    ));

    let review_query = app.server_review_search.read(cx).value().trim().to_lowercase();
    let visible_review_servers: Vec<(usize, &crate::net::dto::ServerReviewDto)> = app
        .server_review_queue
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            crate::app::server_review_matches_query(
                &item.name,
                &item.description,
                &item.owner_name,
                &review_query,
            )
        })
        .collect();
    let mut rows = v_flex().gap_1();
    if app.server_review_queue.is_empty() {
        rows = rows.child(note_row("当前没有待审服务器。"));
    } else if visible_review_servers.is_empty() {
        rows = rows.child(note_row("没有匹配的待审服务器。"));
    }
    for (index, item) in visible_review_servers {
        let reject_id = item.id.clone();
        let approve_id = item.id.clone();
        rows = rows.child(
            v_flex()
                .gap_1()
                .p_3()
                .rounded(px(6.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            v_flex()
                                .gap_0()
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(rgb(palette::text_primary()))
                                        .child(format!("{} · {}", item.name, item.owner_name)),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(if crate::i18n::is_en() {
                                        format!("{} members", item.member_count)
                                    } else {
                                        format!("{} 名成员", item.member_count)
                                    }),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(item.description.clone()),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .justify_end()
                        .child(
                            div()
                                .h(px(26.))
                                .px_3()
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_channel_hover()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::danger()))
                                .id(format!("server-review-reject-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.review_server_discovery(reject_id.clone(), false, cx);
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
                                .bg(rgb(palette::success()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::WHITE))
                                .id(format!("server-review-approve-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.review_server_discovery(approve_id.clone(), true, cx);
                                }))
                                .child(crate::i18n::t("通过")),
                        ),
                ),
        );
    }
    page.child(
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .child(group("待审队列"))
            .child(
                <Input as Sizable>::with_size(Input::new(&app.server_review_search), Size::Small)
                    .w_full(),
            )
            .child(rows),
    )
}

// ---------------------------------------------------------------------------
// 平台运营看板
// ---------------------------------------------------------------------------

fn ops_dashboard(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    if !app.me.platform_admin {
        return shell("运营看板", "只有平台管理员可以访问此页面。");
    }
    let mut page = shell(
        "运营看板",
        "用户、消息、服务器与审核概况；仅统计所选时间窗。",
    );
    let mut chips = h_flex().gap_2();
    for days in [7u32, 30, 90] {
        let active = app.ops_days == days;
        chips = chips.child(
            div()
                .h(px(26.))
                .px_3()
                .flex()
                .items_center()
                .rounded(px(4.))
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
                .id(format!("ops-days-{days}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_ops_days(days, cx);
                }))
                .child(if crate::i18n::is_en() {
                    format!("Last {days} days")
                } else {
                    format!("近 {days} 天")
                }),
        );
    }
    page = page.child(
        h_flex()
            .gap_2()
            .items_center()
            .child(chips)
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
                    .id("ops-export")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.export_ops_csv(cx);
                    }))
                    .child(crate::i18n::t("导出 CSV")),
            ),
    );
    if let Some(note) = &app.ops_notice {
        page = page.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(note.clone()),
        );
    }

    if let Some(data) = &app.ops_overview {
        let stats = [
            ("总用户", data.total_users.to_string()),
            ("新增用户", data.new_users.to_string()),
            ("活跃用户", data.active_users.to_string()),
            ("消息数", data.messages.to_string()),
            ("服务器", data.total_servers.to_string()),
            ("公开服务器", data.public_servers.to_string()),
            ("待处理举报", data.pending_reports.to_string()),
            ("存储占用", format_bytes(data.storage_bytes)),
        ];
        let mut tiles = h_flex().flex_wrap().gap_2();
        for (label, value) in stats {
            tiles = tiles.child(
                v_flex()
                    .w(px(140.))
                    .gap_0p5()
                    .p_3()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_sidebar()))
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_muted()))
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(value),
                    ),
            );
        }
        page = page.child(tiles);

        let max_messages = data
            .daily
            .iter()
            .map(|day| day.messages)
            .max()
            .unwrap_or(0)
            .max(1);
        let mut bars = v_flex().gap_1();
        for day in &data.daily {
            let ratio = day.messages as f32 / max_messages as f32;
            bars = bars.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(76.))
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(day.date.clone()),
                    )
                    .child(
                        div().w(px(260.)).h(px(8.)).rounded_full().bg(rgb(palette::bg_rail())).child(
                            div()
                                .w(px(2.0 + 258.0 * ratio))
                                .h(px(8.))
                                .rounded_full()
                                .bg(rgb(palette::accent())),
                        ),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(format!(
                                "{} 条 · {} 活跃",
                                day.messages, day.active_users
                            )),
                    ),
            );
        }
        page = page.child(
            v_flex()
                .w_full()
                .gap_2()
                .p_3()
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .child(group("每日消息"))
                .child(bars),
        );

        if !data.top_servers.is_empty() {
            let mut rows = v_flex().gap_1();
            for (index, server) in data.top_servers.iter().enumerate() {
                rows = rows.child(
                    h_flex()
                        .justify_between()
                        .items_center()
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
                                        .text_color(rgb(palette::text_dim()))
                                        .child(format!("#{}", index + 1)),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_primary()))
                                        .child(server.name.clone()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(if crate::i18n::is_en() {
                                    format!("{} messages", server.messages)
                                } else {
                                    format!("{} 条消息", server.messages)
                                }),
                        ),
                );
            }
            page = page.child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .p_3()
                    .rounded(px(8.))
                    .bg(rgb(palette::bg_sidebar()))
                    .child(group("消息最多的服务器"))
                    .child(rows),
            );
        }
    } else {
        page = page.child(note_row(crate::i18n::t("正在加载运营数据…")));
    }
    page
}

fn format_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = "B";
    for next in ["KB", "MB", "GB", "TB"] {
        if value < 1024.0 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    if unit == "B" {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {unit}")
    }
}
