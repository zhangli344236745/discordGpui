use gpui_kit::*;

use crate::app::{CallMode, DiscordApp};
use crate::ui::theme::palette;
use crate::ui::{avatar, filter_chip, ico};
use crate::ui::widgets::ClickHandler;

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

/// 资料卡宽度与高度估算，用于把弹层约束在窗口内。
const CARD_WIDTH: f32 = 324.;
const CARD_HEIGHT_ESTIMATE: f32 = 560.;
/// 弹层与锚点 / 窗口边缘的间距。
const CARD_GAP: f32 = 12.;
const CARD_MARGIN: f32 = 8.;

/// 根据点击锚点计算资料卡左上角位置（窗口坐标）：
/// 优先弹在光标右侧，右侧放不下则翻到左侧；再夹回窗口内。
pub fn place_profile_card(anchor: (f32, f32), viewport: (f32, f32)) -> (f32, f32) {
    let (ax, ay) = anchor;
    let (vw, vh) = viewport;
    let right_left = ax + CARD_GAP;
    let left = if right_left + CARD_WIDTH <= vw - CARD_MARGIN {
        right_left
    } else {
        ax - CARD_GAP - CARD_WIDTH
    };
    let max_left = (vw - CARD_WIDTH - CARD_MARGIN).max(CARD_MARGIN);
    let left = left.clamp(CARD_MARGIN, max_left);
    let max_top = (vh - CARD_HEIGHT_ESTIMATE - CARD_MARGIN).max(CARD_MARGIN);
    let top = (ay - 24.).clamp(CARD_MARGIN, max_top);
    (left, top)
}

/// 两个 0xRRGGBB 颜色的线性混合，t=0 取 a，t=1 取 b。
fn blend(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        (ca + (cb - ca) * t).round().clamp(0., 255.) as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// 给 0xRRGGBB 颜色补上 alpha，得到 gpui 的 0xRRGGBBAA。
fn with_alpha(hex: u32, alpha: u8) -> u32 {
    ((hex & 0x00ff_ffff) << 8) | alpha as u32
}

/// 卡片内统一的方形图标按钮（通话等次要操作）。
fn card_icon_button(
    icon: IconName,
    id: &'static str,
    active: bool,
    handler: Box<ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> Stateful<Div> {
    div()
        .w(px(36.))
        .h(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(rgb(if active {
            palette::bg_channel_selected()
        } else {
            palette::bg_rail()
        }))
        .text_color(rgb(if active {
            palette::text_primary()
        } else {
            palette::text_secondary()
        }))
        .hover(|el| {
            el.bg(rgb(palette::bg_toolbar_hover()))
                .text_color(rgb(palette::text_primary()))
        })
        .child(ico(icon, Size::Small))
        .id(id)
        .on_click(cx.listener(move |this, _, window, cx| {
            handler(this, window, cx);
            cx.notify();
        }))
}

/// 用户资料卡弹层：点击消息作者或成员弹出，展示身份信息并提供私信入口。
/// 绝对定位，由 app 顶层 Render 挂到相对定位的根容器上，位置由点击锚点决定。
pub fn render(
    app: &DiscordApp,
    window: &Window,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let target = match app.profile_target {
        Some(name) => name,
        None => return div(),
    };
    let viewport = window.viewport_size();
    let (left, top) = place_profile_card(
        app.profile_anchor.unwrap_or((120., 120.)),
        (viewport.width.into(), viewport.height.into()),
    );
    let info = app.profile_info(target);
    let call_target = info.name;
    let is_friend = app.friends.iter().any(|friend| friend.name == info.name);
    let target_note = info
        .user_id
        .as_ref()
        .and_then(|user_id| app.friend_notes.get(user_id))
        .cloned()
        .unwrap_or_default();
    let call_mode = app
        .dm_call
        .as_ref()
        .filter(|call| call.friend == call_target)
        .map(|call| call.mode);

    // 横幅不用生硬的纯色块：以头像色为主，向卡片底色柔和过渡，再叠两个低透明度光斑。
    let banner_from = blend(info.color, 0xffffff, 0.08);
    let banner_to = blend(info.color, palette::bg_footer(), 0.58);
    let glow_strong = with_alpha(blend(info.color, 0xffffff, 0.45), 0x38);
    let glow_soft = with_alpha(0xffffff, 0x14);
    let online_color = if info.online {
        palette::online()
    } else {
        palette::text_dim()
    };

    let close_button = div()
        .absolute()
        .top(px(8.))
        .right(px(8.))
        .w(px(26.))
        .h(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgba(0x0000004d))
        .text_color(rgb(palette::WHITE))
        .hover(|el| el.bg(rgba(0x00000099)))
        .child(ico(IconName::X, Size::XSmall))
        .id("profile-close")
        .on_click(cx.listener(|this, _, _, cx| {
            this.close_profile();
            cx.notify();
        }));

    let banner = div()
        .relative()
        .h(px(76.))
        .w_full()
        .overflow_hidden()
        .bg(linear_gradient(
            125.,
            linear_color_stop(rgb(banner_from), 0.),
            linear_color_stop(rgb(banner_to), 1.),
        ))
        .child(
            div()
                .absolute()
                .right(px(-22.))
                .top(px(-34.))
                .w(px(104.))
                .h(px(104.))
                .rounded_full()
                .bg(rgba(glow_strong)),
        )
        .child(
            div()
                .absolute()
                .right(px(52.))
                .top(px(38.))
                .w(px(46.))
                .h(px(46.))
                .rounded_full()
                .bg(rgba(glow_soft)),
        )
        .child(close_button);

    let role_chips = h_flex()
        .flex_wrap()
        .gap_1()
        .children(info.roles.iter().map(|role| {
            let color = app.role_color(role);
            let role_name = (*role).to_string();
            let icon = app
                .roles
                .iter()
                .find(|item| item.name == *role)
                .map(|item| item.icon.as_str())
                .unwrap_or("");
            div()
                .px_2()
                .py(px(2.))
                .rounded_full()
                .bg(rgb(palette::bg_channel_selected()))
                .text_size(px(11.))
                .text_color(rgb(color))
                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                .id(format!("profile-role-{role}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.filter_members_by_role(role_name.clone(), window, cx);
                }))
                .child(if icon.is_empty() {
                    (*role).to_string()
                } else {
                    format!("{icon} {role}")
                })
        }));

    let identity = v_flex()
        .gap_2()
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette::text_primary()))
                .child(info.name),
        )
        .child(
            h_flex()
                .flex_wrap()
                .gap_2()
                .items_center()
                .child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_muted()))
                        .child(
                            div()
                                .w(px(8.))
                                .h(px(8.))
                                .rounded_full()
                                .bg(rgb(online_color)),
                        )
                        .child(if info.online { "在线" } else { "离线" }),
                )
                .when(!info.roles.is_empty(), |el| {
                    el.child(div().w(px(1.)).h(px(10.)).bg(rgb(palette::bg_divider())))
                        .child(role_chips)
                }),
        );

    let activity = h_flex()
        .gap_2()
        .items_start()
        .p_3()
        .rounded(px(8.))
        .bg(rgb(palette::bg_rail()))
        .child(
            div()
                .mt(px(1.))
                .text_color(rgb(palette::accent()))
                .child(ico(IconName::Sparkles, Size::XSmall)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(rgb(palette::text_secondary()))
                .child(info.activity),
        );

    let meta = h_flex()
        .items_center()
        .justify_between()
        .gap_2()
        .when(info.joined.is_some(), |el| {
            el.child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(ico(IconName::CalendarDays, Size::XSmall))
                    .child(info.joined.clone().unwrap_or_default()),
            )
        })
        .when(info.user_id.is_some(), |el| {
            let user_id = info.user_id.clone().unwrap_or_default();
            el.child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .px_2()
                    .py(px(3.))
                    .rounded(px(4.))
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .hover(|el| {
                        el.bg(rgb(palette::bg_rail()))
                            .text_color(rgb(palette::text_link()))
                    })
                    .id("profile-copy-id")
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(user_id.clone()));
                    }))
                    .child(ico(IconName::Copy, Size::XSmall))
                    .child(crate::i18n::t("复制 ID")),
            )
        });

    let mut body = v_flex()
        .px_4()
        .pb_4()
        .gap_3()
        .child(
            h_flex().relative().mt(px(-40.)).child(
                div()
                    .p(px(3.))
                    .rounded_full()
                    .bg(rgb(palette::bg_footer()))
                    .child(avatar(
                        info.name.chars().next().unwrap_or('?'),
                        info.color,
                        px(72.),
                        info.online,
                    )),
            ),
        )
        .child(identity)
        .when(!info.activity.is_empty(), |el| el.child(activity));

    if is_friend && info.user_id.is_some() {
        let user_id = info.user_id.clone().unwrap_or_default();
        let target_name = info.name.to_string();
        let note = target_note.clone();
        let note_empty = note.is_empty();
        body = body.child(
            v_flex()
                .w_full()
                .gap_2()
                .p_3()
                .rounded(px(8.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(palette::text_dim()))
                                .child(crate::i18n::t("备注")),
                        )
                        .child(filter_chip(
                            if note_empty {
                                crate::i18n::t("添加备注")
                            } else {
                                crate::i18n::t("编辑备注")
                            },
                            false,
                            "profile-edit-note",
                            Box::new(move |this, window, cx| {
                                this.open_friend_note(
                                    user_id.clone(),
                                    target_name.clone(),
                                    window,
                                    cx,
                                )
                            }),
                            cx,
                        )),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .text_color(rgb(if note_empty {
                            palette::text_dim()
                        } else {
                            palette::text_secondary()
                        }))
                        .child(if note_empty {
                            crate::i18n::t("仅自己可见").to_string()
                        } else {
                            note
                        }),
                )
                .when(app.friend_note_notice.is_some(), |el| {
                    el.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::danger()))
                            .child(app.friend_note_notice.clone().unwrap_or_default()),
                    )
                }),
        );
    }

    if app.profile_mutual_loaded
        && (!app.profile_mutual_servers.is_empty()
            || !app.profile_mutual_friends.is_empty()
            || app.profile_mutual_dms > 0)
    {
        let mut panel = v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_rail()))
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette::text_dim()))
                    .child(ico(IconName::Users, Size::XSmall))
                    .child(crate::i18n::t("共同关系")),
            );
        if !app.profile_mutual_servers.is_empty() {
            let mut chips = h_flex().flex_wrap().gap_1();
            for (index, name) in app.profile_mutual_servers.iter().enumerate() {
                let target = name.clone();
                chips = chips.child(filter_chip(
                    name.clone(),
                    false,
                    format!("profile-mutual-server-{index}"),
                    Box::new(move |this, window, cx| {
                        this.jump_to_mutual_server(target.clone(), window, cx)
                    }),
                    cx,
                ));
            }
            panel = panel.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("共同服务器")),
                    )
                    .child(chips),
            );
        }
        if !app.profile_mutual_friends.is_empty() {
            let mut chips = h_flex().flex_wrap().gap_1();
            for (index, name) in app.profile_mutual_friends.iter().enumerate() {
                let target = name.clone();
                chips = chips.child(filter_chip(
                    name.clone(),
                    false,
                    format!("profile-mutual-friend-{index}"),
                    Box::new(move |this, _, cx| this.open_mutual_friend(target.clone(), cx)),
                    cx,
                ));
            }
            panel = panel.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("共同好友")),
                    )
                    .child(chips),
            );
        }
        if app.profile_mutual_dms > 0 {
            panel = panel.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(format!(
                        "{} · {}",
                        crate::i18n::t("共同私信"),
                        app.profile_mutual_dms
                    )),
            );
        }
        body = body.child(panel);
    }

    body = body.child(meta).child(
        div()
            .h(px(1.))
            .w_full()
            .bg(rgb(palette::bg_divider())),
    );

    let send_button = h_flex()
        .flex_1()
        .h(px(36.))
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(px(6.))
        .bg(rgb(palette::accent()))
        .text_color(rgb(palette::WHITE))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|el| el.bg(rgb(palette::accent_hover())))
        .child(ico(IconName::MessageSquare, Size::XSmall))
        .child(crate::i18n::t("发消息"))
        .id("profile-send-dm")
        .on_click(cx.listener(|this, _, window, cx| {
            if let Some(name) = this.profile_target {
                this.open_dm(name.to_string(), window, cx);
            }
        }));

    let voice_button = card_icon_button(
        IconName::Phone,
        "profile-voice-call",
        call_mode == Some(CallMode::Voice),
        Box::new(move |this, _, cx| {
            this.start_dm_call(call_target.to_string(), CallMode::Voice, cx);
        }),
        cx,
    );
    let video_button = card_icon_button(
        IconName::Video,
        "profile-video-call",
        call_mode == Some(CallMode::Video),
        Box::new(move |this, _, cx| {
            this.start_dm_call(call_target.to_string(), CallMode::Video, cx);
        }),
        cx,
    );

    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(CARD_WIDTH))
        .rounded(px(12.))
        .bg(rgb(palette::bg_footer()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .overflow_hidden()
        .child(banner)
        .child(body.child(
            h_flex()
                .gap_2()
                .mt_1()
                .child(send_button)
                .child(voice_button)
                .child(video_button),
        ))
}

#[cfg(test)]
mod tests {
    use super::{CARD_MARGIN, CARD_WIDTH, blend, place_profile_card, with_alpha};

    #[test]
    fn opens_to_right_of_anchor_when_space_allows() {
        let (left, top) = place_profile_card((270., 180.), (1600., 900.));
        assert_eq!(left, 282.);
        assert_eq!(top, 156.);
    }

    #[test]
    fn flips_to_left_near_right_edge() {
        let (left, _) = place_profile_card((1500., 180.), (1600., 900.));
        assert_eq!(left, 1500. - 12. - CARD_WIDTH);
    }

    #[test]
    fn clamps_inside_small_viewport() {
        let (left, top) = place_profile_card((50., 50.), (320., 600.));
        assert!(left >= CARD_MARGIN);
        assert!(top >= CARD_MARGIN);
        let (left, top) = place_profile_card((1580., 880.), (1600., 900.));
        assert!(left + CARD_WIDTH <= 1600. - CARD_MARGIN + 0.01);
        assert!(top <= 900. - CARD_MARGIN);
    }

    #[test]
    fn blends_and_adds_alpha() {
        assert_eq!(blend(0x000000, 0xffffff, 0.5), 0x808080);
        assert_eq!(blend(0x336699, 0x336699, 0.3), 0x336699);
        assert_eq!(with_alpha(0x112233, 0x4d), 0x1122334d);
    }
}
