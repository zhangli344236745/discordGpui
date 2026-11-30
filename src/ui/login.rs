//! 启动 / 登录界面：健康检查、登录、注册与首屏同步态。

use gpui_kit::*;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::{AuthStatus, DiscordApp, LoginMode};
use crate::ui::theme::palette;

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let register = app.login_mode == LoginMode::Register;
    let forgot = app.login_mode == LoginMode::Forgot;
    let (title, subtitle) = match app.auth_status {
        AuthStatus::Checking => ("正在连接", "检查后端是否可达…"),
        AuthStatus::Booting => ("正在同步", "拉取账号、服务器与私信数据"),
        AuthStatus::Login if forgot => ("找回密码", "输入邮箱获取重置码，再设置新密码"),
        AuthStatus::Login if register => ("创建账号", "只需要邮箱、密码和用户名"),
        AuthStatus::Login => ("欢迎回来", "登录后开始聊天"),
        AuthStatus::Demo | AuthStatus::Ready => ("Discord", ""),
    };

    let mut card = v_flex()
        .w(px(420.))
        .gap_4()
        .p_6()
        .rounded(px(12.))
        .bg(rgb(palette::bg_chat()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(subtitle),
                ),
        );

    match app.auth_status {
        AuthStatus::Checking => {
            card = card.child(
                v_flex()
                    .gap_2()
                    .py_4()
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(palette::text_secondary()))
                            .child("正在探测 /api/v1/health…"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_dim()))
                            .child("如果后端未启动，会自动进入离线演示模式。"),
                    ),
            );
        }
        AuthStatus::Booting => {
            card = card.child(
                v_flex()
                    .gap_2()
                    .py_4()
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(app.boot_message.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_dim()))
                            .child("同步完成后进入主界面。"),
                    ),
            );
        }
        AuthStatus::Login => {
            card = card
                .child(field(
                    "邮箱",
                    <Input as Sizable>::with_size(Input::new(&app.login_email), Size::Small).w_full(),
                ))
                .when(!forgot, |el| {
                    el.child(field(
                        "密码",
                        <Input as Sizable>::with_size(Input::new(&app.login_password), Size::Small)
                            .w_full(),
                    ))
                });
            if register {
                card = card.child(field(
                    "用户名",
                    <Input as Sizable>::with_size(Input::new(&app.login_username), Size::Small)
                        .w_full(),
                ));
            }
            if forgot {
                card = card
                    .child(field(
                        "重置码",
                        <Input as Sizable>::with_size(Input::new(&app.login_reset_token), Size::Small)
                            .w_full(),
                    ))
                    .child(field(
                        "新密码",
                        <Input as Sizable>::with_size(
                            Input::new(&app.login_new_password),
                            Size::Small,
                        )
                        .w_full(),
                    ));
            }
            if let Some(error) = app.login_error.clone() {
                card = card.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::danger()))
                        .child(error),
                );
            }
            if let Some(notice) = app.login_notice.clone() {
                card = card.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::success()))
                        .child(notice),
                );
            }
            card = card
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .id("login-remember")
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_login_remember(cx)))
                        .child(
                            div()
                                .w(px(16.))
                                .h(px(16.))
                                .rounded(px(3.))
                                .border_1()
                                .border_color(rgb(if app.login_remember {
                                    palette::accent()
                                } else {
                                    palette::border_default()
                                }))
                                .bg(rgb(if app.login_remember {
                                    palette::accent()
                                } else {
                                    palette::bg_composer()
                                }))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(11.))
                                .text_color(rgb(palette::WHITE))
                                .child(if app.login_remember { "✓" } else { "" }),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .child("记住我（保存 refresh token）"),
                        ),
                )
                .when(forgot, |el| {
                    el.child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(38.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(5.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(13.))
                                    .text_color(rgb(palette::text_primary()))
                                    .id("login-send-reset")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.send_password_reset(cx)
                                    }))
                                    .child("发送重置码"),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(38.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(5.))
                                    .bg(rgb(if app.login_busy {
                                        palette::bg_composer()
                                    } else {
                                        palette::accent()
                                    }))
                                    .text_color(rgb(palette::WHITE))
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .id("login-submit-reset")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.submit_password_reset(cx)
                                    }))
                                    .child(if app.login_busy {
                                        "请稍候…"
                                    } else {
                                        "重置密码"
                                    }),
                            ),
                    )
                })
                .when(!forgot, |el| {
                    el.child(
                        div()
                            .w_full()
                            .h(px(38.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.))
                            .bg(rgb(if app.login_busy {
                                palette::bg_composer()
                            } else {
                                palette::accent()
                            }))
                            .text_color(rgb(palette::WHITE))
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .id("login-submit")
                            .on_click(cx.listener(|this, _, _, cx| this.submit_auth(cx)))
                            .child(if app.login_busy {
                                "请稍候…"
                            } else if register {
                                "注册并进入"
                            } else {
                                "登录"
                            }),
                    )
                })
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .when(!register, |el| {
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::accent()))
                                    .id("login-forgot")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if this.login_mode == LoginMode::Forgot {
                                            this.toggle_login_mode(cx);
                                        } else {
                                            this.open_forgot_password(cx);
                                        }
                                    }))
                                    .child(if forgot {
                                        "返回登录"
                                    } else {
                                        "忘记密码？"
                                    }),
                            )
                        })
                        .when(!forgot, |el| {
                            el.child(
                                h_flex()
                                    .gap_1()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(rgb(palette::text_muted()))
                                            .child(if register {
                                                "已有账号？"
                                            } else {
                                                "还没有账号？"
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(rgb(palette::accent()))
                                            .id("login-toggle-mode")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.toggle_login_mode(cx)
                                            }))
                                            .child(if register { "去登录" } else { "注册" }),
                                    ),
                            )
                        }),
                )
                .when(!register, |el| {
                    el.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .id("login-fill-demo")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.fill_demo_account(window, cx)
                            }))
                            .child("使用演示账号：demo@example.com / password123"),
                    )
                });
            if app
                .login_error
                .as_deref()
                .is_some_and(|error| error.starts_with("首屏同步"))
            {
                card = card.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::accent()))
                        .id("login-retry-boot")
                        .on_click(cx.listener(|this, _, _, cx| this.retry_boot(cx)))
                        .child("重试首屏同步"),
                );
            }
        }
        AuthStatus::Demo | AuthStatus::Ready => {}
    }

    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(palette::bg_sidebar()))
        .text_color(rgb(palette::text_message()))
        .child(card)
        .into_any_element()
}

fn field(label: &'static str, input: impl IntoElement) -> Div {
    v_flex()
        .gap_1()
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_secondary()))
                .child(label),
        )
        .child(input)
}
