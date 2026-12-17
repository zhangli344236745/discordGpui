//! 后端 DTO。字段与 `docs/backend-api.md` / FastAPI 输出保持 snake_case。
//!
//! C0 只定义登录与首屏需要的结构；其余域在 C2–C5 接线时继续补。
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ErrorBody {
    pub code: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub request_id: Option<String>,
    #[serde(default)]
    pub retry_after: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct HealthDto {
    pub status: String,
    #[serde(default)]
    pub db: bool,
    #[serde(default)]
    pub livekit: bool,
    #[serde(default)]
    pub gateway_connections: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AuthorDto {
    pub id: String,
    pub name: String,
    pub color: u32,
    /// 作者是否是机器人 / Webhook（服务端 `author.bot`）。
    #[serde(default)]
    pub bot: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct UserDto {
    pub id: String,
    #[serde(default)]
    pub email_verified: bool,
    #[serde(default)]
    pub totp_enabled: bool,
    pub username: String,
    pub tag: String,
    pub display_name: String,
    pub avatar_color: u32,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub custom_status: String,
    #[serde(default)]
    pub custom_status_expires_at: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub platform_admin: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverServerDto {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub icon_color: u32,
    #[serde(default)]
    pub icon_url: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub member_count: u64,
    #[serde(default)]
    pub joined: bool,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub join_approval: bool,
    #[serde(default)]
    pub join_question: String,
    #[serde(default)]
    pub join_questions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ServerDto {
    pub id: String,
    pub name: String,
    pub icon_color: u32,
    #[serde(default)]
    pub icon_url: String,
    #[serde(default)]
    pub banner_url: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub owner_id: String,
    #[serde(default)]
    pub is_public: bool,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub verification_level: u8,
    #[serde(default)]
    pub join_approval: bool,
    #[serde(default)]
    pub join_question: String,
    #[serde(default)]
    pub join_questions: Vec<String>,
    #[serde(default)]
    pub member_count: u32,
    #[serde(default)]
    pub notify_level: String,
    #[serde(default = "default_true")]
    pub join_notify: bool,
    #[serde(default)]
    pub join_role_ids: Vec<String>,
    #[serde(default)]
    pub self_role_ids: Vec<String>,
    #[serde(default)]
    pub welcome_channel_id: Option<String>,
    #[serde(default)]
    pub welcome_message_template: String,
    #[serde(default)]
    pub discovery_status: String,
    #[serde(default)]
    pub discovery_note: String,
    #[serde(default)]
    pub preview_channel_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CategoryDto {
    pub id: String,
    pub server_id: String,
    pub name: String,
    #[serde(default)]
    pub position: i32,
    #[serde(default)]
    pub collapsed: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ChannelDto {
    pub id: String,
    pub server_id: String,
    pub category_id: Option<String>,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub position: i32,
    #[serde(default)]
    pub slowmode_seconds: u64,
    #[serde(default)]
    pub user_limit: u32,
    #[serde(default)]
    pub voice_status: String,
    #[serde(default)]
    pub notify_level: String,
    #[serde(default)]
    pub last_read_message_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ServerTreeDto {
    pub categories: Vec<CategoryDto>,
    pub channels: Vec<ChannelDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct AttachmentDto {
    pub id: String,
    pub filename: String,
    pub mime: String,
    pub size: u64,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub thumbnail_url: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ReadStateDto {
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub last_read_message_id: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct MessageDto {
    pub id: String,
    pub channel_id: String,
    pub author: AuthorDto,
    #[serde(default)]
    pub content: String,
    #[serde(rename = "type", default = "default_message_type")]
    pub msg_type: String,
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub client_nonce: Option<String>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub edited_at: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub reactions: Vec<serde_json::Value>,
    #[serde(default)]
    pub attachments: Vec<AttachmentDto>,
    #[serde(default)]
    pub poll: Option<serde_json::Value>,
    #[serde(default)]
    pub warnings: Vec<serde_json::Value>,
}

fn default_message_type() -> String {
    "text".into()
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FriendDto {
    pub id: String,
    pub username: String,
    pub tag: String,
    pub display_name: String,
    pub avatar_color: u32,
    #[serde(default)]
    pub custom_status: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub online: bool,
    #[serde(default)]
    pub group_id: Option<String>,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MemberDto {
    pub user_id: String,
    pub username: String,
    pub tag: String,
    pub display_name: String,
    #[serde(default)]
    pub nickname: String,
    pub avatar_color: u32,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub custom_status: String,
    #[serde(default)]
    pub role_ids: Vec<String>,
    #[serde(default)]
    pub joined_at: String,
    #[serde(default)]
    pub joined_rank: usize,
    #[serde(default)]
    pub joined_minutes: u32,
    #[serde(default)]
    pub timeout_until: Option<String>,
    #[serde(default)]
    pub timeout_reason: String,
    #[serde(default)]
    pub is_owner: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct RoleDto {
    pub id: String,
    pub server_id: String,
    pub name: String,
    pub color: u32,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub position: i32,
    #[serde(default)]
    pub is_everyone: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct PermissionItemDto {
    pub role_id: String,
    pub permission: String,
    pub state: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct PermissionMatrixDto {
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub items: Vec<PermissionItemDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FriendRequestUserDto {
    pub id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub avatar_color: u32,
    #[serde(default)]
    pub status: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FriendRequestDto {
    pub id: String,
    pub from_user: FriendRequestUserDto,
    pub to_user: FriendRequestUserDto,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub direction: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct FriendRequestPageDto {
    #[serde(default)]
    pub items: Vec<FriendRequestDto>,
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub outgoing: Vec<FriendRequestDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MessageRequestDto {
    pub id: String,
    pub from_user: FriendRequestUserDto,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub first_message: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct MessageRequestPageDto {
    #[serde(default)]
    pub items: Vec<MessageRequestDto>,
    #[serde(default)]
    pub count: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ForumReplyDto {
    pub id: String,
    #[serde(default)]
    pub post_id: String,
    #[serde(default)]
    pub body: String,
    pub author: AuthorDto,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ForumPostDto {
    pub id: String,
    #[serde(default)]
    pub channel_id: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub reply_count: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    pub author: AuthorDto,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub last_activity_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ForumPostDetailDto {
    pub post: ForumPostDto,
    #[serde(default)]
    pub replies: Vec<ForumReplyDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ForumPostPageDto {
    #[serde(default)]
    pub items: Vec<ForumPostDto>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct MemberAnalyticsDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub totals: MemberAnalyticsTotalsDto,
    #[serde(default)]
    pub daily: Vec<MemberAnalyticsDayDto>,
    #[serde(default)]
    pub sources: Vec<MemberAnalyticsSourceDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct MemberAnalyticsTotalsDto {
    #[serde(default)]
    pub joins: u32,
    #[serde(default)]
    pub leaves: u32,
    #[serde(default)]
    pub net: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct MemberAnalyticsDayDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub joins: u32,
    #[serde(default)]
    pub leaves: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct MemberAnalyticsSourceDto {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub count: u32,
}

/// 成员增长 CSV：总计、每日与来源三段。
pub fn member_analytics_csv(data: &MemberAnalyticsDto) -> String {
    fn push_row(csv: &mut String, fields: &[&str]) {
        csv.push_str(&fields.join(","));
        csv.push('\n');
    }

    let mut csv = String::from("section,date,source,count,joins,leaves,net\n");
    let joins = data.totals.joins.to_string();
    let leaves = data.totals.leaves.to_string();
    let net = data.totals.net.to_string();
    push_row(&mut csv, &["totals", "", "", "", &joins, &leaves, &net]);
    for day in &data.daily {
        let day_joins = day.joins.to_string();
        let day_leaves = day.leaves.to_string();
        push_row(
            &mut csv,
            &["daily", &csv_field(&day.date), "", "", &day_joins, &day_leaves, ""],
        );
    }
    for source in &data.sources {
        let count = source.count.to_string();
        push_row(
            &mut csv,
            &[
                "source",
                "",
                &csv_field(&source.source),
                &count,
                "",
                "",
                "",
            ],
        );
    }
    csv
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct SelfRoleDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub assigned: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct EventFeedDto {
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct EventFeedStatusDto {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct EventAttendeeDto {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub checked_in: bool,
    #[serde(default)]
    pub checked_in_at: Option<String>,
    #[serde(default)]
    pub created_at: String,
}

/// 活动出席 CSV：包含报名与签到状态。
pub fn event_attendees_csv(items: &[EventAttendeeDto]) -> String {
    let mut csv = String::from("user_id,display_name,checked_in,checked_in_at,rsvp_at\n");
    for item in items {
        csv.push_str(&format!(
            "{},{},{},{},{}\n",
            csv_field(&item.user_id),
            csv_field(&item.display_name),
            if item.checked_in { "yes" } else { "no" },
            csv_field(item.checked_in_at.as_deref().unwrap_or("")),
            csv_field(&item.created_at)
        ));
    }
    csv
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ServerEventDto {
    pub id: String,
    #[serde(default)]
    pub server_id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub channel_id: Option<String>,
    #[serde(default)]
    pub starts_at: String,
    #[serde(default)]
    pub duration_minutes: u32,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub going_count: u32,
    #[serde(default)]
    pub going: bool,
    #[serde(default)]
    pub reminder_minutes: u32,
    #[serde(default)]
    pub checked_in: bool,
    #[serde(default)]
    pub checked_in_count: u32,
    #[serde(default)]
    pub creator: AuthorDto,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BoostDto {
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub level: u32,
    #[serde(default)]
    pub boosted: bool,
    #[serde(default)]
    pub boosters: Vec<AuthorDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WelcomeDto {
    #[serde(default)]
    pub welcome: Option<WelcomeConfigDto>,
    #[serde(default)]
    pub accepted: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WelcomeConfigDto {
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub require_rules: bool,
    #[serde(default)]
    pub rules: Vec<WelcomeRuleDto>,
    #[serde(default)]
    pub recommended: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WelcomeRuleDto {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct AutoModRuleDto {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub trigger: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub allow_domains: Vec<String>,
    #[serde(default)]
    pub max_links: u32,
    #[serde(default)]
    pub mention_limit: u32,
    #[serde(default)]
    pub rate_limit: u32,
    #[serde(default)]
    pub rate_window_seconds: u32,
    #[serde(default)]
    pub exempt_role_ids: Vec<String>,
    #[serde(default)]
    pub exempt_channel_ids: Vec<String>,
    #[serde(default)]
    pub exempt_category_ids: Vec<String>,
    #[serde(default)]
    pub active_from: String,
    #[serde(default)]
    pub active_until: String,
    #[serde(default)]
    pub daily_from: String,
    #[serde(default)]
    pub daily_until: String,
    #[serde(default)]
    pub daily_days: Vec<u32>,
    #[serde(default)]
    pub holiday_mode: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct AuditDto {
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub actor: AuthorDto,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub minutes_ago: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AuditPageDto {
    #[serde(default)]
    pub items: Vec<AuditDto>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct VoiceParticipantDto {
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default = "default_true")]
    pub mic: bool,
    #[serde(default)]
    pub camera: bool,
    #[serde(default)]
    pub screen: bool,
    #[serde(default)]
    pub deaf: bool,
    #[serde(default)]
    pub server_deaf: bool,
    #[serde(default)]
    pub server_muted: bool,
    #[serde(default)]
    pub joined_at: String,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoicePermissionsDto {
    #[serde(default)]
    pub manage_channels: bool,
    #[serde(default)]
    pub mute_members: bool,
    #[serde(default)]
    pub deafen_members: bool,
    #[serde(default)]
    pub move_members: bool,
    #[serde(default)]
    pub use_soundboard: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct VoiceJoinDto {
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub url: String,
    pub room: String,
    #[serde(default)]
    pub participants: Vec<VoiceParticipantDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SessionInfoDto {
    pub id: String,
    #[serde(default)]
    pub device: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TwoFactorSetupDto {
    pub secret: String,
    #[serde(default)]
    pub otpauth_url: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TwoFactorEnabledDto {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub recovery_codes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SecurityAuditDto {
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BotDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub created_at: String,
    /// Bot 在本服务器发出的消息数。
    #[serde(default)]
    pub message_count: u32,
    /// 最近一次发言时间（ISO）；未发言为空。
    #[serde(default)]
    pub last_active_at: String,
    /// 最近一次发言内容摘要。
    #[serde(default)]
    pub last_active_preview: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BotCreatedDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tag: String,
    pub token: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WebhookDto {
    pub id: String,
    pub name: String,
    pub channel_id: String,
    #[serde(default)]
    pub created_at: String,
    /// 该 Webhook 累计投递的消息数。
    #[serde(default)]
    pub delivery_count: u32,
    /// 最近一次投递时间（ISO）；未投递为空。
    #[serde(default)]
    pub last_delivery_at: String,
    /// 最近一次投递内容摘要（去换行、截断 80 字）；未投递为空。
    #[serde(default)]
    pub last_delivery_preview: String,
    /// 最近 5 条投递，新到旧。
    #[serde(default)]
    pub recent_deliveries: Vec<WebhookDeliveryDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct WebhookDeliveryDto {
    pub id: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WebhookCreatedDto {
    pub id: String,
    pub name: String,
    pub channel_id: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub token: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SlashCommandDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub response: String,
    /// 自定义命令累计调用次数。
    #[serde(default)]
    pub use_count: u32,
    /// 最近一次调用时间（ISO）；未调用为空。
    #[serde(default)]
    pub last_used_at: String,
    /// 最近调用最多的用户（最多 3 个）。
    #[serde(default)]
    pub usage_users: Vec<CommandUsageDto>,
    /// 最近调用最多的频道（最多 3 个）。
    #[serde(default)]
    pub usage_channels: Vec<CommandUsageDto>,
    /// 按天聚合的调用趋势（最后一天为今天）。
    #[serde(default)]
    pub usage_trend: Vec<CommandTrendPoint>,
    /// 趋势覆盖的天数（全部=14，近 7 天=7，近 30 天=30）。
    #[serde(default)]
    pub trend_days: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct CommandTrendPoint {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub count: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct CommandUsageDto {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub last_used_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ServerEmojiDto {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct ReportDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub target_kind: String,
    #[serde(default)]
    pub target_id: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub reporter: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct ChannelOverrideDto {
    #[serde(default)]
    pub role_id: String,
    #[serde(default)]
    pub permission: String,
    #[serde(default)]
    pub state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct OverrideChangeDto {
    #[serde(default)]
    pub permission: String,
    #[serde(default)]
    pub before: bool,
    #[serde(default)]
    pub after: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct OverridePreviewMemberDto {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub changes: Vec<OverrideChangeDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct OverridePreviewDto {
    #[serde(default)]
    pub items: Vec<OverridePreviewMemberDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct MemberPermissionsDto {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub channel_id: String,
    #[serde(default)]
    pub is_owner: bool,
    #[serde(default)]
    pub roles: Vec<RoleDto>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub rating_average: f32,
    #[serde(default)]
    pub rating_count: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct ChannelOverridesDto {
    #[serde(default)]
    pub items: Vec<ChannelOverrideDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupDmMemberDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub custom_role_id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupRoleDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub can_manage_members: bool,
    #[serde(default)]
    pub can_edit_info: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupDmDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub owner_id: String,
    #[serde(default)]
    pub members: Vec<GroupDmMemberDto>,
    #[serde(default)]
    pub unread: u32,
    #[serde(default)]
    pub last_message: String,
    #[serde(default)]
    pub last_at: Option<String>,
    #[serde(default)]
    pub announcement: String,
    #[serde(default)]
    pub announcement_by: Option<String>,
    #[serde(default)]
    pub announcement_updated_at: Option<String>,
    #[serde(default = "default_true")]
    pub admin_can_manage_members: bool,
    #[serde(default = "default_true")]
    pub admin_can_edit_info: bool,
    #[serde(default = "default_true")]
    pub members_can_add: bool,
    #[serde(default)]
    pub roles: Vec<GroupRoleDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct EventSubscriptionDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub secret: String,
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub last_event_id: Option<String>,
    #[serde(default)]
    pub last_status: Option<i32>,
    #[serde(default)]
    pub last_error: String,
    #[serde(default)]
    pub last_delivery_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct EventSubscriptionListDto {
    #[serde(default)]
    pub items: Vec<EventSubscriptionDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct AppealDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub review_note: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub reviewed_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct AppealListDto {
    #[serde(default)]
    pub items: Vec<AppealDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct ScheduledMessageDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub target_id: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub attachment_ids: Vec<String>,
    #[serde(default)]
    pub send_at: i64,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub error: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct ScheduledListDto {
    #[serde(default)]
    pub items: Vec<ScheduledMessageDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupMessageDto {
    pub id: String,
    pub group_id: String,
    pub author: AuthorDto,
    #[serde(default)]
    pub content: String,
    #[serde(rename = "type", default = "default_message_type")]
    pub msg_type: String,
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub client_nonce: Option<String>,
    #[serde(default)]
    pub edited_at: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub attachments: Vec<AttachmentDto>,
    #[serde(default)]
    pub reactions: Vec<serde_json::Value>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct BotAppDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub icon_color: u32,
    #[serde(default)]
    pub published: bool,
    #[serde(default)]
    pub owner_name: String,
    #[serde(default)]
    pub owner_id: String,
    #[serde(default)]
    pub bot_user_id: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub website_url: String,
    #[serde(default)]
    pub review_status: String,
    #[serde(default)]
    pub review_note: String,
    #[serde(default)]
    pub submitted_at: Option<String>,
    #[serde(default)]
    pub reviewed_at: Option<String>,
    #[serde(default)]
    pub installations: u32,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub rating_average: f32,
    #[serde(default)]
    pub rating_count: u32,
}


#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct BotAnalyticsDayDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub messages: u32,
    #[serde(default)]
    pub installations: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct BotAnalyticsServerDto {
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub server_name: String,
    #[serde(default)]
    pub messages: u32,
    #[serde(default)]
    pub installed_at: Option<String>,
    #[serde(default)]
    pub active: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct BotAppAnalyticsDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub total_installations: u32,
    #[serde(default)]
    pub active_installations: u32,
    #[serde(default)]
    pub new_installations: u32,
    #[serde(default)]
    pub total_messages: u32,
    #[serde(default)]
    pub active_servers: u32,
    #[serde(default)]
    pub daily: Vec<BotAnalyticsDayDto>,
    #[serde(default)]
    pub servers: Vec<BotAnalyticsServerDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct StageMemberDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub role: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct StageDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub channel_id: String,
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub started_by: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub members: Vec<StageMemberDto>,
    #[serde(default)]
    pub speakers: Vec<StageMemberDto>,
    #[serde(default)]
    pub audience: Vec<StageMemberDto>,
    #[serde(default)]
    pub requests: Vec<StageMemberDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct StageResponseDto {
    #[serde(default)]
    pub stage: Option<StageDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ReleaseInfoDto {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub minimum_os: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct SupportTicketDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct StatusComponentDto {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ServiceStatusDto {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub components: Vec<StatusComponentDto>,
    #[serde(default)]
    pub checked_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct InviteAnalyticsItemDto {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub uses: u32,
    #[serde(default)]
    pub joins: u32,
    #[serde(default)]
    pub unique_users: u32,
    #[serde(default)]
    pub creator_name: String,
    #[serde(default)]
    pub last_joined_at: Option<String>,
    #[serde(default)]
    pub revoked: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct InviteLeaderboardItemDto {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub joins: u32,
    #[serde(default)]
    pub unique_users: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct InviteAnalyticsDto {
    #[serde(default)]
    pub total_joins: u32,
    #[serde(default)]
    pub unique_users: u32,
    #[serde(default)]
    pub last_7_days: u32,
    #[serde(default)]
    pub invites: Vec<InviteAnalyticsItemDto>,
    #[serde(default)]
    pub leaderboard: Vec<InviteLeaderboardItemDto>,
}



#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoiceAnalyticsDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub totals: VoiceAnalyticsTotalsDto,
    #[serde(default)]
    pub daily: Vec<VoiceAnalyticsDayDto>,
    #[serde(default)]
    pub channels: Vec<VoiceAnalyticsChannelDto>,
    #[serde(default)]
    pub top_users: Vec<VoiceAnalyticsUserDto>,
    #[serde(default)]
    pub recent_sessions: Vec<VoiceSessionItemDto>,
}

pub(crate) fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// 语音会话明细 CSV：一行一条会话。
pub fn voice_session_details_csv(items: &[VoiceSessionItemDto]) -> String {
    let mut csv = String::from("user,channel,joined_at,left_at,duration_seconds\n");
    for item in items {
        csv.push_str(&format!(
            "{},{},{},{},{}\n",
            csv_field(&item.name),
            csv_field(&item.channel_name),
            csv_field(&item.joined_at),
            csv_field(&item.left_at),
            item.duration_secs
        ));
    }
    csv
}

impl VoiceAnalyticsDto {
    /// 导出为 CSV，首行为表头，totals/daily/channels 分别成行。
    pub fn to_csv(&self) -> String {
        let mut csv = String::from(
            "section,name,date,sessions,seconds,unique_users,average_seconds,peak_concurrency\n",
        );
        csv.push_str(&format!(
            "totals,,,{},{},{},{},{}\n",
            self.totals.sessions,
            self.totals.seconds,
            self.totals.unique_users,
            self.totals.average_seconds,
            self.totals.peak_concurrency
        ));
        for day in &self.daily {
            csv.push_str(&format!(
                "daily,{},,{},{},,,\n",
                csv_field(&day.date),
                day.sessions,
                day.seconds
            ));
        }
        for channel in &self.channels {
            csv.push_str(&format!(
                "channel,{},,{},{},,,\n",
                csv_field(&channel.name),
                channel.sessions,
                channel.seconds
            ));
        }
        for user in &self.top_users {
            csv.push_str(&format!(
                "user,{},,{},{},,,\n",
                csv_field(&user.name),
                user.sessions,
                user.seconds
            ));
        }
        csv
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoiceAnalyticsTotalsDto {
    #[serde(default)]
    pub sessions: u32,
    #[serde(default)]
    pub seconds: u64,
    #[serde(default)]
    pub unique_users: u32,
    #[serde(default)]
    pub average_seconds: u64,
    #[serde(default)]
    pub peak_concurrency: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoiceAnalyticsDayDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub sessions: u32,
    #[serde(default)]
    pub seconds: u64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoiceSessionItemDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub channel_id: String,
    #[serde(default)]
    pub channel_name: String,
    #[serde(default)]
    pub joined_at: String,
    #[serde(default)]
    pub left_at: String,
    #[serde(default)]
    pub duration_secs: u64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoiceSessionPageDto {
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
    #[serde(default)]
    pub items: Vec<VoiceSessionItemDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoiceAnalyticsUserDto {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub sessions: u32,
    #[serde(default)]
    pub seconds: u64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct VoiceAnalyticsChannelDto {
    #[serde(default)]
    pub channel_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub sessions: u32,
    #[serde(default)]
    pub seconds: u64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct SoundboardSoundDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct ReminderDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub message_id: String,
    #[serde(default)]
    pub scope_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub remind_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupMessageEditDto {
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub edited_by: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupCallParticipantDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub muted: bool,
    #[serde(default = "default_true")]
    pub mic_on: bool,
    #[serde(default)]
    pub camera_on: bool,
    #[serde(default)]
    pub screen_on: bool,
    #[serde(default)]
    pub deaf: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupCallInviteDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct GroupCallDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub group_id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub started_by: String,
    #[serde(default)]
    pub participants: Vec<GroupCallParticipantDto>,
    #[serde(default)]
    pub invites: Vec<GroupCallInviteDto>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct RetentionDto {
    #[serde(default)]
    pub message_days: u32,
    #[serde(default)]
    pub attachment_days: u32,
    #[serde(default)]
    pub audit_days: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct LegalHoldDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub target_kind: String,
    #[serde(default)]
    pub target_id: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct StickerDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub pack: String,
    #[serde(default)]
    pub emoji: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct StickerPackDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub stickers: Vec<StickerDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct GifDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub emoji: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CommandResultDto {
    #[serde(default)]
    pub response: String,
    #[serde(default)]
    pub message_id: Option<String>,
    #[serde(default)]
    pub ephemeral: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DraftDto {
    pub scope: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub attachments: Vec<serde_json::Value>,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BookmarkDto {
    pub target_id: String,
    #[serde(default)]
    pub target_kind: String,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub author: Option<AuthorDto>,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub saved_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct NotificationDto {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub target_kind: String,
    #[serde(default)]
    pub target_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub read: bool,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct NotificationPageDto {
    #[serde(default)]
    pub items: Vec<NotificationDto>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SearchHitDto {
    pub message_id: String,
    #[serde(default)]
    pub channel_id: String,
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub channel_name: String,
    #[serde(default)]
    pub dm_id: Option<String>,
    pub author: AuthorDto,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct SearchPageDto {
    #[serde(default)]
    pub items: Vec<SearchHitDto>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct InviteDto {
    pub code: String,
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub channel_id: String,
    #[serde(default)]
    pub created_by: String,
    #[serde(default)]
    pub max_uses: Option<u32>,
    #[serde(default)]
    pub uses: u32,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub revoked: bool,
    #[serde(default)]
    pub valid: bool,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BanDto {
    pub user_id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub banned_by: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BlockDto {
    pub user_id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct JoinRequestPageDto {
    #[serde(default)]
    pub items: Vec<JoinRequestDto>,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub total: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct MemberNotePartyDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MemberNoteBatchDto {
    pub id: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub target: MemberNotePartyDto,
    #[serde(default)]
    pub author: MemberNotePartyDto,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct JoinRequestUserDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct JoinRequestDto {
    pub id: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub reject_reason: String,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub answer: String,
    #[serde(default)]
    pub questions: Vec<String>,
    #[serde(default)]
    pub answers: Vec<String>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub user: JoinRequestUserDto,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct TemplateReportReporterDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct TemplateReportTemplateDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub taken_down: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TemplateReportDto {
    pub id: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub reporter: TemplateReportReporterDto,
    #[serde(default)]
    pub template: TemplateReportTemplateDto,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MutualDto {
    #[serde(default)]
    pub servers: Vec<String>,
    #[serde(default)]
    pub friends: Vec<String>,
    #[serde(default)]
    pub dms: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TemplatePreviewChannelDto {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub kind: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TemplatePreviewCategoryDto {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub channels: Vec<TemplatePreviewChannelDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TemplateUsageStatDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub total_uses: u32,
    #[serde(default)]
    pub uses_30d: u32,
    #[serde(default)]
    pub last_used_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct TemplateKindCountsDto {
    #[serde(default)]
    pub create: u32,
    #[serde(default)]
    pub apply: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TemplateTopUserDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub count: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct TemplateDailyDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub count: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TemplateStatsDto {
    #[serde(default)]
    pub total_uses: u32,
    #[serde(default)]
    pub uses_30d: u32,
    #[serde(default)]
    pub by_kind: TemplateKindCountsDto,
    #[serde(default)]
    pub top_users: Vec<TemplateTopUserDto>,
    #[serde(default)]
    pub daily: Vec<TemplateDailyDto>,
    #[serde(default)]
    pub templates: Vec<TemplateUsageStatDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ServerTemplateDto {
    pub id: String,
    pub code: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub usage_count: u32,
    #[serde(default)]
    pub categories: u32,
    #[serde(default)]
    pub channels: u32,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub preview: Vec<TemplatePreviewCategoryDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MemberNoteDto {
    pub id: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub created_at: String,
    pub author: AuthorDto,
    #[serde(default)]
    pub can_delete: bool,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FriendNoteDto {
    pub friend_id: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FriendGroupDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub position: i32,
    #[serde(default)]
    pub count: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ServerFolderDto {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "folder_color_default")]
    pub color: u32,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub position: i32,
    #[serde(default)]
    pub server_ids: Vec<String>,
}

fn folder_color_default() -> u32 {
    0x5865F2
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ServerFolderListDto {
    #[serde(default)]
    pub folders: Vec<ServerFolderDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DmUserDto {
    pub id: String,
    pub username: String,
    pub tag: String,
    pub display_name: String,
    pub avatar_color: u32,
    #[serde(default)]
    pub custom_status: String,
    #[serde(default)]
    pub status: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DmLastMessageDto {
    pub id: String,
    pub author_id: String,
    #[serde(default)]
    pub content: String,
    #[serde(rename = "type", default = "default_message_type")]
    pub msg_type: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DmDto {
    pub id: String,
    pub user: DmUserDto,
    #[serde(default)]
    pub last_message: Option<DmLastMessageDto>,
    #[serde(default)]
    pub unread: u32,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub has_draft: bool,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct DmMessageDto {
    pub id: String,
    pub dm_id: String,
    pub author: AuthorDto,
    #[serde(default)]
    pub content: String,
    #[serde(rename = "type", default = "default_message_type")]
    pub msg_type: String,
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub client_nonce: Option<String>,
    #[serde(default)]
    pub edited_at: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub attachments: Vec<AttachmentDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct PageDto<T> {
    #[serde(default = "Vec::new")]
    pub items: Vec<T>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ChannelUnreadDto {
    pub channel_id: String,
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub unread: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DmUnreadDto {
    pub dm_id: String,
    #[serde(default)]
    pub unread: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct UnreadCountsDto {
    #[serde(default)]
    pub mentions: u32,
    #[serde(default)]
    pub friend_requests: u32,
    #[serde(default)]
    pub notifications: u32,
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub servers: Vec<serde_json::Value>,
    #[serde(default)]
    pub channels: Vec<ChannelUnreadDto>,
    #[serde(default)]
    pub dms: Vec<DmUnreadDto>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TokensDto {
    pub access_token: String,
    pub refresh_token: String,
    #[serde(default)]
    pub token_type: String,
    #[serde(default)]
    pub expires_in: u64,
}

/// 登录/注册请求体，放在 DTO 模块便于 worker 直接序列化。
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LoginDto {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct RegisterDto {
    pub email: String,
    pub password: String,
    pub username: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct RefreshDto {
    pub refresh_token: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_message_and_tree() {
        let message: MessageDto = serde_json::from_str(
            r#"{"id":"1","channel_id":"2","author":{"id":"3","name":"Alice","color":5865},
                "content":"hi","type":"text","pinned":false,"edited_at":null,
                "created_at":"2026-11-24T00:00:00Z","reactions":[],"attachments":[]}"#,
        )
        .unwrap();
        assert_eq!(message.id, "1");
        assert_eq!(message.msg_type, "text");
        assert_eq!(message.author.name, "Alice");

        let tree: ServerTreeDto = serde_json::from_str(
            r#"{"categories":[{"id":"c1","server_id":"s1","name":"文字","position":0,"collapsed":false}],
                "channels":[{"id":"ch1","server_id":"s1","category_id":"c1","name":"一般",
                "kind":"text","topic":"","position":0,"notify_level":"inherit",
                "last_read_message_id":null}]}"#,
        )
        .unwrap();
        assert_eq!(tree.categories.len(), 1);
        assert_eq!(tree.channels[0].name, "一般");
    }

    #[test]
    fn parses_tokens_and_error() {
        let tokens: TokensDto = serde_json::from_str(
            r#"{"access_token":"a","refresh_token":"r","token_type":"Bearer","expires_in":900}"#,
        )
        .unwrap();
        assert_eq!(tokens.expires_in, 900);

        let envelope: ErrorEnvelope =
            serde_json::from_str(r#"{"error":{"code":"CONFLICT","message":"重名"}}"#).unwrap();
        assert_eq!(envelope.error.code, "CONFLICT");
    }

    #[test]
    fn voice_analytics_csv_has_header_and_escapes_names() {
        let data = VoiceAnalyticsDto {
            days: 7,
            totals: VoiceAnalyticsTotalsDto {
                sessions: 3,
                seconds: 120,
                unique_users: 2,
                average_seconds: 40,
                peak_concurrency: 2,
            },
            daily: vec![VoiceAnalyticsDayDto {
                date: "2026-12-08".into(),
                sessions: 1,
                seconds: 60,
            }],
            channels: vec![VoiceAnalyticsChannelDto {
                channel_id: "c1".into(),
                name: "闲聊, 频道".into(),
                sessions: 2,
                seconds: 60,
            }],
            top_users: vec![VoiceAnalyticsUserDto {
                user_id: "u1".into(),
                name: "阿岚".into(),
                sessions: 2,
                seconds: 60,
            }],
            recent_sessions: vec![],
        };
        let csv = data.to_csv();
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "section,name,date,sessions,seconds,unique_users,average_seconds,peak_concurrency"
        );
        assert_eq!(lines[1], "totals,,,3,120,2,40,2");
        assert_eq!(lines[2], "daily,2026-12-08,,1,60,,,");
        assert_eq!(lines[3], "channel,\"闲聊, 频道\",,2,60,,,");
        assert_eq!(lines[4], "user,阿岚,,2,60,,,");
        assert!(csv.ends_with('\n'));
    }

    #[test]
    fn voice_session_details_csv_escapes_fields() {
        let items = vec![VoiceSessionItemDto {
            id: "s1".into(),
            user_id: "u1".into(),
            name: "阿岚, \"岚\"".into(),
            channel_id: "c1".into(),
            channel_name: "闲聊\n频道".into(),
            joined_at: "2026-12-09T10:00:00+00:00".into(),
            left_at: "2026-12-09T10:05:00+00:00".into(),
            duration_secs: 300,
        }];
        let csv = voice_session_details_csv(&items);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "user,channel,joined_at,left_at,duration_seconds"
        );
        assert!(lines[1].starts_with("\"阿岚, \"\"岚\"\"\",\"闲聊"));
        assert!(csv.contains(
            "频道\",2026-12-09T10:00:00+00:00,2026-12-09T10:05:00+00:00,300"
        ));
    }

    #[test]
    fn member_analytics_csv_has_sections() {
        let data = MemberAnalyticsDto {
            days: 30,
            totals: MemberAnalyticsTotalsDto {
                joins: 3,
                leaves: 1,
                net: 2,
            },
            daily: vec![MemberAnalyticsDayDto {
                date: "2026-12-10".into(),
                joins: 2,
                leaves: 1,
            }],
            sources: vec![MemberAnalyticsSourceDto {
                source: "invite".into(),
                count: 2,
            }],
        };
        let csv = member_analytics_csv(&data);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "section,date,source,count,joins,leaves,net"
        );
        assert_eq!(lines[1], "totals,,,,3,1,2");
        assert_eq!(lines[2], "daily,2026-12-10,,,2,1,");
        assert_eq!(lines[3], "source,,invite,2,,,");
    }

    #[test]
    fn event_attendees_csv_marks_checkin_and_escapes() {
        let items = vec![
            EventAttendeeDto {
                user_id: "u1".into(),
                display_name: "阿岚, \"岚\"".into(),
                checked_in: true,
                checked_in_at: Some("2026-12-10T10:05:00+00:00".into()),
                created_at: "2026-12-10T10:00:00+00:00".into(),
            },
            EventAttendeeDto {
                user_id: "u2".into(),
                display_name: "小明".into(),
                checked_in: false,
                checked_in_at: None,
                created_at: "2026-12-10T10:01:00+00:00".into(),
            },
        ];
        let csv = event_attendees_csv(&items);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "user_id,display_name,checked_in,checked_in_at,rsvp_at"
        );
        assert_eq!(
            lines[1],
            "u1,\"阿岚, \"\"岚\"\"\",yes,2026-12-10T10:05:00+00:00,2026-12-10T10:00:00+00:00"
        );
        assert_eq!(
            lines[2],
            "u2,小明,no,,2026-12-10T10:01:00+00:00"
        );
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AutoModHolidayDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallDto {
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub user_name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub shift_id: Option<String>,
    #[serde(default)]
    pub shift_starts_at: Option<String>,
    #[serde(default)]
    pub shift_ends_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallShiftDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub user_name: String,
    #[serde(default)]
    pub starts_at: String,
    #[serde(default)]
    pub ends_at: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub active: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallCalendarDayDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub weekday: u32,
    #[serde(default)]
    pub shifts: Vec<OncallShiftDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallCalendarDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub start_date: String,
    #[serde(default)]
    pub items: Vec<OncallCalendarDayDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallFeedDto {
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallHistoryDto {
    #[serde(default)]
    pub items: Vec<OncallShiftDto>,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub next_offset: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallStatDto {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub user_name: String,
    #[serde(default)]
    pub minutes: u32,
    #[serde(default)]
    pub shift_count: u32,
    #[serde(default)]
    pub current: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallStatsDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub total_minutes: u32,
    #[serde(default)]
    pub current_user_id: Option<String>,
    #[serde(default)]
    pub items: Vec<OncallStatDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallTrendDayDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub minutes: u32,
    #[serde(default)]
    pub shift_count: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallTrendDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub total_minutes: u32,
    #[serde(default)]
    pub items: Vec<OncallTrendDayDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct OncallWarningDto {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub minutes: u32,
    #[serde(default)]
    pub user_id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct OncallGapDto {
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub end: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct OncallHealthDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub coverage_percent: f32,
    #[serde(default)]
    pub uncovered_minutes: u32,
    #[serde(default)]
    pub gaps: Vec<OncallGapDto>,
    #[serde(default)]
    pub warnings: Vec<OncallWarningDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ServerReviewDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub owner_name: String,
    #[serde(default)]
    pub discovery_status: String,
    #[serde(default)]
    pub discovery_note: String,
    #[serde(default)]
    pub member_count: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverDetailChannelDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub kind: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverDetailCategoryDto {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub channels: Vec<DiscoverDetailChannelDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverDetailRuleDto {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverWelcomeDto {
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rules: Vec<DiscoverDetailRuleDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverServerDetailDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub icon_color: u32,
    #[serde(default)]
    pub icon_url: String,
    #[serde(default)]
    pub banner_url: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub member_count: u32,
    #[serde(default)]
    pub owner_name: String,
    #[serde(default)]
    pub joined: bool,
    #[serde(default)]
    pub categories: Vec<DiscoverDetailCategoryDto>,
    #[serde(default)]
    pub uncategorized: Vec<DiscoverDetailChannelDto>,
    #[serde(default)]
    pub preview_channel: Option<DiscoverDetailChannelDto>,
    #[serde(default)]
    pub preview_messages: Vec<DiscoverPreviewMessageDto>,
    #[serde(default)]
    pub members: Vec<DiscoverMemberDto>,
    #[serde(default)]
    pub welcome: Option<DiscoverWelcomeDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverPreviewMessageDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub author: AuthorDto,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DiscoverMemberDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub bot: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct PermissionChangeItemDto {
    #[serde(default)]
    pub role_id: String,
    #[serde(default)]
    pub permission: String,
    #[serde(default)]
    pub before: String,
    #[serde(default)]
    pub after: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct PermissionChangeDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub actor_name: String,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub channel_name: String,
    #[serde(default)]
    pub changes: Vec<PermissionChangeItemDto>,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct PermissionChangesDto {
    #[serde(default)]
    pub items: Vec<PermissionChangeDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct PermissionTemplateSummaryDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub created_by: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct PermissionTemplateDiffItemDto {
    #[serde(default)]
    pub role_name: String,
    #[serde(default)]
    pub permission: String,
    #[serde(default)]
    pub before: String,
    #[serde(default)]
    pub after: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct PermissionTemplateOverrideDiffDto {
    #[serde(default)]
    pub channel_name: String,
    #[serde(default)]
    pub role_name: String,
    #[serde(default)]
    pub permission: String,
    #[serde(default)]
    pub before: String,
    #[serde(default)]
    pub after: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct PermissionTemplateDiffDto {
    #[serde(default)]
    pub template_name: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub roles_added: Vec<String>,
    #[serde(default)]
    pub roles_removed: Vec<String>,
    #[serde(default)]
    pub permission_changes: Vec<PermissionTemplateDiffItemDto>,
    #[serde(default)]
    pub override_changes: Vec<PermissionTemplateOverrideDiffDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AdminOverviewDayDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub messages: u32,
    #[serde(default)]
    pub active_users: u32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AdminOverviewServerDto {
    #[serde(default)]
    pub server_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub messages: u64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AdminOverviewDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub total_users: u64,
    #[serde(default)]
    pub new_users: u64,
    #[serde(default)]
    pub active_users: u64,
    #[serde(default)]
    pub total_servers: u64,
    #[serde(default)]
    pub public_servers: u64,
    #[serde(default)]
    pub pending_reports: u64,
    #[serde(default)]
    pub messages: u64,
    #[serde(default)]
    pub storage_bytes: u64,
    #[serde(default)]
    pub daily: Vec<AdminOverviewDayDto>,
    #[serde(default)]
    pub top_servers: Vec<AdminOverviewServerDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct SlaComponentDto {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub checks: u64,
    #[serde(default)]
    pub uptime: f32,
    #[serde(default)]
    pub incidents: u64,
    #[serde(default)]
    pub status: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct SlaDayDto {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub checks: u64,
    #[serde(default)]
    pub uptime: f32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct SlaDto {
    #[serde(default)]
    pub days: u32,
    #[serde(default)]
    pub generated_at: String,
    #[serde(default)]
    pub components: Vec<SlaComponentDto>,
    #[serde(default)]
    pub daily: Vec<SlaDayDto>,
    #[serde(default)]
    pub incidents: Vec<SlaIncidentDto>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct SlaIncidentDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub started_at: String,
    #[serde(default)]
    pub ended_at: Option<String>,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub duration_minutes: u64,
}
