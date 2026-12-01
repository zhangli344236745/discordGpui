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
    let lang = app.language;
    let tr = |key: &str| crate::i18n::tr(lang, key);
    let (title, subtitle) = match app.auth_status {
        AuthStatus::Checking => (tr("login.checking"), tr("login.checking.sub")),
        AuthStatus::Booting => (tr("login.booting"), tr("login.booting.sub")),
        AuthStatus::Login if forgot => (tr("login.forgot"), tr("login.forgot.sub")),
        AuthStatus::Login if register => (tr("login.register"), tr("login.register.sub")),
        AuthStatus::Login => (tr("login.welcome"), tr("login.welcome.sub")),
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
                            .child(if lang == crate::i18n::Language::En {
                                "Probing /api/v1/health…"
                            } else {
                                "正在探测 /api/v1/health…"
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(palette::text_dim()))
                            .child(if lang == crate::i18n::Language::En {
                                "If the backend is down, offline demo mode starts automatically."
                            } else {
                                "如果后端未启动，会自动进入离线演示模式。"
                            }),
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
                            .child(if lang == crate::i18n::Language::En {
                                "The main window opens when sync completes."
                            } else {
                                "同步完成后进入主界面。"
                            }),
                    ),
            );
        }
        AuthStatus::Login => {
            card = card
                .child(field(
                    tr("login.email"),
                    <Input as Sizable>::with_size(Input::new(&app.login_email), Size::Small).w_full(),
                ))
                .when(!forgot, |el| {
                    el.child(field(
                        tr("login.password"),
                        <Input as Sizable>::with_size(Input::new(&app.login_password), Size::Small)
                            .w_full(),
                    ))
                });
            if register {
                card = card.child(field(
                    tr("login.username"),
                    <Input as Sizable>::with_size(Input::new(&app.login_username), Size::Small)
                        .w_full(),
                ));
            }
            if forgot {
                card = card
                    .child(field(
                        tr("login.reset_code"),
                        <Input as Sizable>::with_size(Input::new(&app.login_reset_token), Size::Small)
                            .w_full(),
                    ))
                    .child(field(
                        tr("login.new_password"),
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
                                .child(tr("login.remember")),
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
                                    .child(tr("login.send_reset")),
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
                                        tr("login.reset_submit")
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
                                tr("login.register_submit")
                            } else {
                                tr("login.submit")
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
                                        tr("login.back")
                                    } else {
                                        tr("login.forgot_link")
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
                                                tr("login.have_account")
                                            } else {
                                                tr("login.no_account")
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
                                            .child(if register {
                                                tr("login.go_login")
                                            } else {
                                                tr("login.register_link")
                                            }),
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
                            .child(tr("login.demo")),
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
                        .child(tr("login.retry")),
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
