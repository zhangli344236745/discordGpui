//! 按域分组的请求构造。UI 只调用这些函数，不直接拼 URL。
//!
//! C0 覆盖认证、用户、服务器、频道、消息、好友、私信的读路径与少量写路径；
//! 其余域在后续阶段继续补。
#![allow(dead_code)]

use serde_json::{json, Value};

use super::Method;

#[derive(Clone, Debug, PartialEq)]
pub struct ApiRequest {
    pub method: Method,
    pub path: String,
    pub body: Option<Value>,
}

impl ApiRequest {
    pub fn new(method: Method, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            body: None,
        }
    }

    pub fn with_body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }
}

// ---------------------------------------------------------------------------
// 系统与认证
// ---------------------------------------------------------------------------

fn encode_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn search(
    q: &str,
    scope: &str,
    server_id: Option<&str>,
    before: Option<&str>,
    limit: u32,
) -> ApiRequest {
    let mut path = format!(
        "/api/v1/search?q={}&scope={}&limit={limit}",
        encode_component(q),
        scope
    );
    if let Some(server_id) = server_id {
        path.push_str("&server_id=");
        path.push_str(server_id);
    }
    if let Some(before) = before {
        path.push_str("&before=");
        path.push_str(before);
    }
    ApiRequest::new(Method::Get, path)
}

pub fn forum_posts(channel_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/channels/{channel_id}/posts"))
}

pub fn forum_post(post_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/posts/{post_id}"))
}

pub fn create_forum_post(channel_id: &str, title: &str, body: &str, tags: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/posts")).with_body(json!({
        "title": title,
        "body": body,
        "tags": tags,
    }))
}

pub fn create_forum_reply(post_id: &str, body: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/posts/{post_id}/replies"))
        .with_body(json!({ "body": body }))
}

pub fn patch_forum_post(post_id: &str, pinned: Option<bool>, locked: Option<bool>) -> ApiRequest {
    let mut payload = serde_json::Map::new();
    if let Some(value) = pinned {
        payload.insert("pinned".into(), Value::from(value));
    }
    if let Some(value) = locked {
        payload.insert("locked".into(), Value::from(value));
    }
    ApiRequest::new(Method::Patch, format!("/api/v1/posts/{post_id}"))
        .with_body(Value::Object(payload))
}

pub fn create_poll(
    channel_id: &str,
    question: &str,
    options: &[String],
    multi: bool,
    client_nonce: &str,
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/polls")).with_body(json!({
        "question": question,
        "options": options,
        "multi": multi,
        "client_nonce": client_nonce,
    }))
}

pub fn vote_poll(poll_id: &str, option_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/polls/{poll_id}/votes"))
        .with_body(json!({ "option_id": option_id }))
}

pub fn clear_poll_vote(poll_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/polls/{poll_id}/votes"))
}

pub fn close_poll(poll_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/polls/{poll_id}/close"))
}

pub fn create_thread(message_id: &str, title: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/messages/{message_id}/threads"))
        .with_body(json!({ "title": title }))
}

pub fn create_thread_reply(thread_id: &str, content: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/threads/{thread_id}/replies"))
        .with_body(json!({ "content": content }))
}

pub fn server_events(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/events"))
}

pub fn create_event(
    server_id: &str,
    title: &str,
    description: &str,
    category: &str,
    channel_id: Option<&str>,
    starts_at: &str,
    duration_minutes: u32,
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/events")).with_body(json!({
        "title": title,
        "description": description,
        "category": category,
        "channel_id": channel_id,
        "starts_at": starts_at,
        "duration_minutes": duration_minutes,
    }))
}

pub fn update_event(
    event_id: &str,
    title: &str,
    description: &str,
    category: &str,
    channel_id: Option<&str>,
    starts_at: &str,
    duration_minutes: u32,
) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/events/{event_id}")).with_body(json!({
        "title": title,
        "description": description,
        "category": category,
        "channel_id": channel_id,
        "starts_at": starts_at,
        "duration_minutes": duration_minutes,
    }))
}

pub fn delete_event(event_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/events/{event_id}"))
}

pub fn rsvp_event(
    event_id: &str,
    going: bool,
    reminder_minutes: Option<u32>,
) -> ApiRequest {
    let mut body = json!({ "going": going });
    if let Some(minutes) = reminder_minutes {
        body["reminder_minutes"] = json!(minutes);
    }
    ApiRequest::new(Method::Put, format!("/api/v1/events/{event_id}/rsvp"))
        .with_body(body)
}

pub fn event_feed_status(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/events/feed-token"),
    )
}

pub fn translation_target() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/users/@me/translation-target")
}

pub fn set_translation_target(target: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, "/api/v1/users/@me/translation-target")
        .with_body(json!({ "target": target }))
}

pub fn set_translation_hide_original(hide: bool) -> ApiRequest {
    ApiRequest::new(Method::Patch, "/api/v1/users/@me/translation-target")
        .with_body(json!({ "hide_original": hide }))
}

pub fn reset_translation_preferences() -> ApiRequest {
    ApiRequest::new(Method::Patch, "/api/v1/users/@me/translation-target")
        .with_body(json!({ "target": "", "hide_original": false }))
}

pub fn discover_favorites() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/users/@me/discover-favorites")
}

pub fn add_discover_favorite(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/users/@me/discover-favorites/{server_id}"),
    )
}

pub fn remove_discover_favorite(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/users/@me/discover-favorites/{server_id}"),
    )
}

pub fn channel_favorites() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/users/@me/channel-favorites")
}

pub fn add_channel_favorite(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/users/@me/channel-favorites/{channel_id}"),
    )
}

pub fn reorder_channel_favorites(order: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Put, "/api/v1/users/@me/channel-favorites/order")
        .with_body(json!({ "order": order }))
}

pub fn remove_channel_favorite(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/users/@me/channel-favorites/{channel_id}"),
    )
}

pub fn server_folders() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/users/@me/server-folders")
}

pub fn create_server_folder(name: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/users/@me/server-folders")
        .with_body(json!({ "name": name }))
}

pub fn rename_server_folder(folder_id: &str, name: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/users/@me/server-folders/{folder_id}"),
    )
    .with_body(json!({ "name": name }))
}

pub fn set_server_folder_collapsed(folder_id: &str, collapsed: bool) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/users/@me/server-folders/{folder_id}"),
    )
    .with_body(json!({ "collapsed": collapsed }))
}

pub fn set_server_folder_servers(folder_id: &str, server_ids: &[String]) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/users/@me/server-folders/{folder_id}"),
    )
    .with_body(json!({ "server_ids": server_ids }))
}

pub fn set_server_folder_color(folder_id: &str, color: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/users/@me/server-folders/{folder_id}"),
    )
    .with_body(json!({ "color": color }))
}

pub fn reorder_server_folders(order: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Put, "/api/v1/users/@me/server-folders/order")
        .with_body(json!({ "order": order }))
}

pub fn delete_server_folder(folder_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/users/@me/server-folders/{folder_id}"),
    )
}

pub fn member_notes(
    server_id: &str,
    user_id: &str,
    author_id: Option<&str>,
    days: Option<u32>,
    archived: &str,
) -> ApiRequest {
    let mut path = format!("/api/v1/servers/{server_id}/members/{user_id}/notes");
    let mut params: Vec<String> = vec![format!("archived={archived}")];
    if let Some(author_id) = author_id {
        params.push(format!("author_id={}", encode_component(author_id)));
    }
    if let Some(days) = days {
        params.push(format!("days={days}"));
    }
    path.push('?');
    path.push_str(&params.join("&"));
    ApiRequest::new(Method::Get, path)
}

pub fn prune_member_notes(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/member-notes/prune"),
    )
    .with_body(json!({ "days": days }))
}

pub fn server_member_notes(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/member-notes"),
    )
}

pub fn add_member_note(server_id: &str, user_id: &str, content: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/members/{user_id}/notes"),
    )
    .with_body(json!({ "content": content }))
}

pub fn delete_member_note(server_id: &str, user_id: &str, note_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/members/{user_id}/notes/{note_id}"),
    )
}

pub fn archive_member_note(server_id: &str, user_id: &str, note_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/members/{user_id}/notes/{note_id}/archive"),
    )
}

pub fn restore_member_note(server_id: &str, user_id: &str, note_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/members/{user_id}/notes/{note_id}/restore"),
    )
}

pub fn member_analytics(
    server_id: &str,
    days: u32,
    source: Option<&str>,
) -> ApiRequest {
    let mut path = format!("/api/v1/servers/{server_id}/member-analytics?days={days}");
    if let Some(source) = source {
        path.push_str(&format!("&source={source}"));
    }
    ApiRequest::new(Method::Get, path)
}

pub fn create_event_feed(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/events/feed-token"),
    )
}

pub fn revoke_event_feed(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/events/feed-token"),
    )
}

pub fn event_attendees(event_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/events/{event_id}/attendees"),
    )
}

pub fn checkin_event(event_id: &str, checked_in: bool) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/events/{event_id}/checkin"))
        .with_body(json!({ "checked_in": checked_in }))
}

pub fn server_welcome(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/welcome"))
}

pub fn accept_welcome(server_id: &str, rule_agreed: bool, channels: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/welcome/accept")).with_body(
        json!({ "rule_agreed": rule_agreed, "channels": channels }),
    )
}

pub fn server_boosts(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/boosts"))
}

pub fn toggle_boost(server_id: &str, active: bool) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/servers/{server_id}/boosts/me"))
        .with_body(json!({ "active": active }))
}

pub fn bot_apps() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/apps")
}

pub fn my_bot_apps() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/apps/mine")
}

pub fn create_bot_app(
    name: &str,
    description: &str,
    category: &str,
    website_url: &str,
    permissions: &[String],
) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/apps").with_body(json!({
        "name": name,
        "description": description,
        "category": category,
        "website_url": website_url,
        "scopes": ["bot", "applications.commands"],
        "permissions": permissions,
    }))
}

pub fn rate_bot_app(app_id: &str, rating: u32) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/apps/{app_id}/rating"))
        .with_body(json!({ "rating": rating }))
}

pub fn bot_app_analytics(app_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/apps/{app_id}/analytics?days={days}"),
    )
}

pub fn submit_bot_app(app_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/apps/{app_id}/submit"))
}

pub fn withdraw_bot_app(app_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/apps/{app_id}/withdraw"))
}

pub fn admin_bot_apps(status: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/admin/bot-apps?status={status}"),
    )
}

pub fn review_bot_app(app_id: &str, decision: &str, note: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/admin/bot-apps/{app_id}/review"),
    )
    .with_body(json!({ "decision": decision, "note": note }))
}

pub fn install_bot_app(app_id: &str, server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/apps/{app_id}/install/{server_id}"),
    )
}

pub fn stage(channel_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/channels/{channel_id}/stage"))
}

pub fn start_stage(channel_id: &str, topic: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/stage"))
        .with_body(json!({ "topic": topic }))
}

pub fn join_stage(stage_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/stages/{stage_id}/join"))
}

pub fn request_stage_speak(stage_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/stages/{stage_id}/request"))
}

pub fn promote_stage_speaker(stage_id: &str, user_id: &str, role: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/stages/{stage_id}/speakers/{user_id}"),
    )
    .with_body(json!({ "role": role }))
}

pub fn leave_stage(stage_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/stages/{stage_id}/leave"))
}

pub fn end_stage(stage_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/stages/{stage_id}/end"))
}

pub fn latest_release(platform: &str, arch: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/releases/latest?platform={platform}&arch={arch}"),
    )
}

pub fn support_tickets() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/support/tickets")
}

pub fn create_support_ticket(category: &str, subject: &str, body: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/support/tickets").with_body(json!({
        "category": category,
        "subject": subject,
        "body": body,
    }))
}

pub fn service_sla(days: u32) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/status/sla?days={days}"))
}

pub fn service_status() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/status")
}

pub fn invite_analytics(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/invite-analytics"),
    )
}

pub fn voice_analytics(
    server_id: &str,
    days: u32,
    channel_id: Option<&str>,
    user_id: Option<&str>,
) -> ApiRequest {
    let mut path = format!("/api/v1/servers/{server_id}/voice/analytics?days={days}");
    if let Some(channel_id) = channel_id {
        path.push_str(&format!("&channel_id={channel_id}"));
    }
    if let Some(user_id) = user_id {
        path.push_str(&format!("&user_id={user_id}"));
    }
    ApiRequest::new(Method::Get, path)
}

pub fn voice_sessions(
    server_id: &str,
    days: u32,
    channel_id: Option<&str>,
    user_id: Option<&str>,
    limit: u32,
    offset: u32,
) -> ApiRequest {
    let mut path = format!(
        "/api/v1/servers/{server_id}/voice/analytics/sessions?days={days}&limit={limit}&offset={offset}"
    );
    if let Some(channel_id) = channel_id {
        path.push_str(&format!("&channel_id={channel_id}"));
    }
    if let Some(user_id) = user_id {
        path.push_str(&format!("&user_id={user_id}"));
    }
    ApiRequest::new(Method::Get, path)
}

pub fn set_server_preview_channel(
    server_id: &str,
    channel_id: Option<&str>,
) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/servers/{server_id}/discover/preview-channel"),
    )
    .with_body(json!({ "channel_id": channel_id }))
}

pub fn discover_server_detail(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/discover/servers/{server_id}"),
    )
}

pub fn discover_recommended(limit: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/discover/recommended?limit={limit}"),
    )
}

pub fn discover_servers(
    category: &str,
    tag: &str,
    sort: &str,
    offset: usize,
    limit: usize,
) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!(
            "/api/v1/discover/servers?category={category}&tag={tag}&sort={sort}&offset={offset}&limit={limit}"
        ),
    )
}

pub fn join_discover_server(server_id: &str, answers: &[String]) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/discover/servers/{server_id}/join"),
    )
    .with_body(json!({ "answers": answers }))
}

pub fn play_soundboard(channel_id: &str, sound_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/channels/{channel_id}/soundboard/{sound_id}/play"),
    )
}

pub fn soundboard(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/soundboard"),
    )
}

pub fn create_sound(server_id: &str, name: &str, attachment_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/soundboard"),
    )
    .with_body(json!({ "name": name, "attachment_id": attachment_id }))
}

pub fn delete_sound(server_id: &str, sound_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/soundboard/{sound_id}"),
    )
}

pub fn create_reminder(kind: &str, message_id: &str, minutes: u32) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/reminders").with_body(json!({
        "kind": kind,
        "message_id": message_id,
        "minutes": minutes,
    }))
}

pub fn reminders(message_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/reminders?message_id={message_id}"),
    )
}

pub fn cancel_reminder(reminder_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/reminders/{reminder_id}"),
    )
}

pub fn notifications() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/notifications")
}

/// 按游标（上一页最后一条 id）继续加载通知。
pub fn notifications_before(before: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/notifications?before={before}&limit=30"),
    )
}

pub fn mark_notifications(ids: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/notifications/read")
        .with_body(json!({ "ids": ids }))
}

/// 把指定通知重新标为未读（单条「标为未读」）。
pub fn mark_notifications_unread(ids: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/notifications/unread")
        .with_body(json!({ "ids": ids }))
}

pub fn mark_all_notifications() -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/notifications/read").with_body(json!({ "all": true }))
}

pub fn voice_join(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/channels/{channel_id}/voice/join"),
    )
}

pub fn voice_leave(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/channels/{channel_id}/voice/leave"),
    )
}

pub fn moderate_voice_participant(room: &str, user_id: &str, action: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/voice/{room}/participants/{user_id}"),
    )
    .with_body(json!({ "action": action }))
}

pub fn move_voice_participant(room: &str, user_id: &str, channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/voice/{room}/participants/{user_id}"),
    )
    .with_body(json!({ "action": "move", "channel_id": channel_id }))
}

pub fn voice_permissions(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/channels/{channel_id}/voice/permissions"),
    )
}

pub fn voice_participants(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/channels/{channel_id}/voice/participants"),
    )
}

pub fn voice_set_state(
    room: &str,
    mic: bool,
    camera: bool,
    screen: bool,
    deaf: bool,
) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/voice/{}/me", encode_component(room)),
    )
    .with_body(json!({ "mic": mic, "camera": camera, "screen": screen, "deaf": deaf }))
}

pub fn sessions() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/auth/sessions")
}

pub fn revoke_session(session_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/auth/sessions/{session_id}"))
}

pub fn logout_all() -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/logout-all")
}

pub fn change_password(old_password: &str, new_password: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/password").with_body(json!({
        "old_password": old_password,
        "new_password": new_password,
    }))
}

pub fn two_factor_setup() -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/2fa/setup")
}

pub fn two_factor_enable(code: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/2fa/enable").with_body(json!({ "code": code }))
}

pub fn two_factor_disable(code: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/2fa/disable").with_body(json!({ "code": code }))
}

pub fn security_audit() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/auth/security-audit?limit=20")
}

pub fn server_bots(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/bots"))
}

pub fn create_bot(server_id: &str, name: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/bots"))
        .with_body(json!({ "name": name }))
}

pub fn revoke_bot(server_id: &str, bot_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/bots/{bot_id}"),
    )
}

pub fn server_webhooks(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/webhooks"),
    )
}

/// 用指定 Webhook 的身份发送一条测试消息（需要 MANAGE_SERVER）。
pub fn test_webhook(server_id: &str, webhook_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/webhooks/{webhook_id}/test"),
    )
}

pub fn create_webhook(server_id: &str, name: &str, channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/webhooks"),
    )
    .with_body(json!({ "name": name, "channel_id": channel_id }))
}

pub fn revoke_webhook(server_id: &str, webhook_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/webhooks/{webhook_id}"),
    )
}

pub fn server_commands(server_id: &str, range_days: u32) -> ApiRequest {
    let path = if range_days == 0 {
        format!("/api/v1/servers/{server_id}/commands")
    } else {
        format!("/api/v1/servers/{server_id}/commands?range_days={range_days}")
    };
    ApiRequest::new(Method::Get, path)
}

pub fn sticker_catalog() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/stickers")
}

pub fn gif_catalog() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/gifs/search")
}

pub fn send_sticker_message(channel_id: &str, sticker_id: &str, client_nonce: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/messages")).with_body(
        json!({ "sticker_id": sticker_id, "client_nonce": client_nonce }),
    )
}

pub fn send_gif_message(channel_id: &str, gif_id: &str, client_nonce: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/messages"))
        .with_body(json!({ "gif_id": gif_id, "client_nonce": client_nonce }))
}

pub fn server_emojis(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/emojis"))
}

pub fn create_server_emoji(server_id: &str, name: &str, attachment_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/emojis"))
        .with_body(json!({ "name": name, "attachment_id": attachment_id }))
}

pub fn delete_server_emoji(server_id: &str, emoji_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/emojis/{emoji_id}"),
    )
}

pub fn create_server_command(server_id: &str, name: &str, response: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/commands")).with_body(
        json!({
            "name": name,
            "description": "",
            "kind": "custom",
            "response": response,
        }),
    )
}

pub fn delete_server_command(server_id: &str, command_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/commands/{command_id}"),
    )
}

pub fn run_command(channel_id: &str, name: &str, args: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!(
            "/api/v1/channels/{channel_id}/commands/{}",
            encode_component(name)
        ),
    )
    .with_body(json!({ "args": args }))
}

pub fn drafts() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/me/drafts")
}

pub fn save_draft(scope: &str, content: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/me/drafts/{}", encode_component(scope)),
    )
    .with_body(json!({ "content": content, "attachments": [] }))
}

pub fn create_report(
    target_kind: &str,
    target_id: &str,
    reason: &str,
    detail: &str,
    server_id: Option<&str>,
) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/reports").with_body(json!({
        "target_kind": target_kind,
        "target_id": target_id,
        "reason": reason,
        "detail": detail,
        "server_id": server_id,
    }))
}

pub fn server_reports(server_id: &str, status: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/reports?status={status}"),
    )
}

pub fn report_action(report_id: &str, action: &str, note: &str, delete_content: bool) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/reports/{report_id}/actions")).with_body(json!({
        "action": action,
        "note": note,
        "delete_content": delete_content,
    }))
}

pub fn retention(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/retention"))
}

pub fn set_retention(
    server_id: &str,
    message_days: u32,
    attachment_days: u32,
    audit_days: u32,
) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/servers/{server_id}/retention")).with_body(
        json!({
            "message_days": message_days,
            "attachment_days": attachment_days,
            "audit_days": audit_days,
        }),
    )
}

pub fn legal_holds(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/legal-holds"))
}

pub fn create_legal_hold(server_id: &str, kind: &str, target_id: &str, note: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/legal-holds")).with_body(
        json!({ "target_kind": kind, "target_id": target_id, "note": note }),
    )
}

pub fn delete_legal_hold(server_id: &str, hold_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/legal-holds/{hold_id}"),
    )
}

pub fn data_export() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/me/data-export")
}

pub fn delete_account(password: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/me/account/delete")
        .with_body(json!({ "password": password }))
}

pub fn bookmarks() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/bookmarks")
}

pub fn save_bookmark(message_id: &str, kind: &str) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/bookmarks/{message_id}"))
        .with_body(json!({ "saved": true, "kind": kind }))
}

pub fn remove_bookmark(message_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/bookmarks/{message_id}"))
        .with_body(json!({ "saved": false }))
}

pub fn automod_rules(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/automod/rules"))
}

pub fn create_automod_rule(server_id: &str, name: &str, action: &str, keywords: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/automod/rules")).with_body(json!({
        "name": name,
        "action": action,
        "keywords": keywords,
    }))
}

pub fn patch_automod_rule(
    rule_id: &str,
    name: Option<&str>,
    action: Option<&str>,
    enabled: Option<bool>,
    keywords: Option<&[String]>,
) -> ApiRequest {
    let mut payload = serde_json::Map::new();
    if let Some(value) = name {
        payload.insert("name".into(), Value::String(value.into()));
    }
    if let Some(value) = action {
        payload.insert("action".into(), Value::String(value.into()));
    }
    if let Some(value) = enabled {
        payload.insert("enabled".into(), Value::from(value));
    }
    if let Some(value) = keywords {
        payload.insert("keywords".into(), Value::from(value));
    }
    ApiRequest::new(Method::Patch, format!("/api/v1/automod/rules/{rule_id}"))
        .with_body(Value::Object(payload))
}

pub fn patch_automod_config(
    rule_id: &str,
    trigger: &str,
    allow_domains: &[String],
    max_links: u32,
    mention_limit: u32,
    rate_limit: u32,
    rate_window_seconds: u32,
    exempt_role_ids: &[String],
    exempt_channel_ids: &[String],
    exempt_category_ids: &[String],
) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/automod/rules/{rule_id}")).with_body(json!({
        "trigger": trigger,
        "allow_domains": allow_domains,
        "max_links": max_links,
        "mention_limit": mention_limit,
        "rate_limit": rate_limit,
        "rate_window_seconds": rate_window_seconds,
        "exempt_role_ids": exempt_role_ids,
        "exempt_channel_ids": exempt_channel_ids,
        "exempt_category_ids": exempt_category_ids,
    }))
}

pub fn patch_automod_schedule(
    rule_id: &str,
    active_from: &str,
    active_until: &str,
    daily_from: &str,
    daily_until: &str,
    daily_days: &[u32],
) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/automod/rules/{rule_id}")).with_body(json!({
        "active_from": active_from,
        "active_until": active_until,
        "daily_from": daily_from,
        "daily_until": daily_until,
        "daily_days": daily_days,
    }))
}

pub fn patch_automod_holiday_mode(rule_id: &str, mode: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/automod/rules/{rule_id}"))
        .with_body(json!({ "holiday_mode": mode }))
}

pub fn automod_holidays(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/automod/holidays"),
    )
}

pub fn add_automod_holiday(server_id: &str, date: &str, name: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/automod/holidays"),
    )
    .with_body(json!({ "date": date, "name": name }))
}

pub fn delete_automod_holiday(holiday_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/automod/holidays/{holiday_id}"),
    )
}

pub fn export_oncall(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/oncall/export?days={days}"),
    )
}

pub fn create_oncall_feed(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/oncall/feed-token"),
    )
}

pub fn revoke_oncall_feed(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/oncall/feed-token"),
    )
}

pub fn oncall_health(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/oncall/health?days={days}"),
    )
}

pub fn oncall_trend(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/oncall/trend?days={days}"),
    )
}

pub fn oncall_stats(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/oncall/stats?days={days}"),
    )
}

pub fn oncall_history(
    server_id: &str,
    limit: u32,
    offset: u32,
    user_id: &str,
) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!(
            "/api/v1/servers/{server_id}/oncall/history?limit={limit}&offset={offset}&user_id={user_id}"
        ),
    )
}

pub fn oncall_calendar(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/oncall/calendar?days={days}"),
    )
}

pub fn oncall_shifts(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/oncall/shifts?days={days}"),
    )
}

pub fn add_oncall_shift(
    server_id: &str,
    user_id: &str,
    starts_at: &str,
    ends_at: &str,
    note: &str,
) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/oncall/shifts"),
    )
    .with_body(json!({
        "user_id": user_id,
        "starts_at": starts_at,
        "ends_at": ends_at,
        "note": note,
    }))
}

pub fn delete_oncall_shift(shift_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/oncall/shifts/{shift_id}"),
    )
}

pub fn submit_server_discovery(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/discover/submit"),
    )
}

pub fn withdraw_server_discovery(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/discover/withdraw"),
    )
}

pub fn admin_overview(days: u32) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/admin/overview?days={days}"))
}

pub fn server_review_queue(status: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/discover/admin/servers?status={status}"),
    )
}

pub fn review_server_discovery(
    server_id: &str,
    decision: &str,
    note: &str,
) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/discover/admin/servers/{server_id}/review"),
    )
    .with_body(json!({ "decision": decision, "note": note }))
}

pub fn server_oncall(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/oncall"))
}

pub fn set_server_oncall(
    server_id: &str,
    user_id: Option<&str>,
    note: &str,
) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/servers/{server_id}/oncall"))
        .with_body(json!({ "user_id": user_id, "note": note }))
}

pub fn export_automod_rules(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/automod/export"),
    )
}

pub fn import_automod_rules(server_id: &str, rules: serde_json::Value) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/automod/import"),
    )
    .with_body(json!({ "rules": rules }))
}

pub fn delete_automod_rule(rule_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/automod/rules/{rule_id}"))
}

pub fn server_audit(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/audit"))
}

pub fn server_audit_before(server_id: &str, before: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/audit?before={before}&limit=50"),
    )
}

pub fn clear_audit_before(server_id: &str, days: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/audit?older_than_days={days}"),
    )
}

pub fn clear_audit(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/servers/{server_id}/audit"))
}

pub fn health() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/health")
}

pub fn forgot_password(email: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/password/forgot")
        .with_body(json!({ "email": email }))
}

pub fn reset_password(token: &str, new_password: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/password/reset").with_body(json!({
        "token": token,
        "new_password": new_password,
    }))
}

pub fn send_email_verification() -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/verify-email/send")
}

pub fn verify_email(token: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/verify-email")
        .with_body(json!({ "token": token }))
}

pub fn login(email: &str, password: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/login")
        .with_body(json!({ "email": email, "password": password }))
}

pub fn register(email: &str, password: &str, username: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/register").with_body(json!({
        "email": email,
        "password": password,
        "username": username,
    }))
}

pub fn refresh(refresh_token: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/refresh")
        .with_body(json!({ "refresh_token": refresh_token }))
}

pub fn logout(refresh_token: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/auth/logout")
        .with_body(json!({ "refresh_token": refresh_token }))
}

// ---------------------------------------------------------------------------
// 用户
// ---------------------------------------------------------------------------

pub fn me() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/users/@me")
}

pub fn update_me(
    display_name: Option<&str>,
    about: Option<&str>,
    custom_status: Option<&str>,
    custom_status_minutes: Option<u32>,
) -> ApiRequest {
    let mut body = serde_json::Map::new();
    if let Some(value) = display_name {
        body.insert("display_name".into(), Value::String(value.into()));
    }
    if let Some(value) = about {
        body.insert("about".into(), Value::String(value.into()));
    }
    if let Some(value) = custom_status {
        body.insert("custom_status".into(), Value::String(value.into()));
    }
    if let Some(value) = custom_status_minutes {
        body.insert("custom_status_duration_minutes".into(), Value::from(value));
    }
    ApiRequest::new(Method::Patch, "/api/v1/users/@me").with_body(Value::Object(body))
}

pub fn unread_counts() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/notifications/unread-counts")
}

// ---------------------------------------------------------------------------
// 服务器 / 频道
// ---------------------------------------------------------------------------

pub fn servers() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/servers")
}

pub fn server(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}"))
}

pub fn server_tree(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/channels"))
}

pub fn server_members(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/members"))
}

pub fn server_roles(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/roles"))
}

pub fn permission_template_list(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/permission-templates"),
    )
}

pub fn save_permission_template(server_id: &str, name: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/permission-templates"),
    )
    .with_body(json!({ "name": name }))
}

pub fn permission_template_diff(template_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/permission-templates/{template_id}/diff"),
    )
}

pub fn apply_permission_template(template_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/permission-templates/{template_id}/apply"),
    )
}

pub fn delete_permission_template(template_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/permission-templates/{template_id}"),
    )
}

pub fn permission_template(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/permission-template"),
    )
}

pub fn import_permission_template(server_id: &str, template: serde_json::Value) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/permission-template"),
    )
    .with_body(template)
}

pub fn permission_changes(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/permissions/changes?limit=50"),
    )
}

pub fn server_permissions(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/permissions"))
}

pub fn patch_server(
    server_id: &str,
    name: Option<&str>,
    description: Option<&str>,
    icon_color: Option<u32>,
) -> ApiRequest {
    let mut body = serde_json::Map::new();
    if let Some(value) = name {
        body.insert("name".into(), Value::String(value.into()));
    }
    if let Some(value) = description {
        body.insert("description".into(), Value::String(value.into()));
    }
    if let Some(value) = icon_color {
        body.insert("icon_color".into(), Value::from(value));
    }
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(Value::Object(body))
}

pub fn set_server_welcome_template(server_id: &str, template: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "welcome_message_template": template }))
}

pub fn set_server_welcome_channel(
    server_id: &str,
    channel_id: Option<&str>,
) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "welcome_channel_id": channel_id }))
}

pub fn set_server_self_roles(server_id: &str, role_ids: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "self_role_ids": role_ids }))
}

pub fn self_roles(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/self-roles"),
    )
}

pub fn toggle_self_role(server_id: &str, role_id: &str, assigned: bool) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/servers/{server_id}/self-roles/{role_id}"),
    )
    .with_body(json!({ "assigned": assigned }))
}

pub fn set_server_join_roles(server_id: &str, role_ids: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "join_role_ids": role_ids }))
}

pub fn set_server_icon(server_id: &str, attachment_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/icon"))
        .with_body(json!({ "attachment_id": attachment_id }))
}

pub fn set_server_banner(server_id: &str, attachment_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/banner"))
        .with_body(json!({ "attachment_id": attachment_id }))
}

pub fn clear_server_banner(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/servers/{server_id}/banner"))
}

pub fn clear_server_icon(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/servers/{server_id}/icon"))
}

pub fn set_server_join_notify(server_id: &str, enabled: bool) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "join_notify": enabled }))
}

pub fn set_server_join_questions(server_id: &str, questions: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "join_questions": questions }))
}

pub fn set_server_join_approval(server_id: &str, enabled: bool) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "join_approval": enabled }))
}

pub fn join_requests(server_id: &str, status: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/join-requests?status={status}"),
    )
}

pub fn approve_join_request(server_id: &str, request_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/join-requests/{request_id}/approve"),
    )
}

pub fn join_requests_page(
    server_id: &str,
    status: &str,
    before: Option<&str>,
    limit: u32,
) -> ApiRequest {
    let mut path = format!(
        "/api/v1/servers/{server_id}/join-requests/page?status={status}&limit={limit}"
    );
    if let Some(before) = before {
        path.push_str("&before=");
        path.push_str(before);
    }
    ApiRequest::new(Method::Get, path)
}

pub fn batch_join_requests(
    server_id: &str,
    action: &str,
    request_ids: &[String],
    reason: &str,
) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/join-requests/batch"),
    )
    .with_body(json!({ "action": action, "request_ids": request_ids, "reason": reason }))
}

pub fn reject_join_request(server_id: &str, request_id: &str, reason: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/join-requests/{request_id}/reject"),
    )
    .with_body(json!({ "reason": reason }))
}


pub fn set_server_verification(server_id: &str, level: u8) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}"))
        .with_body(json!({ "verification_level": level }))
}

pub fn delete_server(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/servers/{server_id}"))
}

pub fn leave_server(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/leave"))
}

pub fn create_category(server_id: &str, name: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/categories"))
        .with_body(json!({ "name": name }))
}

pub fn patch_category(category_id: &str, name: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/categories/{category_id}"))
        .with_body(json!({ "name": name }))
}

pub fn delete_category(category_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/categories/{category_id}"))
}

pub fn create_channel(
    server_id: &str,
    name: &str,
    kind: &str,
    category_id: Option<&str>,
    topic: &str,
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/channels")).with_body(json!({
        "name": name,
        "kind": kind,
        "category_id": category_id,
        "topic": topic,
    }))
}

pub fn patch_channel(
    channel_id: &str,
    name: Option<&str>,
    topic: Option<&str>,
    category_id: Option<&str>,
    slowmode_seconds: Option<u64>,
    user_limit: Option<u8>,
) -> ApiRequest {
    let mut body = serde_json::Map::new();
    if let Some(value) = name {
        body.insert("name".into(), Value::String(value.into()));
    }
    if let Some(value) = topic {
        body.insert("topic".into(), Value::String(value.into()));
    }
    if let Some(value) = category_id {
        body.insert("category_id".into(), Value::String(value.into()));
    }
    if let Some(value) = slowmode_seconds {
        body.insert("slowmode_seconds".into(), Value::from(value));
    }
    if let Some(value) = user_limit {
        body.insert("user_limit".into(), Value::from(value));
    }
    ApiRequest::new(Method::Patch, format!("/api/v1/channels/{channel_id}"))
        .with_body(Value::Object(body))
}

pub fn set_voice_channel_status(channel_id: &str, status: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/channels/{channel_id}/voice-status"),
    )
    .with_body(json!({ "status": status }))
}

pub fn set_channel_notify(channel_id: &str, level: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/channels/{channel_id}/notify"))
        .with_body(json!({ "notify_level": level }))
}

pub fn set_server_notify(server_id: &str, level: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/servers/{server_id}/notify"))
        .with_body(json!({ "notify_level": level }))
}

pub fn delete_channel(channel_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/channels/{channel_id}"))
}

pub fn server_invites(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/invites"))
}

pub fn create_invite(channel_id: &str, expiry: &str, max_uses: Option<u32>) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/invites")).with_body(
        json!({ "expiry": expiry, "max_uses": max_uses }),
    )
}

pub fn accept_invite(code: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/invites/{code}/accept"))
}

pub fn revoke_invite(code: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/invites/{code}"))
}

pub fn server_bans(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/bans"))
}

pub fn create_role(server_id: &str, name: &str, color: u32) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/roles"))
        .with_body(json!({ "name": name, "color": color }))
}

/// 一次提交服务器角色的完整层级顺序（第一个最高）。
pub fn reorder_roles(server_id: &str, role_ids: &[String]) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/servers/{server_id}/roles/order"),
    )
    .with_body(json!({ "role_ids": role_ids }))
}

/// 管理员检查成员在某频道的最终权限。
pub fn member_channel_permissions(channel_id: &str, user_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/channels/{channel_id}/members/{user_id}/permissions"),
    )
}

/// 预览频道覆盖变更对成员的影响。
pub fn preview_channel_overrides(channel_id: &str, items: serde_json::Value) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/channels/{channel_id}/overrides/preview"),
    )
    .with_body(json!({ "items": items }))
}

/// 批量把覆盖应用到多个频道。
pub fn batch_channel_overrides(
    server_id: &str,
    channel_ids: &[String],
    items: serde_json::Value,
) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/overrides/batch"),
    )
    .with_body(json!({ "channel_ids": channel_ids, "items": items }))
}

/// 读取频道级权限覆盖。
pub fn channel_overrides(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/channels/{channel_id}/overrides"),
    )
}

/// 写入频道级权限覆盖（增量 upsert/删除）。
pub fn write_channel_overrides(channel_id: &str, items: serde_json::Value) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/channels/{channel_id}/overrides"),
    )
    .with_body(json!({ "items": items }))
}

pub fn patch_role(
    role_id: &str,
    name: Option<&str>,
    color: Option<u32>,
    icon: Option<&str>,
) -> ApiRequest {
    let mut body = serde_json::Map::new();
    if let Some(value) = name {
        body.insert("name".into(), Value::String(value.into()));
    }
    if let Some(value) = color {
        body.insert("color".into(), Value::from(value));
    }
    if let Some(value) = icon {
        body.insert("icon".into(), Value::String(value.into()));
    }
    ApiRequest::new(Method::Patch, format!("/api/v1/roles/{role_id}"))
        .with_body(Value::Object(body))
}

pub fn delete_role(role_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/roles/{role_id}"))
}

/// 批量授予/移除某个角色。
pub fn bulk_assign_role(
    server_id: &str,
    role_id: &str,
    user_ids: &[String],
    assigned: bool,
) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/servers/{server_id}/roles/{role_id}/members"),
    )
    .with_body(json!({ "user_ids": user_ids, "assigned": assigned }))
}

pub fn assign_role(server_id: &str, user_id: &str, role_id: &str, assigned: bool) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/servers/{server_id}/members/{user_id}/roles/{role_id}"),
    )
    .with_body(json!({ "assigned": assigned }))
}

pub fn patch_member(server_id: &str, user_id: &str, nickname: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/servers/{server_id}/members/{user_id}"),
    )
    .with_body(json!({ "nickname": nickname }))
}

pub fn timeout_member(
    server_id: &str,
    user_id: &str,
    minutes: Option<u32>,
    reason: &str,
) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/servers/{server_id}/members/{user_id}/timeout"),
    )
    .with_body(json!({ "minutes": minutes, "reason": reason }))
}

pub fn kick_member(server_id: &str, user_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/members/{user_id}"),
    )
}

pub fn ban_member(server_id: &str, user_id: &str, reason: &str, delete_days: u32) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/bans")).with_body(json!({
        "user_id": user_id,
        "reason": reason,
        "delete_days": delete_days,
    }))
}

pub fn unban_member(server_id: &str, user_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/bans/{user_id}"),
    )
}

pub fn write_permissions(server_id: &str, items: Value) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/servers/{server_id}/permissions"))
        .with_body(json!({ "items": items }))
}

pub fn create_server(
    name: &str,
    template_key: Option<&str>,
    template_code: Option<&str>,
    is_public: bool,
) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/servers").with_body(json!({
        "name": name,
        "template_key": template_key,
        "template_code": template_code,
        "is_public": is_public,
    }))
}

pub fn save_server_template(server_id: &str, name: &str, description: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/template"))
        .with_body(json!({ "name": name, "description": description }))
}

pub fn user_mutual(user_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/users/{user_id}/mutual"))
}

pub fn public_server_templates(limit: u32, sort: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/templates?limit={limit}&sort={sort}"),
    )
}

pub fn server_template(code: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/templates/{code}"))
}

pub fn server_template_stats(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/templates/stats"),
    )
}

pub fn server_templates(server_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/servers/{server_id}/templates"))
}

pub fn admin_template_reports(status: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/admin/template-reports?status={status}"),
    )
}

pub fn resolve_template_report(report_id: &str, action: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/admin/template-reports/{report_id}/resolve"),
    )
    .with_body(json!({ "action": action }))
}

pub fn report_server_template(code: &str, reason: &str, detail: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/templates/{code}/report"))
        .with_body(json!({ "reason": reason, "detail": detail }))
}

pub fn apply_server_template(server_id: &str, template_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/servers/{server_id}/templates/apply"))
        .with_body(json!({ "template_id": template_id }))
}

pub fn delete_server_template(server_id: &str, template_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/templates/{template_id}"),
    )
}

// ---------------------------------------------------------------------------
// 好友 / 分组 / 屏蔽
// ---------------------------------------------------------------------------

pub fn friends() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/friends")
}

pub fn online_friends() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/friends/online")
}

pub fn friend_requests() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/friends/requests")
}

pub fn send_friend_request(username: &str, tag: &str, message: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/friends/requests").with_body(json!({
        "username": username,
        "tag": tag,
        "message": message,
    }))
}

pub fn accept_friend_request(request_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/friends/requests/{request_id}/accept"),
    )
}

pub fn reject_friend_request(request_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/friends/requests/{request_id}/reject"),
    )
}

pub fn delete_friend(user_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/friends/{user_id}"))
}

pub fn friend_groups() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/friend-groups")
}

pub fn create_friend_group(name: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/friend-groups").with_body(json!({ "name": name }))
}

pub fn rename_friend_group(group_id: &str, name: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/friend-groups/{group_id}"))
        .with_body(json!({ "name": name }))
}

pub fn delete_friend_group(group_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/friend-groups/{group_id}"))
}

pub fn friend_notes() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/friend-notes")
}

pub fn set_friend_note(user_id: &str, note: &str) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/friend-notes/{user_id}"))
        .with_body(json!({ "note": note }))
}

pub fn order_friend_groups(ids: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Patch, "/api/v1/friend-groups/order").with_body(json!({ "ids": ids }))
}

pub fn move_friend(user_id: &str, group_id: Option<&str>) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/friends/{user_id}"))
        .with_body(json!({ "group_id": group_id }))
}

pub fn blocks() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/blocks")
}

pub fn block_user(user_id: &str, reason: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/blocks")
        .with_body(json!({ "user_id": user_id, "reason": reason }))
}

pub fn unblock_user(user_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/blocks/{user_id}"))
}

// ---------------------------------------------------------------------------
// 消息
// ---------------------------------------------------------------------------

pub fn messages(channel_id: &str, before: Option<&str>, limit: u32) -> ApiRequest {
    let mut path = format!("/api/v1/channels/{channel_id}/messages?limit={limit}");
    if let Some(before) = before {
        path.push_str("&before=");
        path.push_str(before);
    }
    ApiRequest::new(Method::Get, path)
}

pub fn message(message_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/messages/{message_id}"))
}

pub fn send_message(
    channel_id: &str,
    content: &str,
    reply_to: Option<&str>,
    client_nonce: Option<&str>,
) -> ApiRequest {
    send_message_with_attachments(channel_id, content, reply_to, client_nonce, &[])
}

pub fn send_message_with_attachments(
    channel_id: &str,
    content: &str,
    reply_to: Option<&str>,
    client_nonce: Option<&str>,
    attachment_ids: &[String],
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/messages")).with_body(
        json!({
            "content": content,
            "reply_to": reply_to,
            "attachment_ids": attachment_ids,
            "client_nonce": client_nonce,
        }),
    )
}

pub fn send_voice_channel(
    channel_id: &str,
    file_id: &str,
    duration_ms: u32,
    waveform: &[u8],
    client_nonce: &str,
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/messages")).with_body(
        json!({
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": duration_ms,
            "voice_waveform": waveform,
            "client_nonce": client_nonce,
        }),
    )
}

pub fn send_voice_group(
    group_id: &str,
    file_id: &str,
    duration_ms: u32,
    waveform: &[u8],
    client_nonce: &str,
) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/group-dms/{group_id}/messages"),
    )
    .with_body(json!({
        "content": "",
        "attachment_ids": [file_id],
        "voice_duration_ms": duration_ms,
        "voice_waveform": waveform,
        "client_nonce": client_nonce,
    }))
}

pub fn send_voice_dm(
    dm_id: &str,
    file_id: &str,
    duration_ms: u32,
    waveform: &[u8],
    client_nonce: &str,
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/messages")).with_body(json!({
        "content": "",
        "attachment_ids": [file_id],
        "type": "voice",
        "payload": {"duration_ms": duration_ms, "waveform": waveform},
        "client_nonce": client_nonce,
    }))
}

pub fn edit_message(message_id: &str, content: &str, version: Option<i32>) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/messages/{message_id}"))
        .with_body(json!({ "content": content, "version": version }))
}

pub fn pin_message(message_id: &str, pinned: bool) -> ApiRequest {
    ApiRequest::new(Method::Put, format!("/api/v1/messages/{message_id}/pin"))
        .with_body(json!({ "pinned": pinned }))
}

pub fn read_states(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/channels/{channel_id}/read-states"),
    )
}

pub fn dm_read_states(dm_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/dms/{dm_id}/read-states"))
}

pub fn delete_message(message_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Delete, format!("/api/v1/messages/{message_id}"))
}

/// 转发消息到频道或私信；两者传一个。
/// 导出频道聊天记录（只读）。
pub fn export_channel_messages(channel_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/channels/{channel_id}/messages/export"),
    )
}

/// 导出私信聊天记录（只读）。
pub fn export_dm_messages(dm_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/dms/{dm_id}/messages/export"))
}

/// 导出群组私信聊天记录（只读）。
pub fn export_group_messages(group_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/group-dms/{group_id}/messages/export"),
    )
}

/// 创建定时消息。
/// 请求语音消息转录。
/// 服务器事件订阅列表。
pub fn event_subscriptions(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/event-subscriptions"),
    )
}

pub fn create_event_subscription(server_id: &str, url: &str, secret: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/event-subscriptions"),
    )
    .with_body(json!({ "url": url, "secret": secret, "events": [] }))
}

pub fn delete_event_subscription(server_id: &str, subscription_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/servers/{server_id}/event-subscriptions/{subscription_id}"),
    )
}

/// 提交封禁申诉。
pub fn create_appeal(server_id: &str, reason: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/servers/{server_id}/appeals"),
    )
    .with_body(json!({ "reason": reason }))
}

/// 创建群组自定义角色标签。
pub fn create_group_role(group_id: &str, name: &str, color: u32) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/group-dms/{group_id}/roles"),
    )
    .with_body(json!({ "name": name, "color": color }))
}

/// 更新群组自定义角色权限/名称/颜色。
pub fn update_group_role(
    group_id: &str,
    role_id: &str,
    can_manage_members: Option<bool>,
    can_edit_info: Option<bool>,
) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/roles/{role_id}"),
    )
    .with_body(json!({
        "can_manage_members": can_manage_members,
        "can_edit_info": can_edit_info,
    }))
}

pub fn delete_group_role(group_id: &str, role_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/group-dms/{group_id}/roles/{role_id}"),
    )
}

pub fn assign_group_custom_role(
    group_id: &str,
    user_id: &str,
    role_id: Option<&str>,
) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/members/{user_id}/custom-role"),
    )
    .with_body(json!({ "role_id": role_id }))
}

/// 群主切换群组权限位。
pub fn update_group_permissions(
    group_id: &str,
    admin_can_manage_members: Option<bool>,
    admin_can_edit_info: Option<bool>,
    members_can_add: Option<bool>,
) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/permissions"),
    )
    .with_body(json!({
        "admin_can_manage_members": admin_can_manage_members,
        "admin_can_edit_info": admin_can_edit_info,
        "members_can_add": members_can_add,
    }))
}

/// 管理员查看申诉列表。
pub fn server_appeals(server_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/servers/{server_id}/appeals"),
    )
}

/// 管理员处理申诉。
pub fn review_appeal(server_id: &str, appeal_id: &str, status: &str, note: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/servers/{server_id}/appeals/{appeal_id}"),
    )
    .with_body(json!({ "status": status, "note": note }))
}

/// 翻译消息文本。
pub fn translate_message(message_id: &str, target: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/messages/{message_id}/translate"),
    )
    .with_body(json!({ "target": target }))
}

pub fn update_voice_tags(message_id: &str, tags: &[String]) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/messages/{message_id}/voice-tags"),
    )
    .with_body(json!({ "tags": tags }))
}

pub fn update_voice_transcript(message_id: &str, transcript: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Put,
        format!("/api/v1/messages/{message_id}/transcript"),
    )
    .with_body(json!({ "transcript": transcript }))
}

pub fn transcribe_voice_message(message_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/messages/{message_id}/transcribe"),
    )
}

pub fn create_scheduled_message(
    kind: &str,
    target_id: &str,
    content: &str,
    attachment_ids: &[String],
    send_at: i64,
) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/scheduled-messages").with_body(json!({
        "kind": kind,
        "target_id": target_id,
        "content": content,
        "attachment_ids": attachment_ids,
        "send_at": send_at,
    }))
}

/// 当前会话的待发送定时消息。
pub fn scheduled_messages(kind: &str, target_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/scheduled-messages?kind={kind}&target_id={target_id}"),
    )
}

/// 修改待发送定时消息正文。
pub fn update_scheduled_message(message_id: &str, content: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/scheduled-messages/{message_id}"),
    )
    .with_body(json!({ "content": content }))
}

/// 调整待发送定时消息发送时间。
pub fn reschedule_scheduled_message(message_id: &str, send_at: i64) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/scheduled-messages/{message_id}"),
    )
    .with_body(json!({ "send_at": send_at }))
}

/// 取消定时消息。
pub fn cancel_scheduled_message(message_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/scheduled-messages/{message_id}"),
    )
}

/// 群主设置/取消群成员管理员角色。
pub fn set_group_member_role(group_id: &str, user_id: &str, role: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/members/{user_id}/role"),
    )
    .with_body(json!({ "role": role }))
}

/// 群主设置或清空群公告。
pub fn update_group_announcement(group_id: &str, text: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/announcement"),
    )
    .with_body(json!({ "text": text }))
}

pub fn forward_message(
    message_id: &str,
    target_channel_id: Option<&str>,
    target_dm_id: Option<&str>,
) -> ApiRequest {    ApiRequest::new(
        Method::Post,
        format!("/api/v1/messages/{message_id}/forward"),
    )
    .with_body(json!({
        "target_channel_id": target_channel_id,
        "target_dm_id": target_dm_id,
    }))
}

pub fn add_reaction(message_id: &str, emoji: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/messages/{message_id}/reactions"))
        .with_body(json!({ "emoji": emoji }))
}

pub fn remove_reaction(message_id: &str, emoji: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/messages/{message_id}/reactions/{emoji}"),
    )
}

pub fn mark_channel_read(channel_id: &str, message_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/read"))
        .with_body(json!({ "message_id": message_id }))
}

pub fn group_dms() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/group-dms")
}

pub fn create_group_dm(name: &str, member_ids: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/group-dms").with_body(json!({
        "name": name,
        "member_ids": member_ids,
    }))
}

pub fn group_dm(group_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/group-dms/{group_id}"))
}

pub fn group_messages(group_id: &str, before: Option<&str>, limit: u32) -> ApiRequest {
    let mut path = format!("/api/v1/group-dms/{group_id}/messages?limit={limit}");
    if let Some(before) = before {
        path.push_str("&before=");
        path.push_str(before);
    }
    ApiRequest::new(Method::Get, path)
}

pub fn send_group_message(
    group_id: &str,
    content: &str,
    client_nonce: &str,
    attachment_ids: &[String],
    reply_to: Option<&str>,
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/group-dms/{group_id}/messages")).with_body(
        json!({
            "content": content,
            "client_nonce": client_nonce,
            "attachment_ids": attachment_ids,
            "reply_to": reply_to,
        }),
    )
}

pub fn group_message_edits(group_id: &str, message_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Get,
        format!("/api/v1/group-dms/{group_id}/messages/{message_id}/edits"),
    )
}

pub fn edit_group_message(group_id: &str, message_id: &str, content: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/messages/{message_id}"),
    )
    .with_body(json!({ "content": content }))
}

pub fn delete_group_message(group_id: &str, message_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/group-dms/{group_id}/messages/{message_id}"),
    )
}

pub fn add_group_reaction(group_id: &str, message_id: &str, emoji: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/group-dms/{group_id}/messages/{message_id}/reactions"),
    )
    .with_body(json!({ "emoji": emoji }))
}

pub fn remove_group_reaction(group_id: &str, message_id: &str, emoji: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/group-dms/{group_id}/messages/{message_id}/reactions/{emoji}"),
    )
}

pub fn rename_group_dm(group_id: &str, name: &str) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/group-dms/{group_id}"))
        .with_body(json!({ "name": name }))
}

pub fn add_group_members(group_id: &str, user_ids: &[String]) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/group-dms/{group_id}/members"))
        .with_body(json!({ "user_ids": user_ids }))
}

pub fn remove_group_member(group_id: &str, user_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/group-dms/{group_id}/members/{user_id}"),
    )
}

pub fn group_call(group_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Get, format!("/api/v1/group-dms/{group_id}/call"))
}

pub fn start_group_call(group_id: &str, kind: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/group-dms/{group_id}/call"))
        .with_body(json!({ "kind": kind }))
}

pub fn join_group_call(group_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/group-dms/{group_id}/call/join"),
    )
}

pub fn leave_group_call(group_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/group-dms/{group_id}/call/leave"),
    )
}

pub fn mute_group_participant(group_id: &str, user_id: &str, muted: bool) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/call/participants/{user_id}"),
    )
    .with_body(json!({ "muted": muted }))
}

pub fn remove_group_participant(group_id: &str, user_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/group-dms/{group_id}/call/participants/{user_id}"),
    )
}

pub fn set_group_call_state(
    group_id: &str,
    mic: bool,
    camera: bool,
    screen: bool,
    deaf: bool,
) -> ApiRequest {
    ApiRequest::new(
        Method::Patch,
        format!("/api/v1/group-dms/{group_id}/call/state"),
    )
    .with_body(json!({ "mic": mic, "camera": camera, "screen": screen, "deaf": deaf }))
}

pub fn decline_group_call(group_id: &str, reason: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/group-dms/{group_id}/call/decline"),
    )
    .with_body(json!({ "reason": reason }))
}

pub fn end_group_call(group_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/group-dms/{group_id}/call/end"))
}

pub fn group_read(group_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/group-dms/{group_id}/read")).with_body(json!({}))
}

pub fn group_typing(group_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/group-dms/{group_id}/typing"))
}

pub fn dm_typing(dm_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/typing"))
}

pub fn typing(channel_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/channels/{channel_id}/typing"))
}

// ---------------------------------------------------------------------------
// 私信
// ---------------------------------------------------------------------------

pub fn dms() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/dms")
}

pub fn open_dm(user_id: &str, first_message: Option<&str>) -> ApiRequest {
    ApiRequest::new(Method::Post, "/api/v1/dms")
        .with_body(json!({ "user_id": user_id, "first_message": first_message }))
}

pub fn dm_messages(dm_id: &str, before: Option<&str>, limit: u32) -> ApiRequest {
    let mut path = format!("/api/v1/dms/{dm_id}/messages?limit={limit}");
    if let Some(before) = before {
        path.push_str("&before=");
        path.push_str(before);
    }
    ApiRequest::new(Method::Get, path)
}

pub fn send_dm_message(dm_id: &str, content: &str, client_nonce: Option<&str>) -> ApiRequest {
    send_dm_message_with_reply(dm_id, content, None, client_nonce)
}

pub fn send_dm_message_with_reply(
    dm_id: &str,
    content: &str,
    reply_to: Option<&str>,
    client_nonce: Option<&str>,
) -> ApiRequest {
    send_dm_message_full(dm_id, content, reply_to, client_nonce, &[])
}

pub fn send_dm_message_full(
    dm_id: &str,
    content: &str,
    reply_to: Option<&str>,
    client_nonce: Option<&str>,
    attachment_ids: &[String],
) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/messages")).with_body(json!({
        "content": content,
        "reply_to": reply_to,
        "client_nonce": client_nonce,
        "attachment_ids": attachment_ids,
    }))
}

pub fn send_dm_sticker_message(dm_id: &str, sticker_id: &str, client_nonce: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/messages")).with_body(
        json!({ "sticker_id": sticker_id, "client_nonce": client_nonce }),
    )
}

pub fn send_dm_gif_message(dm_id: &str, gif_id: &str, client_nonce: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/messages"))
        .with_body(json!({ "gif_id": gif_id, "client_nonce": client_nonce }))
}

pub fn start_dm_call(dm_id: &str, kind: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/call"))
        .with_body(json!({ "kind": kind }))
}

pub fn accept_dm_call(dm_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/call/accept"))
}

pub fn decline_dm_call(dm_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/call/decline"))
}

pub fn hangup_dm_call(dm_id: &str) -> ApiRequest {
    ApiRequest::new(Method::Post, format!("/api/v1/dms/{dm_id}/call/hangup"))
}

pub fn mark_dm_read(dm_id: &str, message_id: Option<&str>) -> ApiRequest {
    ApiRequest::new(Method::Patch, format!("/api/v1/dms/{dm_id}/read"))
        .with_body(json!({ "last_read_message_id": message_id }))
}

pub fn message_requests() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/message-requests?state=pending")
}

pub fn all_message_requests() -> ApiRequest {
    ApiRequest::new(Method::Get, "/api/v1/message-requests?state=all")
}

pub fn ignore_message_request(request_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/message-requests/{request_id}/ignore"),
    )
}

pub fn delete_message_request(request_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Delete,
        format!("/api/v1/message-requests/{request_id}"),
    )
}

pub fn mark_channel_read_api(channel_id: &str, message_id: &str) -> ApiRequest {
    mark_channel_read(channel_id, message_id)
}

pub fn accept_message_request(request_id: &str) -> ApiRequest {
    ApiRequest::new(
        Method::Post,
        format!("/api/v1/message-requests/{request_id}/accept"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_message_cursor() {
        let request = messages("ch1", Some("900"), 50);
        assert_eq!(request.method, Method::Get);
        assert_eq!(request.path, "/api/v1/channels/ch1/messages?limit=50&before=900");
        assert!(request.body.is_none());

        let request = dm_messages("dm1", None, 25);
        assert_eq!(request.path, "/api/v1/dms/dm1/messages?limit=25");
    }

    #[test]
    fn builds_auth_and_send_bodies() {
        let login = login("a@b.com", "pw");
        assert_eq!(login.path, "/api/v1/auth/login");
        assert_eq!(login.body.unwrap()["email"], "a@b.com");

        let send = send_message("ch1", "hi", None, Some("nonce"));
        assert_eq!(send.method, Method::Post);
        assert_eq!(send.body.unwrap()["client_nonce"], "nonce");

        let reaction = remove_reaction("m1", "👍");
        assert_eq!(reaction.path, "/api/v1/messages/m1/reactions/👍");
    }

    #[test]
    fn sends_reply_ids() {
        let channel = send_message("ch1", "hi", Some("m1"), Some("n1"));
        assert_eq!(channel.body.unwrap()["reply_to"], "m1");

        let with_attachment = send_message_with_attachments("ch1", "", Some("m1"), None, &["f1".into()]);
        let body = with_attachment.body.unwrap();
        assert_eq!(body["reply_to"], "m1");
        assert_eq!(body["attachment_ids"][0], "f1");

        let dm = send_dm_message_with_reply("d1", "hi", Some("m2"), Some("n2"));
        let body = dm.body.unwrap();
        assert_eq!(body["reply_to"], "m2");
        assert_eq!(body["client_nonce"], "n2");
    }

    #[test]
    fn builds_voice_requests() {
        let join = voice_join("ch1");
        assert_eq!(join.method, Method::Post);
        assert_eq!(join.path, "/api/v1/channels/ch1/voice/join");

        let leave = voice_leave("ch1");
        assert_eq!(leave.path, "/api/v1/channels/ch1/voice/leave");

        let state = voice_set_state("srv:s1:ch1", false, true, false, true);
        assert_eq!(state.method, Method::Put);
        assert_eq!(state.path, "/api/v1/voice/srv%3As1%3Ach1/me");
        let body = state.body.unwrap();
        assert_eq!(body["mic"], false);
        assert_eq!(body["camera"], true);
        assert_eq!(body["screen"], false);
        assert_eq!(body["deaf"], true);

        let call = set_group_call_state("g1", false, false, true, true);
        assert_eq!(call.method, Method::Patch);
        assert_eq!(call.path, "/api/v1/group-dms/g1/call/state");
        let body = call.body.unwrap();
        assert_eq!(body["screen"], true);
        assert_eq!(body["deaf"], true);
    }

    #[test]
    fn builds_draft_requests() {
        let list = drafts();
        assert_eq!(list.path, "/api/v1/me/drafts");

        let save = save_draft("channel:ch1", "半截消息");
        assert_eq!(save.method, Method::Put);
        assert_eq!(save.path, "/api/v1/me/drafts/channel%3Ach1");
        assert_eq!(save.body.unwrap()["content"], "半截消息");
    }
}
