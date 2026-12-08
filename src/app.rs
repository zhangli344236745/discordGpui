use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use async_channel::Receiver;

use gpui_kit::*;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{v_flex, Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder as _;

use crate::data::{
    persist,
    seed_discover_servers, seed_dm_conversations, seed_dm_messages, seed_friend_requests,
    seed_forum_posts, seed_message_requests, gif_categories, help_categories, seed_friend_groups,
    seed_friends, seed_gifs, seed_bookmarks, seed_welcome_screens, seed_boosts,
    seed_audit, seed_events, seed_help_articles, seed_invites, seed_me, seed_roles,
    seed_members, seed_messages, seed_servers,
    seed_automod_rules, seed_bans, seed_permissions, seed_stickers, seed_threads, sticker_packs,
    Attachment, AuditEntry, AuditKind, AutoModAction, AutoModRule, BannedUser, Bookmark, Category,
    Channel, ChannelKind, DeliveryStatus,
    ChannelPermissionPreset, ChatThread, DiscoverServer,     DmConversation, EditRevision, EventCategory, ForwardOrigin, ForwardTarget, ForumPost, ForumReply, ForumSort, Friend, FriendRequest,
    FriendTab, Gif, HelpArticle, Invite, InviteExpiry, Member, MessageRequest,
    MessageRequestState, MyProfile,
    MemberGroup, Message, Notification, NotificationKind, NotificationTarget, NotifyLevel,
    PermissionGrant, PermissionState, Poll, Reaction, RolePermissionPreset,
    ReadReceipt,
    ReplyRef, Role, SearchHit, Server, ServerBoost, Booster, ServerEvent, ServerWelcome, Sticker, ThreadReply,
    UserStatus, VoiceParticipant, WelcomeRule,
};
use crate::net::dto::{
    DmDto, FriendDto, FriendGroupDto, MemberDto, MessageDto, PageDto, PermissionMatrixDto, RoleDto,
    ServerDto, ServerTreeDto, UnreadCountsDto, UserDto,
};
use crate::net::hydrate::{self, RemoteIndex};
use crate::net::auth;
use crate::net::ws::{NetEvent, WsClient};
use crate::net::{api, NetClient, NetConfig, NetError, NetErrorKind};
use crate::ui::theme::palette;
use crate::ui::{
    call_history_panel, category_dialog, category_menu, channel_menu, channel_sidebar, chat,
    create_dialog, dm_call_panel,
    dm_sidebar, discover, events_panel, friend_group_dialog, friend_group_menu, forum, friends,
    help_center, invite_dialog, member_list, member_nick_dialog, message_requests_panel, profile_card,
    server_menu, server_rail,
    login, member_menu, screen_picker, search_center, server_settings, settings, status_menu,
    stage, topic_dialog, voice_room, voice_status, welcome,
};

/// 启动 / 登录阶段：检查后端 → 登录页 → 首屏同步 → 主界面。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuthStatus {
    Checking,
    Login,
    Booting,
    Ready,
    Demo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoginMode {
    Login,
    Register,
    Forgot,
}

/// 主视图模式：服务器频道 / 私信 / 好友。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewMode {
    Server,
    DirectMessage,
    Friends,
    /// 探索页：整屏展示可加入的公开服务器。
    Discover,
}

/// 日程面板的状态筛选。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EventFilter {
    All,
    Upcoming,
    Live,
    Ended,
}

impl EventFilter {
    pub(crate) fn label(self) -> &'static str {
        match self {
            EventFilter::All => "全部",
            EventFilter::Upcoming => "即将开始",
            EventFilter::Live => "进行中",
            EventFilter::Ended => "已结束",
        }
    }
}

/// 收件箱筛选：全部 / 未读 / 按来源类型。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotificationFilter {
    All,
    Unread,
    Mention,
    Dm,
    UnreadChannel,
    FriendRequest,
    System,
}

impl NotificationFilter {
    pub(crate) const ALL: [NotificationFilter; 7] = [
        NotificationFilter::All,
        NotificationFilter::Unread,
        NotificationFilter::Mention,
        NotificationFilter::Dm,
        NotificationFilter::UnreadChannel,
        NotificationFilter::FriendRequest,
        NotificationFilter::System,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            NotificationFilter::All => "全部",
            NotificationFilter::Unread => "未读",
            NotificationFilter::Mention => "提及",
            NotificationFilter::Dm => "私信",
            NotificationFilter::UnreadChannel => "频道",
            NotificationFilter::FriendRequest => "好友请求",
            NotificationFilter::System => "系统",
        }
    }

    /// 该筛选是否接受这个来源类型；`Unread` 只按已读状态过滤。
    pub(crate) fn matches_kind(self, kind: NotificationKind) -> bool {
        match self {
            NotificationFilter::All | NotificationFilter::Unread => true,
            NotificationFilter::Mention => kind == NotificationKind::Mention,
            NotificationFilter::Dm => kind == NotificationKind::Dm,
            NotificationFilter::UnreadChannel => kind == NotificationKind::UnreadChannel,
            NotificationFilter::FriendRequest => kind == NotificationKind::FriendRequest,
            NotificationFilter::System => kind == NotificationKind::System,
        }
    }
}

/// 刷新 token 失败时是否应清登录态：只有明确的 401/403 才算，网络/超时/5xx 保留本地会话。
fn should_logout_on_refresh_error(error: &NetError) -> bool {
    error.is_unauthorized() || error.kind == NetErrorKind::Forbidden
}

/// Gateway 刷新失败后的退避秒数：2/4/8/16/30，之后固定 30 秒。
fn gateway_retry_delay_secs(attempt: u32) -> u64 {
    2u64.saturating_pow(attempt.min(5)).min(30)
}

/// 免打扰时段预设（按本地时间）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DndSchedule {
    Off,
    Night2208,
    Night2307,
    Midnight09,
}

impl DndSchedule {
    pub(crate) const ALL: [DndSchedule; 4] = [
        DndSchedule::Off,
        DndSchedule::Night2208,
        DndSchedule::Night2307,
        DndSchedule::Midnight09,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            DndSchedule::Off => "关闭",
            DndSchedule::Night2208 => "22:00–08:00",
            DndSchedule::Night2307 => "23:00–07:00",
            DndSchedule::Midnight09 => "00:00–09:00",
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            DndSchedule::Off => "off",
            DndSchedule::Night2208 => "22-8",
            DndSchedule::Night2307 => "23-7",
            DndSchedule::Midnight09 => "0-9",
        }
    }

    pub(crate) fn from_key(key: &str) -> Self {
        match key {
            "22-8" => DndSchedule::Night2208,
            "23-7" => DndSchedule::Night2307,
            "0-9" => DndSchedule::Midnight09,
            _ => DndSchedule::Off,
        }
    }

    pub(crate) fn hours(self) -> Option<(u8, u8)> {
        match self {
            DndSchedule::Off => None,
            DndSchedule::Night2208 => Some((22, 8)),
            DndSchedule::Night2307 => Some((23, 7)),
            DndSchedule::Midnight09 => Some((0, 9)),
        }
    }
}

/// 免打扰区间是否命中；start == end 表示全天，跨午夜按两段计算。
pub(crate) fn dnd_active_at(start: u8, end: u8, hour: u32) -> bool {
    let hour = (hour % 24) as u8;
    if start == end {
        true
    } else if start < end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    }
}

/// 在日期与时间都满足时才算免打扰；weekday 0=周一 … 6=周日。
pub(crate) fn dnd_active_on(
    start: u8,
    end: u8,
    hour: u32,
    days: u8,
    weekday: u8,
) -> bool {
    days & (1 << (weekday % 7)) != 0 && dnd_active_at(start, end, hour)
}

fn shift_hour(hour: u8, delta: i16) -> u8 {
    (hour as i16 + delta).rem_euclid(24) as u8
}

/// 本地星期：0=周一 … 6=周日。
pub(crate) fn local_weekday() -> u8 {
    #[cfg(unix)]
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut local: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut local);
        // tm_wday: 0=Sunday；转成周一为 0。
        return ((local.tm_wday + 6) % 7) as u8;
    }
    #[cfg(not(unix))]
    {
        // 1970-01-01 是周四（周一=0 时索引 3）。
        let days = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs() / 86_400)
            .unwrap_or_default();
        ((days + 3) % 7) as u8
    }
}

/// 本地时区当前小时（0–23）；非 Unix 退回 UTC。
pub(crate) fn local_hour() -> u32 {
    #[cfg(unix)]
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut local: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut local);
        return local.tm_hour.clamp(0, 23) as u32;
    }
    #[cfg(not(unix))]
    {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default();
        ((seconds / 3600) % 24) as u32
    }
}

/// 斜杠命令用量统计范围。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandUsageRange {
    All,
    Days7,
    Days30,
}

impl CommandUsageRange {
    pub(crate) const ALL: [CommandUsageRange; 3] = [
        CommandUsageRange::All,
        CommandUsageRange::Days7,
        CommandUsageRange::Days30,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            CommandUsageRange::All => "全部",
            CommandUsageRange::Days7 => "近 7 天",
            CommandUsageRange::Days30 => "近 30 天",
        }
    }

    pub(crate) fn days(self) -> u32 {
        match self {
            CommandUsageRange::All => 0,
            CommandUsageRange::Days7 => 7,
            CommandUsageRange::Days30 => 30,
        }
    }
}

/// 消息请求面板的处理状态筛选。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MessageRequestFilter {
    Pending,
    Accepted,
    Ignored,
}

impl MessageRequestFilter {
    pub(crate) fn label(self) -> &'static str {
        match self {
            MessageRequestFilter::Pending => "待处理",
            MessageRequestFilter::Accepted => "已接受",
            MessageRequestFilter::Ignored => "已忽略",
        }
    }
}

/// 请求状态是否落入某个筛选（供计数与列表共用）。
fn iso_utc_after_minutes(minutes: i64) -> String {
    let total = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
        + minutes * 60;
    let days = total.div_euclid(86_400);
    let seconds = total.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// 当前 UTC 日期对应的「1970-01-01 起的天数」。
pub(crate) fn current_utc_day() -> i64 {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default();
    seconds.div_euclid(86_400)
}

/// 通知的日期分组标题：今天 / 昨天 / M月D日 / YYYY年M月D日；没有时间时归为「最近」。
pub(crate) fn notification_day_label(created_at: &str, today_days: i64) -> String {
    let Some(date) = created_at.get(0..10) else {
        return "最近".into();
    };
    let mut parts = date.split('-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return "最近".into();
    };
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<i64>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return "最近".into();
    };
    let (today_year, today_month, today_day) = civil_from_days(today_days);
    let today = format!("{today_year:04}-{today_month:02}-{today_day:02}");
    if date == today {
        return "今天".into();
    }
    let (yesterday_year, yesterday_month, yesterday_day) = civil_from_days(today_days - 1);
    let yesterday =
        format!("{yesterday_year:04}-{yesterday_month:02}-{yesterday_day:02}");
    if date == yesterday {
        return "昨天".into();
    }
    if year == today_year {
        format!("{month}月{day}日")
    } else {
        format!("{year}年{month}月{day}日")
    }
}

fn event_category_key(category: EventCategory) -> &'static str {
    match category {
        EventCategory::Game => "game",
        EventCategory::Voice => "voice",
        EventCategory::Community => "community",
        EventCategory::Other => "other",
    }
}

fn notify_key(level: NotifyLevel) -> &'static str {
    match level {
        NotifyLevel::Inherit => "inherit",
        NotifyLevel::All => "all",
        NotifyLevel::Mentions => "mentions",
        NotifyLevel::Nothing => "none",
    }
}

fn update_poll(message: &mut Message, data: &serde_json::Value) {
    let Some(poll) = message.poll.as_mut() else {
        return;
    };
    if let Some(closed) = data.get("closed").and_then(|value| value.as_bool()) {
        poll.closed = closed;
    }
    if let Some(options) = data.get("options").and_then(|value| value.as_array()) {
        for option in options {
            let Some(option_id) = option.get("id").and_then(|value| value.as_str()) else {
                continue;
            };
            let Some(local) = poll.options.iter_mut().find(|item| item.id == option_id) else {
                continue;
            };
            let votes = option
                .get("votes")
                .and_then(|value| value.as_u64())
                .unwrap_or_default() as usize;
            let mine = option
                .get("me")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            local.voters = if mine {
                vec!["你".to_string(); votes.max(1)]
            } else {
                vec![String::new(); votes]
            };
        }
    }
}

fn apply_reaction(message: &mut Message, emoji: &str, add: bool, by_me: bool) {
    if add {
        if let Some(reaction) = message.reactions.iter_mut().find(|item| item.emoji == emoji) {
            reaction.count += 1;
            if by_me {
                reaction.mine = true;
            }
            return;
        }
        message.reactions.push(Reaction {
            emoji: Box::leak(emoji.to_string().into_boxed_str()),
            count: 1,
            mine: by_me,
        });
    } else if let Some(reaction) = message.reactions.iter_mut().find(|item| item.emoji == emoji) {
        reaction.count = reaction.count.saturating_sub(1);
        if by_me {
            reaction.mine = false;
        }
        if reaction.count == 0 {
            message.reactions.retain(|item| item.emoji != emoji);
        }
    }
}

fn state_matches_filter(state: MessageRequestState, filter: MessageRequestFilter) -> bool {
    match filter {
        MessageRequestFilter::Pending => state == MessageRequestState::Pending,
        MessageRequestFilter::Accepted => state == MessageRequestState::Accepted,
        MessageRequestFilter::Ignored => state == MessageRequestState::Ignored,
    }
}

/// 私信通话类型：语音或视频（视频默认开摄像头，语音默认关）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallMode {
    Voice,
    Video,
}

impl CallMode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            CallMode::Voice => "语音通话",
            CallMode::Video => "视频通话",
        }
    }
}

/// 一条进行中的私信通话。跨会话/视图保持，直到挂断或改为连接服务器语音。
#[derive(Clone)]
pub(crate) struct DmCall {
    pub(crate) friend: String,
    pub(crate) color: u32,
    pub(crate) online: bool,
    pub(crate) mode: CallMode,
    /// false 表示仍在呼叫，true 表示已接通。
    pub(crate) connected: bool,
    /// true = 收到对方来电（显示接听/拒绝）。
    pub(crate) incoming: bool,
    pub(crate) mic_on: bool,
    pub(crate) camera_on: bool,
    pub(crate) screen_sharing: bool,
    pub(crate) call_id: Option<String>,
}

/// 频道操作菜单的锚点：鼠标右键位置或标题栏铃铛入口。
#[derive(Clone, Copy)]
pub(crate) enum MenuAnchor {
    /// 窗口坐标（像素），用于右键菜单跟随光标。
    Point(f32, f32),
    /// 聊天标题栏右上角，菜单贴右边缘向下展开。
    Header,
}

/// 频道操作菜单的两页：操作项与通知设置。翻页复用同一个菜单卡片与遮罩，
/// 这样 Esc / 点外部 / 切频道等既有收口逻辑无需额外状态即可同时关掉两页。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChannelMenuPage {
    Actions,
    Notify,
}

/// 频道操作菜单状态：目标频道名 + 展开锚点 + 当前页。
#[derive(Clone)]
pub(crate) struct ChannelMenuState {
    pub(crate) name: String,
    pub(crate) anchor: MenuAnchor,
    pub(crate) page: ChannelMenuPage,
}

/// 成员上下文菜单状态：目标成员名 + 光标锚点。
#[derive(Clone)]
pub(crate) struct MemberMenuState {
    pub(crate) name: &'static str,
    pub(crate) anchor: MenuAnchor,
}

/// 分类操作菜单状态：目标分类名 + 展开锚点。
#[derive(Clone)]
pub(crate) struct CategoryMenuState {
    pub(crate) name: String,
    pub(crate) anchor: MenuAnchor,
}

/// 好友分组操作菜单状态：目标分组名 + 展开锚点。
#[derive(Clone)]
pub(crate) struct FriendGroupMenuState {
    pub(crate) name: String,
    pub(crate) anchor: MenuAnchor,
}

/// 「移动到分组」菜单状态：目标好友名 + 展开锚点。
#[derive(Clone)]
pub(crate) struct FriendGroupPickerState {
    pub(crate) friend: String,
    pub(crate) anchor: MenuAnchor,
}

/// 用户设置页左侧分类。仅作为选择状态，展示与文案在 ui/settings 中映射。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    Account,
    Privacy,
    Appearance,
    VoiceVideo,
    Notifications,
    TextImage,
    Keybinds,
    Language,
    Data,
    Support,
    Developer,
    AppReview,
    ServerReview,
    OpsDashboard,
}

/// 外观主题选项。浅色会真正切换色板；「跟随系统」在 Demo 里等同深色（不读系统外观）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThemeChoice {
    Dark,
    Light,
    System,
}

impl ThemeChoice {
    /// 持久化用的稳定键（不要用展示文案，避免改文案破坏旧快照）。
    pub(crate) fn key(self) -> &'static str {
        match self {
            ThemeChoice::Dark => "dark",
            ThemeChoice::Light => "light",
            ThemeChoice::System => "system",
        }
    }

    /// 从快照键还原；未知值退回深色。
    pub(crate) fn from_key(key: &str) -> Self {
        match key {
            "light" => ThemeChoice::Light,
            "system" => ThemeChoice::System,
            _ => ThemeChoice::Dark,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            ThemeChoice::Dark => "深色",
            ThemeChoice::Light => "浅色",
            ThemeChoice::System => "跟随系统",
        }
    }
}

/// 服务器设置页左侧分类。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ServerSettingsSection {
    Overview,
    Roles,
    Permissions,
    AutoMod,
    Reports,
    Appeals,
    Retention,
    Emoji,
    Soundboard,
    Invites,
    Members,
    Commands,
    Integrations,
    EventSubs,
    Audit,
    Boost,
}

/// 成员管理页的角色筛选：全部 / 某个角色 / 无角色。
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum MemberFilter {
    All,
    Role(String),
    NoRole,
}

/// 审核日志最多保留的条数：超出后丢最旧的，避免快照无限膨胀。
pub(crate) const AUDIT_LIMIT: usize = 200;

/// 新建角色时轮换使用的颜色（与种子角色的取色一致）。
pub(crate) const ROLE_COLORS: [u32; 6] = [0xf23f43, 0x57f287, 0x00a8fc, 0xfaa61c, 0xeb459e, 0x5865f2];

/// 搜索中心的范围筛选。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SearchScope {
    /// 只在当前服务器内搜。
    CurrentServer,
    /// 跨所有服务器搜。
    AllServers,
    /// 只在私信里搜。
    Dm,
    /// 服务器 + 私信全搜。
    Everything,
}

/// 应用状态：只保存数据与交互状态，具体渲染交给 ui 模块。
pub struct DiscordApp {
    pub(crate) view_mode: ViewMode,
    pub(crate) servers: Vec<Server>,
    pub(crate) active_server: usize,
    pub(crate) active_channel: String,
    pub(crate) messages: HashMap<String, Vec<Message>>,
    /// 各会话最后已读消息 id（频道来自 channel-state，私信来自 DM_READ 事件），
    /// 用于精确放置未读分隔线。
    pub(crate) last_read_ids: HashMap<String, String>,
    /// 各会话上次浏览到的消息 id，切回时恢复位置。
    pub(crate) scroll_memory: HashMap<String, String>,
    /// 收件箱静音的来源（`channel:服务器:频道` / `dm:好友` / `friends`）。
    pub(crate) muted_notification_targets: Vec<String>,
    pub(crate) members: Vec<Member>,

    pub(crate) friends: Vec<Friend>,
    pub(crate) dm_conversations: Vec<DmConversation>,
    pub(crate) dm_messages: HashMap<String, Vec<Message>>,
    pub(crate) active_dm: Option<String>,

    pub(crate) composer: Entity<InputState>,
    pub(crate) search: Entity<InputState>,
    pub(crate) search_query: String,
    /// 收件箱搜索输入与过滤词。
    pub(crate) inbox_search: Entity<InputState>,
    pub(crate) inbox_query: String,
    /// 私信侧栏搜索会话/好友的输入与过滤词。
    pub(crate) dm_search: Entity<InputState>,
    pub(crate) dm_query: String,
    /// 聊天消息虚拟列表状态。
    pub(crate) chat_list: gpui_kit::ListState,
    pub(crate) chat_list_track: RefCell<ChatListTrack>,
    /// 列表顶部当前可见的消息下标（滚动位置记忆用）。
    pub(crate) last_chat_scroll_item: usize,
    /// 等列表条数同步后再定位到某条消息（打开会话/搜索跳转）。
    pub(crate) pending_chat_reveal: RefCell<Option<usize>>,
    pub(crate) collapsed: Vec<String>,
    /// 成员栏已折叠的角色分组 key。
    pub(crate) collapsed_roles: Vec<String>,

    pub(crate) show_members: bool,
    /// 收件箱面板显隐与已读通知的 title 集合（纯 Demo，不持久化）。
    pub(crate) show_inbox: bool,
    pub(crate) read_notifications: Vec<String>,
    /// 当前收件箱筛选。
    pub(crate) inbox_filter: NotificationFilter,
    /// 收件箱的服务器筛选：Some(服务器下标) 只显示该服务器的频道通知。
    pub(crate) inbox_server_filter: Option<usize>,
    /// 「清除已读」移除的通知 key，仅本次会话生效。
    pub(crate) cleared_notifications: Vec<String>,
    pub(crate) mic_on: bool,
    pub(crate) push_to_talk: bool,
    pub(crate) ptt_active: bool,
    pub(crate) noise_suppression: bool,
    /// 回声消除与自动增益；与噪音抑制一起下发给语音引擎。
    pub(crate) echo_cancellation: bool,
    pub(crate) auto_gain_control: bool,
    pub(crate) headphones_on: bool,
    pub(crate) notifications_on: bool,

    pub(crate) emoji_picker_open: bool,
    /// Some(index) 表示给当前会话第 index 条消息加回应，None 表示插入输入框草稿。
    pub(crate) emoji_target: Option<usize>,
    /// 回复草稿：被回复作者 + 原消息摘要（发出后写入新消息的 reply_to）。
    pub(crate) reply_to: Option<ReplyRef>,
    /// 点击回复引用后高亮的原消息下标（切会话即清除）。
    pub(crate) reply_highlight: Option<usize>,
    /// @提及自动补全：当前正在输入的 @前缀 与匹配到的候选（基础名）。
    pub(crate) mention_prefix: Option<String>,
    /// 自定义表情自动补全：当前 `:前缀` 与候选名称。
    pub(crate) emoji_prefix: Option<String>,
    pub(crate) emoji_candidates: Vec<String>,
    pub(crate) mention_candidates: Vec<&'static str>,

    pub(crate) profile_target: Option<&'static str>,
    pub(crate) menu_message: Option<usize>,
    /// 消息菜单的光标锚点：Some 表示根级浮层（右键），None 表示挂在消息行内（省略号入口）。
    pub(crate) menu_message_point: Option<(f32, f32)>,
    pub(crate) show_pins: bool,

    // 服务器日程：活动表（含归属服务器）+ 面板显隐 + 状态筛选 + 选中项 + 操作提示。
    pub(crate) events: Vec<ServerEvent>,
    pub(crate) show_events: bool,
    pub(crate) event_filter: EventFilter,
    pub(crate) selected_event: Option<String>,
    pub(crate) event_notice: Option<String>,
    // 创建活动草稿：标题/描述输入 + 落地频道/分类 + 开始偏移/时长/是否显示表单。
    pub(crate) show_event_create: bool,
    pub(crate) event_title_edit: Entity<InputState>,
    pub(crate) event_desc_edit: Entity<InputState>,
    pub(crate) event_channel: String,
    pub(crate) event_category: EventCategory,
    pub(crate) event_starts_in: i32,
    pub(crate) event_duration: u32,

    // 私信消息请求：请求表 + 面板显隐 + 状态筛选 + 操作提示。
    pub(crate) message_requests: Vec<MessageRequest>,
    /// 群组私信：列表、消息、当前群、加载标记与创建弹层。
    pub(crate) group_dms: Vec<crate::net::dto::GroupDmDto>,
    pub(crate) group_messages: HashMap<String, Vec<Message>>,
    pub(crate) active_group: Option<String>,
    pub(crate) loaded_groups: Vec<String>,
    pub(crate) group_has_more: HashMap<String, bool>,
    pub(crate) show_group_create: bool,
    pub(crate) group_name_input: Entity<InputState>,
    pub(crate) group_selected_ids: Vec<String>,
    pub(crate) group_notice: Option<String>,
    pub(crate) pending_group_open: Option<String>,
    pub(crate) show_appeal: bool,
    pub(crate) appeal_server_id: String,
    pub(crate) appeal_server_name: String,
    pub(crate) appeal_reason_input: Entity<InputState>,
    pub(crate) appeal_notice: Option<String>,
    pub(crate) server_appeals: Vec<crate::net::dto::AppealDto>,
    pub(crate) server_appeals_notice: Option<String>,
    pub(crate) show_group_info: bool,
    pub(crate) group_rename_input: Entity<InputState>,
    pub(crate) group_announcement_input: Entity<InputState>,
    pub(crate) group_role_input: Entity<InputState>,
    pub(crate) group_info_notice: Option<String>,
    pub(crate) group_call: Option<crate::net::dto::GroupCallDto>,
    pub(crate) group_call_connected: bool,
    /// 其他群发起的来电邀请（浮层 + 铃声）。
    pub(crate) group_call_page: usize,
    pub(crate) slowmode_until: HashMap<String, std::time::Instant>,
    /// 消息提醒浮层：(kind, message_id, 摘要, x, y)。
    pub(crate) reminder_target: Option<(String, String, String, f32, f32)>,
    pub(crate) reminder_items: Vec<crate::net::dto::ReminderDto>,
    pub(crate) group_invite_seconds: u32,
    pub(crate) group_call_invite: Option<crate::net::dto::GroupCallDto>,
    pub(crate) group_invite_ring: Option<crate::ui::sound::CallRing>,

    pub(crate) show_message_requests: bool,
    pub(crate) message_request_filter: MessageRequestFilter,
    pub(crate) message_request_notice: Option<String>,

    // 论坛频道：帖子表 + 当前打开的帖子 + 搜索/排序 + 发帖/回帖草稿。
    pub(crate) forum_posts: Vec<ForumPost>,
    pub(crate) forum_open: Option<String>,
    pub(crate) forum_sort: ForumSort,
    pub(crate) forum_query: String,
    pub(crate) forum_search: Entity<InputState>,
    pub(crate) show_forum_composer: bool,
    pub(crate) forum_title_edit: Entity<InputState>,
    pub(crate) forum_body_edit: Entity<InputState>,
    pub(crate) forum_tag_edit: Entity<InputState>,
    pub(crate) forum_tags_draft: Vec<String>,
    pub(crate) forum_reply_edit: Entity<InputState>,
    pub(crate) forum_notice: Option<String>,

    // 消息书签：跨频道 / 私信的统一收藏表 + 右侧面板 + 搜索 + 操作提示。
    pub(crate) bookmarks: Vec<Bookmark>,
    pub(crate) show_bookmarks: bool,
    pub(crate) bookmark_query: String,
    pub(crate) bookmark_search: Entity<InputState>,
    pub(crate) bookmark_notice: Option<String>,

    // 服务器欢迎屏幕：配置表 + 当前展示的服务器 + 规则勾选 + 推荐频道多选 + 已完成的服务器。
    pub(crate) welcome_screens: Vec<ServerWelcome>,
    pub(crate) welcome_target: Option<String>,
    pub(crate) welcome_rule_agreed: bool,
    pub(crate) welcome_selected: Vec<String>,
    pub(crate) welcome_joined: Vec<String>,

    // 服务器加成：每台服务器一条记录（没人加成时按 0 次合成），提示条只显示最近一次操作结果。
    pub(crate) boosts: Vec<ServerBoost>,
    pub(crate) boost_notice: Option<String>,

    /// 当前语音连接：(服务器索引, 频道名)；跨会话保持，符合 Discord 行为。
    pub(crate) voice_channel: Option<(usize, String)>,

    pub(crate) my_status: UserStatus,
    pub(crate) show_status_menu: bool,

    // 在线会话：网络句柄、启动阶段、登录表单与首屏同步结果。
    pub(crate) auth_status: AuthStatus,
    pub(crate) login_mode: LoginMode,
    pub(crate) login_email: Entity<InputState>,
    pub(crate) login_password: Entity<InputState>,
    pub(crate) login_username: Entity<InputState>,
    pub(crate) login_reset_token: Entity<InputState>,
    pub(crate) login_new_password: Entity<InputState>,
    pub(crate) login_notice: Option<String>,
    pub(crate) email_token_input: Entity<InputState>,
    pub(crate) email_verify_notice: Option<String>,
    pub(crate) email_verified: bool,
    pub(crate) support_subject: Entity<InputState>,
    pub(crate) support_body: Entity<InputState>,
    pub(crate) support_category: String,
    pub(crate) support_notice: Option<String>,
    pub(crate) support_tickets: Vec<crate::net::dto::SupportTicketDto>,
    pub(crate) service_status: Option<crate::net::dto::ServiceStatusDto>,
    pub(crate) service_sla: Option<crate::net::dto::SlaDto>,
    pub(crate) sla_days: u32,
    pub(crate) sla_notice: Option<String>,
    pub(crate) release_info: Option<crate::net::dto::ReleaseInfoDto>,
    pub(crate) update_notice: Option<String>,
    pub(crate) update_downloading: bool,
    pub(crate) update_checking: bool,
    pub(crate) login_remember: bool,
    pub(crate) login_busy: bool,
    pub(crate) login_error: Option<String>,
    pub(crate) boot_message: String,
    pub(crate) net: Option<Arc<NetClient>>,
    pub(crate) remote: RemoteIndex,
    pub(crate) members_by_server: HashMap<String, Vec<Member>>,
    pub(crate) roles_by_server: HashMap<String, Vec<Role>>,
    pub(crate) permissions_by_server: HashMap<String, Vec<PermissionGrant>>,
    pub(crate) gateway: Option<WsClient>,
    pub(crate) gateway_tx: async_channel::Sender<NetEvent>,
    pub(crate) gateway_connected: bool,
    /// Gateway 刷新失败后的退避重试状态。
    pub(crate) gateway_retry_attempt: u32,
    pub(crate) gateway_retry_scheduled: bool,
    pub(crate) last_event_id: Option<String>,
    pub(crate) loaded_channels: std::collections::HashSet<String>,
    pub(crate) typing_until: Option<std::time::Instant>,
    pub(crate) typing_name: Option<String>,
    pub(crate) last_typing_sent: Option<std::time::Instant>,
    pub(crate) structure_refreshing: bool,
    pub(crate) pending_server_id: Option<String>,
    pub(crate) pending_channel: Option<String>,
    pub(crate) pending_forum_post: Option<String>,
    pub(crate) backend_notifications: Vec<Notification>,
    /// 服务端是否还有更早的通知可以继续加载。
    pub(crate) notification_has_more: bool,
    pub(crate) notification_loading_more: bool,
    pub(crate) automod_by_server: HashMap<String, Vec<AutoModRule>>,
    pub(crate) discovery_by_server: HashMap<String, (String, String)>,
    pub(crate) preview_channel_by_server: HashMap<String, Option<String>>,
    pub(crate) server_review_queue: Vec<crate::net::dto::ServerReviewDto>,
    pub(crate) server_review_note: Entity<InputState>,
    pub(crate) server_review_notice: Option<String>,
    pub(crate) ops_overview: Option<crate::net::dto::AdminOverviewDto>,
    pub(crate) ops_days: u32,
    pub(crate) ops_notice: Option<String>,
    pub(crate) audit_by_server: HashMap<String, Vec<AuditEntry>>,
    pub(crate) has_more_messages: HashMap<String, bool>,
    /// 私信是否还有更早历史（好友名 → has_more）。
    pub(crate) dm_has_more: HashMap<String, bool>,
    pub(crate) loading_older: bool,
    pub(crate) loaded_dms: std::collections::HashSet<String>,

    // 当前用户资料：账户页可编辑，底部用户栏与设置页预览共用。
    pub(crate) me: MyProfile,
    pub(crate) account_name_input: Entity<InputState>,
    pub(crate) account_username_input: Entity<InputState>,
    pub(crate) account_email_input: Entity<InputState>,
    pub(crate) account_bio_input: Entity<InputState>,
    pub(crate) account_status_input: Entity<InputState>,
    /// 删除账号确认：密码输入、弹层显隐与结果提示。
    pub(crate) delete_password_input: Entity<InputState>,
    pub(crate) show_delete_account: bool,
    pub(crate) privacy_notice: Option<String>,
    /// 举报消息弹层：目标、输入与提示。
    pub(crate) show_report_message: bool,
    pub(crate) report_message_id: String,
    pub(crate) report_server_id: Option<String>,
    pub(crate) report_reason_input: Entity<InputState>,
    pub(crate) report_detail_input: Entity<InputState>,
    pub(crate) report_notice: Option<String>,
    /// 服务器举报队列与筛选。
    pub(crate) server_reports: Vec<crate::net::dto::ReportDto>,
    pub(crate) reports_filter: String,
    pub(crate) reports_notice: Option<String>,
    /// 数据保留与法务持有。
    pub(crate) retention_message_days: u32,
    pub(crate) retention_attachment_days: u32,
    pub(crate) retention_audit_days: u32,
    pub(crate) retention_notice: Option<String>,
    pub(crate) legal_holds: Vec<crate::net::dto::LegalHoldDto>,
    pub(crate) hold_kind: String,
    pub(crate) hold_target_input: Entity<InputState>,
    pub(crate) hold_note_input: Entity<InputState>,
    /// 账户页的保存结果提示（打开设置 / 再次保存时刷新）。
    pub(crate) account_notice: Option<&'static str>,
    /// 正在编辑的消息索引；编辑输入复用独立 InputState。
    pub(crate) editing_message: Option<usize>,
    pub(crate) editor: Entity<InputState>,

    // 用户设置页：覆盖主界面的独立视图。
    pub(crate) show_settings: bool,
    pub(crate) settings_section: SettingsSection,
    pub(crate) theme_choice: ThemeChoice,
    pub(crate) language: crate::i18n::Language,
    pub(crate) compact_messages: bool,
    pub(crate) show_timestamps: bool,
    pub(crate) notification_sound: bool,
    /// 是否在 macOS 通知中心弹出系统通知。
    pub(crate) desktop_notifications: bool,
    pub(crate) mention_pings: bool,
    /// 免打扰时段（只抑制消息提示音）。
    pub(crate) dnd_enabled: bool,
    pub(crate) dnd_start_hour: u8,
    pub(crate) dnd_end_hour: u8,
    /// 生效星期（bit0=周一 … bit6=周日），默认每天。
    pub(crate) dnd_days: u8,
    pub(crate) show_emoji: bool,
    pub(crate) input_volume: u8,
    pub(crate) output_volume: u8,

    // 新建服务器 / 频道弹层：输入草稿 + 弹层显隐。
    pub(crate) show_create_server: bool,
    pub(crate) show_create_channel: bool,
    /// 新建服务器时选中的模板 key（None = 从零开始）。
    pub(crate) create_template: Option<String>,
    pub(crate) server_name_input: Entity<InputState>,
    pub(crate) channel_name_input: Entity<InputState>,
    pub(crate) create_channel_kind: String,

    // 好友页：标签 + 请求 + 屏蔽列表 + 添加好友输入。
    pub(crate) friend_tab: FriendTab,
    pub(crate) friend_requests: Vec<FriendRequest>,
    pub(crate) friend_notice: Option<String>,
    pub(crate) blocked_users: Vec<String>,
    pub(crate) add_friend_input: Entity<InputState>,

    // 好友分组：分组顺序 + 折叠列表 + 分组菜单 / 移动菜单 / 新建重命名弹层。
    pub(crate) friend_groups: Vec<String>,
    pub(crate) collapsed_groups: Vec<String>,
    pub(crate) friend_group_menu: Option<FriendGroupMenuState>,
    pub(crate) friend_group_picker: Option<FriendGroupPickerState>,
    pub(crate) show_create_group: bool,
    pub(crate) show_rename_group: bool,
    /// 重命名前的分组名，用于定位分组并在改名后迁移折叠状态。
    pub(crate) rename_group_source: String,
    pub(crate) group_input: Entity<InputState>,

    // 频道操作菜单（右键 / 标题栏铃铛）与频道主题编辑弹层。
    pub(crate) channel_menu: Option<ChannelMenuState>,
    pub(crate) show_channel_perms: bool,
    pub(crate) channel_perm_channel: String,
    pub(crate) channel_perm_channel_id: String,
    pub(crate) channel_perm_role: Option<String>,
    pub(crate) channel_perm_states: HashMap<(String, String), PermissionState>,
    pub(crate) channel_perm_notice: Option<String>,
    pub(crate) channel_perm_preview: Option<crate::net::dto::OverridePreviewDto>,
    pub(crate) channel_perm_previewing: bool,
    pub(crate) channel_perm_batch_open: bool,
    pub(crate) channel_perm_batch_selected: Vec<String>,
    pub(crate) show_member_perms: bool,
    pub(crate) member_perm_name: String,
    pub(crate) member_perm_data: Option<crate::net::dto::MemberPermissionsDto>,
    pub(crate) member_perm_notice: Option<String>,
    pub(crate) show_edit_topic: bool,
    pub(crate) edit_topic_target: String,
    pub(crate) topic_input: Entity<InputState>,

    // 服务器下拉菜单（邀请 / 通知 / 静音 / 标记已读 / 创建频道 / 离开）与邀请弹层。
    pub(crate) show_server_menu: bool,
    /// 服务器菜单是否翻到「通知设置」页；每次打开菜单都会复位成操作页。
    pub(crate) server_notify_page: bool,
    pub(crate) show_invite: bool,
    pub(crate) invite_input: Entity<InputState>,

    // 分类操作菜单（右键分类标题）、分类重命名与新建分类弹层。
    pub(crate) category_menu: Option<CategoryMenuState>,
    pub(crate) show_rename_category: bool,
    pub(crate) show_create_category: bool,
    /// 重命名前的分类名，用于定位分类并在改名后迁移折叠状态。
    pub(crate) rename_category_source: String,
    pub(crate) category_input: Entity<InputState>,
    /// 新建频道的目标分类；None 表示落到第一个分类。
    pub(crate) create_channel_category: Option<String>,

    // 附件：待发送草稿 + 附件选择弹层显隐 + 真实上传状态。
    pub(crate) attachment_drafts: Vec<Attachment>,
    pub(crate) show_attachment_picker: bool,
    pub(crate) pending_uploads: Vec<PendingUpload>,
    pub(crate) upload_error: Option<String>,
    /// 发送失败待重试的附件：nonce → 待上传文件列表。
    pub(crate) failed_uploads: HashMap<String, Vec<PendingUpload>>,
    /// 收到但还不认识 dm_id 的私信消息（DM_CREATE 刷新前到达），刷新后补入。
    pending_dm_messages: Vec<(String, crate::net::dto::DmMessageDto)>,
    /// 正在上传的附件进度与取消标记。
    pub(crate) upload_jobs: Vec<UploadJob>,
    pub(crate) upload_ticker: bool,
    /// 系统通知点击后写入的深链目标，下一帧处理。
    jump_request: Option<String>,
    /// 通知点击辅助脚本、terminal-notifier 路径。
    jump_helper: Option<std::path::PathBuf>,
    jump_dir: Option<std::path::PathBuf>,
    notifier: Option<std::path::PathBuf>,

    // 贴纸弹层：全部贴纸 + 包顺序 + 当前包 + 显隐。
    pub(crate) stickers: Vec<Sticker>,
    pub(crate) sticker_packs: Vec<&'static str>,
    pub(crate) sticker_pack: &'static str,
    pub(crate) show_sticker_picker: bool,

    // GIF 弹层：全部 GIF + 分类顺序 + 当前分类 + 搜索词 + 显隐。
    pub(crate) gifs: Vec<Gif>,
    pub(crate) gif_categories: Vec<&'static str>,
    pub(crate) gif_category: &'static str,
    pub(crate) gif_query: String,
    pub(crate) show_gif_picker: bool,
    pub(crate) gif_search: Entity<InputState>,

    // 投票创建弹层：问题 / 新选项输入 + 已添加选项草稿 + 是否多选 + 显隐。
    // 已发起的投票挂在 Message.poll 上，随消息快照持久化；这里只存"正在编辑"的草稿。
    pub(crate) show_poll_composer: bool,
    pub(crate) show_schedule: bool,
    pub(crate) schedule_pending: Vec<crate::net::dto::ScheduledMessageDto>,
    pub(crate) schedule_notice: Option<String>,
    pub(crate) schedule_loading: bool,
    pub(crate) schedule_backup: Option<String>,
    pub(crate) schedule_custom_input: Entity<InputState>,
    pub(crate) poll_question_edit: Entity<InputState>,
    pub(crate) poll_option_edit: Entity<InputState>,
    pub(crate) poll_options_draft: Vec<String>,
    pub(crate) poll_multiple: bool,

    // 服务器设置页：整屏覆盖主界面，与用户设置页互斥。
    pub(crate) show_server_settings: bool,
    pub(crate) server_settings_section: ServerSettingsSection,
    pub(crate) server_name_edit: Entity<InputState>,
    pub(crate) server_desc_edit: Entity<InputState>,
    /// 服务器设置「斜杠命令」：名称/回复输入与操作提示。
    pub(crate) command_name_edit: Entity<InputState>,
    pub(crate) command_response_edit: Entity<InputState>,
    pub(crate) commands_notice: Option<String>,
    /// 服务器设置「机器人 / Webhook」：缓存、输入、新建后的一次性凭证与提示。
    pub(crate) bots_by_server: HashMap<String, Vec<crate::net::dto::BotDto>>,
    pub(crate) webhooks_by_server: HashMap<String, Vec<crate::net::dto::WebhookDto>>,
    pub(crate) bot_name_edit: Entity<InputState>,
    pub(crate) webhook_name_edit: Entity<InputState>,
    pub(crate) webhook_channel: Option<String>,
    pub(crate) bot_secret: Option<(String, String)>,
    pub(crate) webhook_secret: Option<(String, String)>,
    pub(crate) integrations_notice: Option<String>,
    pub(crate) event_subscriptions: Vec<crate::net::dto::EventSubscriptionDto>,
    pub(crate) eventsub_url_input: Entity<InputState>,
    pub(crate) eventsub_secret_input: Entity<InputState>,
    pub(crate) eventsub_notice: Option<String>,
    /// 用户设置「开发者」：我的应用、送审与一次性 client_secret。
    pub(crate) developer_apps: Vec<crate::net::dto::BotAppDto>,
    pub(crate) dev_app_name_input: Entity<InputState>,
    pub(crate) dev_app_description_input: Entity<InputState>,
    pub(crate) dev_app_website_input: Entity<InputState>,
    pub(crate) dev_app_category: String,
    pub(crate) dev_app_permissions: Vec<String>,
    pub(crate) dev_app_notice: Option<String>,
    pub(crate) dev_app_secret: Option<(String, String)>,
    pub(crate) dev_analytics: Option<crate::net::dto::BotAppAnalyticsDto>,
    pub(crate) dev_analytics_app: Option<String>,
    pub(crate) dev_analytics_days: u32,
    pub(crate) dev_analytics_notice: Option<String>,
    /// 用户设置「应用审核」：平台管理员待审队列。
    pub(crate) app_review_queue: Vec<crate::net::dto::BotAppDto>,
    pub(crate) app_review_note: Entity<InputState>,
    pub(crate) app_review_notice: Option<String>,
    /// 服务器自定义表情（Demo：可移除与恢复，不做上传）。
    pub(crate) server_emojis: Vec<&'static str>,
    pub(crate) removed_server_emojis: Vec<&'static str>,
    /// 在线服务器自定义表情与已解码图片缓存。
    pub(crate) server_emoji_cache: HashMap<String, Vec<crate::net::dto::ServerEmojiDto>>,
    pub(crate) emoji_images: BoundedCache<std::sync::Arc<gpui_kit::RenderImage>>,
    /// 正在下载的图片 URL，避免每帧重复发起请求。
    image_loading: RefCell<std::collections::HashSet<String>>,
    pub(crate) emoji_notice: Option<String>,
    /// 贴纸 / GIF 目录是否已从服务端加载。
    pub(crate) catalog_loaded: bool,
    // 角色管理：角色表（顺序即展示顺序）+ 选中的角色 + 名称输入 + 保存提示。
    pub(crate) roles: Vec<Role>,
    pub(crate) selected_role: Option<String>,
    pub(crate) role_name_edit: Entity<InputState>,
    pub(crate) role_icon_edit: Entity<InputState>,
    pub(crate) role_notice: Option<&'static str>,

    // 权限管理：角色 × 权限的三态设置（只存非默认项）+ 操作提示。
    pub(crate) role_permissions: Vec<PermissionGrant>,
    pub(crate) permission_notice: Option<&'static str>,

    // 自动审核：规则表 + 选中规则 + 新建名/关键词输入 + 拦截提示。
    pub(crate) automod_rules: Vec<AutoModRule>,
    pub(crate) selected_automod: Option<String>,
    pub(crate) automod_name_edit: Entity<InputState>,
    pub(crate) automod_keyword_edit: Entity<InputState>,
    pub(crate) automod_domains_edit: Entity<InputState>,
    pub(crate) automod_limit_edit: Entity<InputState>,
    pub(crate) automod_window_edit: Entity<InputState>,
    pub(crate) automod_schedule_from_edit: Entity<InputState>,
    pub(crate) automod_schedule_until_edit: Entity<InputState>,
    pub(crate) automod_daily_from_edit: Entity<InputState>,
    pub(crate) automod_daily_until_edit: Entity<InputState>,
    pub(crate) automod_holidays: Vec<crate::net::dto::AutoModHolidayDto>,
    pub(crate) automod_holiday_date_edit: Entity<InputState>,
    pub(crate) automod_holiday_name_edit: Entity<InputState>,
    pub(crate) oncall_user_id: Option<String>,
    pub(crate) oncall_user_name: String,
    pub(crate) oncall_note: String,
    pub(crate) oncall_note_edit: Entity<InputState>,
    pub(crate) oncall_shifts: Vec<crate::net::dto::OncallShiftDto>,
    pub(crate) oncall_calendar: Option<crate::net::dto::OncallCalendarDto>,
    pub(crate) oncall_history: Vec<crate::net::dto::OncallShiftDto>,
    pub(crate) oncall_history_has_more: bool,
    pub(crate) oncall_history_offset: u32,
    pub(crate) oncall_history_user: Option<String>,
    pub(crate) oncall_stats: Option<crate::net::dto::OncallStatsDto>,
    pub(crate) oncall_trend: Option<crate::net::dto::OncallTrendDto>,
    pub(crate) oncall_health: Option<crate::net::dto::OncallHealthDto>,
    pub(crate) oncall_stats_days: u32,
    pub(crate) oncall_view: String,
    pub(crate) oncall_source: String,
    pub(crate) oncall_shift_start_edit: Entity<InputState>,
    pub(crate) oncall_shift_end_edit: Entity<InputState>,
    pub(crate) automod_admin_notice: Option<String>,
    pub(crate) automod_notice: Option<String>,
    /// 语音状态提示（连接/重连/参与者变化），显示在语音状态条。
    pub(crate) voice_notice: Option<String>,

    // 邀请管理：全部邀请 + 新建表单（频道 / 有效期 / 次数上限）+ 最近复制的邀请码。
    pub(crate) invites: Vec<Invite>,
    pub(crate) invite_channel: String,
    pub(crate) invite_expiry: InviteExpiry,
    /// 新建邀请的次数上限；0 表示不限。
    pub(crate) invite_max_uses: u32,
    pub(crate) invite_copied_code: Option<String>,

    // 成员管理：搜索框 + 角色筛选 + 昵称弹层（目标成员 + 输入框）+ 封禁列表。
    pub(crate) bans: Vec<BannedUser>,
    pub(crate) member_search: Entity<InputState>,
    pub(crate) member_filter: MemberFilter,
    pub(crate) show_member_nick: bool,
    pub(crate) member_nick_target: String,
    pub(crate) member_nick_input: Entity<InputState>,

    // 审核日志：按 seq 升序的条目 + 当前筛选类别（None = 全部）。
    pub(crate) audit: Vec<AuditEntry>,
    pub(crate) audit_filter: Option<AuditKind>,
    pub(crate) audit_export_notice: Option<String>,
    pub(crate) permission_changes: Vec<crate::net::dto::PermissionChangeDto>,
    pub(crate) permission_change_notice: Option<String>,
    pub(crate) permission_template_notice: Option<String>,
    pub(crate) permission_templates: Vec<crate::net::dto::PermissionTemplateSummaryDto>,
    pub(crate) permission_template_name_edit: Entity<InputState>,
    pub(crate) permission_template_diff: Option<crate::net::dto::PermissionTemplateDiffDto>,

    // 语音房间面板：连接语音时展示参与者与本地设备状态。
    pub(crate) show_voice_room: bool,
    pub(crate) voice_participants: Vec<VoiceParticipant>,
    /// 真实语音房间（服务端下发），None 表示只在本地面板状态。
    pub(crate) voice_room: Option<String>,
    pub(crate) voice_channel_id: Option<String>,
    /// 自动加入语音频道（仅 e2e/调试：DISCORD_VOICE_AUTOJOIN=<channel_id>）。
    pub(crate) voice_autojoin_done: bool,
    /// join 请求在途：避免 READY 重连校准与首次加入并发重复 join。
    pub(crate) voice_joining: bool,
    pub(crate) voice_can_moderate: bool,
    pub(crate) soundboard_sounds: Vec<crate::net::dto::SoundboardSoundDto>,
    pub(crate) soundboard_open: bool,
    pub(crate) soundboard_notice: Option<String>,
    pub(crate) voice_recorder: Option<crate::voice::record::Recorder>,
    pub(crate) stage_data: Option<crate::net::dto::StageDto>,
    pub(crate) stage_notice: Option<String>,
    pub(crate) stage_my_role: Option<String>,
    pub(crate) voice_preview: Option<VoiceDraft>,
    pub(crate) voice_upload: Option<VoiceUploadState>,
    pub(crate) voice_playback: Option<VoicePlaybackState>,
    pub(crate) voice_playlist: Vec<VoicePlaylistItem>,
    pub(crate) voice_manager_open: bool,
    pub(crate) voice_manager_selected: std::collections::HashSet<String>,
    pub(crate) voice_transcribing: Vec<String>,
    pub(crate) translating: Vec<String>,
    pub(crate) voice_keyboard_target: Option<String>,
    /// 下一次播放语音使用的速度（0.5×–2×）。
    pub(crate) voice_playback_rate: f32,
    pub(crate) voice_record_started: Option<std::time::Instant>,
    pub(crate) voice_record_seconds: u32,
    pub(crate) voice_record_levels: Vec<u8>,
    pub(crate) voice_transcript_target: Option<String>,
    pub(crate) voice_tag_target: Option<String>,
    pub(crate) voice_transcript_input: Entity<InputState>,
    pub(crate) bot_apps: Vec<crate::net::dto::BotAppDto>,
    pub(crate) bot_app_search: Entity<InputState>,
    pub(crate) bot_app_category: String,
    pub(crate) installed_bot_apps: std::collections::HashSet<String>,
    pub(crate) invite_analytics: Option<crate::net::dto::InviteAnalyticsDto>,
    /// 语音设备：引擎枚举结果与当前选择（名称用于设置页展示）。
    pub(crate) voice_devices: Option<crate::voice::DeviceList>,
    pub(crate) voice_input_device: Option<(String, String)>,
    pub(crate) voice_output_device: Option<(String, String)>,
    pub(crate) voice_device_note: Option<String>,
    /// 摄像头列表、选择与画质。
    pub(crate) voice_cameras: Option<Vec<(String, String)>>,
    pub(crate) voice_camera_device: Option<String>,
    pub(crate) voice_camera_quality: crate::voice::CameraQuality,
    /// 摄像头实际采集分辨率（预设不受支持时可能小于请求值）。
    pub(crate) voice_camera_actual: Option<(u32, u32)>,
    pub(crate) voice_camera_note: Option<String>,
    /// 频道语音内的摄像头/屏幕共享开关。
    pub(crate) voice_camera_on: bool,
    pub(crate) voice_screen_on: bool,
    pub(crate) screen_paused: bool,
    pub(crate) screen_target_last: Option<crate::voice::ScreenTarget>,
    /// 屏幕共享目标选择：候选列表、弹层显隐与失败提示。
    pub(crate) screen_targets: Vec<crate::voice::ScreenTarget>,
    pub(crate) screen_picker_open: bool,
    pub(crate) screen_picker_note: Option<String>,
    /// 正在发言的参与者显示名（SDK ActiveSpeakers）。
    pub(crate) active_speakers: Vec<String>,
    /// 语音连接诊断：延迟/丢包/抖动/码率与音频处理状态。
    pub(crate) voice_stats: Option<crate::voice::VoiceStats>,
    pub(crate) voice_audio_processing: Option<crate::voice::AudioProcessingInfo>,
    /// 本地预览小窗中心点在舞台内的归一化位置。
    pub(crate) pip_position: (f32, f32),
    /// 视频帧：key = (参与者标识, "camera"|"screen")，值 = 最近一帧 + 接收序号。
    pub(crate) video_frames: HashMap<(String, String), (std::sync::Arc<gpui_kit::RenderImage>, u64)>,
    pub(crate) remote_video_status: Option<String>,
    /// 当前聚焦放大的画面键：(参与者标识, 来源)。
    pub(crate) video_focus: Option<(String, String)>,
    /// 账号安全：会话、2FA、审计与输入。
    pub(crate) security_sessions: Vec<crate::net::dto::SessionInfoDto>,
    pub(crate) security_audit: Vec<crate::net::dto::SecurityAuditDto>,
    pub(crate) security_notice: Option<String>,
    pub(crate) twofa_enabled: bool,
    pub(crate) twofa_secret: Option<(String, String)>,
    pub(crate) recovery_codes: Vec<String>,
    pub(crate) twofa_code_edit: Entity<InputState>,
    pub(crate) old_password_edit: Entity<InputState>,
    pub(crate) new_password_edit: Entity<InputState>,
    /// 搜索结果跳转后待定位的消息 (会话键, 消息 id)。
    pub(crate) pending_jump: Option<(String, String)>,
    /// 本地通话记录（最新在前，最多 30 条）与面板显隐。
    pub(crate) call_history: Vec<crate::data::CallRecord>,
    pub(crate) show_call_history: bool,
    /// 服务器斜杠命令缓存（服务器名 → 命令列表）。
    pub(crate) commands_by_server: HashMap<String, Vec<crate::net::dto::SlashCommandDto>>,
    /// 斜杠命令统计范围（全部 / 近 7 天 / 近 30 天）。
    pub(crate) command_usage_range: CommandUsageRange,
    /// 输入框里的斜杠命令前缀（不含 `/`）；None 表示不显示候选。
    pub(crate) command_query: Option<String>,
    /// 来电铃声句柄：Some 时循环播放，问答/挂断时丢弃。
    pub(crate) call_ring: Option<crate::ui::sound::CallRing>,
    pub(crate) voice_handle: Option<crate::voice::VoiceHandle>,

    // 私信通话：Some 即显示悬浮通话面板，跨会话与设置页保持。
    pub(crate) dm_call: Option<DmCall>,

    // 探索页：公开服务器候选、搜索框与分类筛选。
    pub(crate) discover_servers: Vec<DiscoverServer>,
    pub(crate) discover_recommended: Vec<DiscoverServer>,
    pub(crate) discover_detail: Option<crate::data::DiscoverDetail>,
    pub(crate) discover_search: Entity<InputState>,
    pub(crate) discover_filter: String,
    /// None 表示「全部」分类。
    pub(crate) discover_category: Option<&'static str>,
    pub(crate) discover_has_more: bool,
    pub(crate) discover_loading: bool,

    // 搜索中心：把聊天主区域替换为跨频道 / 私信的结果页。
    /// 成员上下文菜单（右键成员行）：目标成员 + 锚点。
    pub(crate) member_menu: Option<MemberMenuState>,

    pub(crate) show_search_center: bool,
    pub(crate) search_center_input: Entity<InputState>,
    pub(crate) search_center_query: String,
    pub(crate) search_scope: SearchScope,
    pub(crate) search_results: Vec<SearchHit>,
    /// 搜索结果是否还有下一页（服务端 has_more）。
    pub(crate) search_has_more: bool,
    pub(crate) search_loading_more: bool,
    /// 当前搜索的高级过滤条件（由 search_center_query 解析而来）。
    pub(crate) search_filters: SearchFilters,

    // 帮助中心：整屏浮层，左侧分类 + 搜索 + 文档列表 / 详情。
    pub(crate) show_help_center: bool,
    pub(crate) help_input: Entity<InputState>,
    pub(crate) help_query: String,
    /// None 表示「全部」分类。
    pub(crate) help_category: Option<&'static str>,
    /// 当前打开的文档 id；None 时显示列表。
    pub(crate) help_article: Option<&'static str>,
    pub(crate) help_articles: Vec<HelpArticle>,
    pub(crate) help_categories: Vec<&'static str>,

    // 消息转发：源消息下标 + 弹层显隐 + 目标搜索 + 成功提示。
    pub(crate) forward_source: Option<usize>,
    pub(crate) show_forward: bool,
    pub(crate) forward_search: Entity<InputState>,
    pub(crate) forward_query: String,
    /// 转发成功后的顶栏提示文案，切换会话即清除。
    pub(crate) forward_notice: Option<String>,

    // 附件预览：点击消息里的附件卡打开大图/文件详情弹层。
    pub(crate) attachment_preview: Option<Attachment>,
    pub(crate) attachment_notice: Option<String>,
    /// 语音消息下载进度/结果提示，显示在消息列表顶部。
    pub(crate) voice_download_notice: Option<String>,
    pub(crate) voice_download: Option<VoiceDownloadState>,
    /// 聊天记录导出进度/结果提示。
    pub(crate) export_notice: Option<String>,

    // 已读回执详情浮层：(消息下标, 点击坐标 x, y)。
    pub(crate) read_receipts: Option<(usize, f32, f32)>,

    // 编辑历史浮层：(消息下标, 光标 x, 光标 y)。
    pub(crate) edit_history: Option<(usize, f32, f32)>,

    // 话题：按会话键保存，thread_root 为当前打开话题在原消息列表里的下标。
    pub(crate) threads: HashMap<String, Vec<ChatThread>>,
    pub(crate) show_thread: bool,
    pub(crate) thread_root: Option<usize>,
    pub(crate) thread_input: Entity<InputState>,

    // 快速切换器：Ctrl/⌘+K 打开，搜索频道/私信并回车跳转。
    pub(crate) show_quick_switcher: bool,
    pub(crate) quick_search: Entity<InputState>,
    pub(crate) quick_query: String,
    /// 当前高亮的目标下标（上下键移动）。
    pub(crate) quick_selected: usize,
    /// 上一次跳转到的提及消息 id，用于 Alt+↑/↓ 循环定位（加载更早消息后仍稳定）。
    pub(crate) mention_cursor: Option<String>,
    /// 顶层键盘监听所需的焦点句柄，启动后聚焦，使 Ctrl/⌘+K 与 Esc 可捕获。
    pub(crate) root_focus: FocusHandle,

    // 会话草稿：按会话键保存未发送文本与附件，切走再切回自动恢复。
    /// 键为 session_key（频道「服务器/频道」、私信「dm:好友」）。
    pub(crate) drafts: HashMap<String, MessageDraft>,
    /// 输入框当前归属的会话键；切换时据此把内容存回旧会话。
    pub(crate) current_session: String,

    // 本地持久化：上次落盘的快照 JSON（内容不变就不重复写盘）+ 数据页提示。
    pub(crate) saved_json: String,
    pub(crate) persist_note: Option<&'static str>,
    /// 偏好导出/导入结果（含文件路径）。
    pub(crate) preferences_notice: Option<String>,
    /// 系统外观变化订阅：仅在主题为「跟随系统」时生效。
    appearance_sub: Option<Subscription>,
    /// 启动时从 preferences 文件读到、等待首帧应用的主题。
    pub(crate) pending_theme: Option<ThemeChoice>,
    /// 已落盘的偏好 JSON，用于逐帧比较避免重复写入。
    pub(crate) saved_preferences_json: String,
}

/// 自定义命令名规则：小写字母/数字/连字符，1–32 位。
pub(crate) fn valid_command_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
}

/// 平铺排序等级：发言者 > 屏幕共享 > 其它（数值越小越靠前）。
pub(crate) fn tile_rank(speaking: bool, kind: &str) -> u8 {
    if speaking {
        0
    } else if kind == "screen" {
        1
    } else {
        2
    }
}

/// 预览小窗归一化位置：限制在可见区域内。
pub(crate) fn clamp_pip_position(x: f32, y: f32) -> (f32, f32) {
    (x.clamp(0.08, 0.92), y.clamp(0.10, 0.90))
}

/// 校验聚焦键是否仍然存在；不存在时返回 None。
pub(crate) fn resolve_focus_key(
    focus: &Option<(String, String)>,
    keys: &[(String, String)],
) -> Option<(String, String)> {
    let key = focus.as_ref()?;
    keys.iter().find(|candidate| *candidate == key).cloned()
}

/// 在设备列表里取当前项的下一个（循环）。
fn next_device(list: &[(String, String)], current: Option<&(String, String)>) -> (String, String) {
    let position = current
        .and_then(|(id, _)| list.iter().position(|(candidate, _)| candidate == id))
        .unwrap_or(usize::MAX);
    let index = if position == usize::MAX {
        0
    } else {
        (position + 1) % list.len()
    };
    list[index].clone()
}

fn mime_for_path(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "md" | "log" => "text/plain",
        "json" => "application/json",
        "zip" => "application/zip",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        _ => "application/octet-stream",
    }
}

/// 解码自定义表情图片为 GPUI 可渲染的 BGRA 帧。
fn decode_emoji_render(bytes: &[u8]) -> Option<std::sync::Arc<gpui_kit::RenderImage>> {
    decode_image_render(bytes)
}

/// 解码 PNG/JPEG 或动画 GIF 为 GPUI 帧序列（统一转成 BGRA）。
fn decode_image_render(bytes: &[u8]) -> Option<std::sync::Arc<gpui_kit::RenderImage>> {
    use image::AnimationDecoder as _;

    let frames: Vec<(image::RgbaImage, image::Delay)> = if bytes.starts_with(b"GIF8") {
        let decoder = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).ok()?;
        decoder
            .into_frames()
            .collect_frames()
            .ok()?
            .into_iter()
            .map(|frame| {
                let delay = frame.delay();
                (frame.into_buffer(), delay)
            })
            .collect()
    } else {
        let rgba = image::load_from_memory(bytes).ok()?.to_rgba8();
        vec![(rgba, image::Delay::from_numer_denom_ms(100, 1))]
    };
    if frames.is_empty() {
        return None;
    }
    let mut rendered = Vec::with_capacity(frames.len());
    for (rgba, delay) in frames {
        let (width, height) = rgba.dimensions();
        let mut data = rgba.into_raw();
        for pixel in data.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        let buffer = image::ImageBuffer::<image::Rgba<u8>, Vec<u8>>::from_raw(width, height, data)?;
        rendered.push(image::Frame::from_parts(buffer, 0, 0, delay));
    }
    Some(std::sync::Arc::new(gpui_kit::RenderImage::new(rendered)))
}

/// 系统通知正文：空正文按消息类型给出占位，并限制长度。
fn notification_preview(msg_type: &str, content: &str) -> String {
    let text = content.trim();
    if !text.is_empty() {
        let short: String = text.chars().take(120).collect();
        return if text.chars().count() > 120 {
            format!("{short}…")
        } else {
            short
        };
    }
    match msg_type {
        "sticker" => "[贴纸]".into(),
        "gif" => "[GIF]".into(),
        "attachment" => "[附件]".into(),
        "poll" => "[投票]".into(),
        "forward" => "[转发消息]".into(),
        _ => "新消息".into(),
    }
}

/// macOS 通知中心；其它平台暂不实现（无系统通知后端）。
#[cfg(target_os = "macos")]
fn send_desktop_notification(title: &str, body: &str) {
    fn escape(value: &str) -> String {
        value.replace('\\', "\\\\").replace('"', "\\\"")
    }
    let script = format!(
        "display notification \"{}\" with title \"{}\"",
        escape(body),
        escape(title)
    );
    let _ = std::process::Command::new("osascript")
        .arg("-e")
        .arg(script)
        .spawn();
}

#[cfg(not(target_os = "macos"))]
fn send_desktop_notification(_title: &str, _body: &str) {}

/// 查找 terminal-notifier（支持点击回调）；未安装时返回 None。
fn terminal_notifier() -> Option<std::path::PathBuf> {
    [
        "/opt/homebrew/bin/terminal-notifier",
        "/usr/local/bin/terminal-notifier",
    ]
    .iter()
    .map(std::path::PathBuf::from)
    .find(|path| path.exists())
}

/// 写入通知点击辅助脚本：把深链目标落到 jump-request，并把窗口带到前台。
fn setup_jump_helper(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    use std::os::unix::fs::PermissionsExt as _;

    let script = dir.join("notification-jump.sh");
    let content = "#!/bin/sh\n\
target=\"$1\"\n\
dir=\"$2\"\n\
tmp=\"$dir/jump-request.tmp\"\n\
printf '%s\\n' \"$target\" > \"$tmp\" && mv \"$tmp\" \"$dir/jump-request\"\n\
osascript -e 'tell application \"System Events\" to set frontmost of (first process whose name is \"discord-gpui\") to true' >/dev/null 2>&1 &\n";
    std::fs::write(&script, content).ok()?;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).ok()?;
    Some(script)
}

/// 单会话常驻消息上限：超过后从最旧开始裁掉，仍可通过「加载更早」重新拉取。
const MESSAGE_HISTORY_CAP: usize = 600;

/// 裁剪到上限，返回是否发生裁剪。
fn trim_history(list: &mut Vec<Message>, cap: usize) -> bool {
    if list.len() <= cap {
        return false;
    }
    let overflow = list.len() - cap;
    list.drain(..overflow);
    true
}

/// 清理历史快照里已经重复的消息：同 id / 同 nonce 只保留一条，优先保留有服务端 id 的。
fn dedupe_messages(list: &mut Vec<Message>) {
    let mut index = 0;
    while index < list.len() {
        let mut duplicate = None;
        for earlier in 0..index {
            let same_id =
                !list[index].id.is_empty() && list[earlier].id == list[index].id;
            let same_nonce = list[index].client_nonce.is_some()
                && list[earlier].client_nonce == list[index].client_nonce;
            if same_id || same_nonce {
                duplicate = Some(earlier);
                break;
            }
        }
        if let Some(earlier) = duplicate {
            if list[earlier].id.is_empty() && !list[index].id.is_empty() {
                let keep = list.remove(index);
                list[earlier] = keep;
            } else {
                list.remove(index);
            }
        } else {
            index += 1;
        }
    }
}

/// 服务端搜索命中 → 客户端结果行；服务器名/私信好友名按本地索引补全。
fn search_hit_from(app: &DiscordApp, hit: crate::net::dto::SearchHitDto) -> SearchHit {
    let server = if hit.dm_id.is_some() {
        "私信".to_string()
    } else {
        app.remote
            .servers
            .iter()
            .find(|(_, id)| id.as_str() == hit.server_id)
            .map(|(name, _)| name.clone())
            .unwrap_or_default()
    };
    let channel = if server == "私信" {
        hit.dm_id
            .as_deref()
            .and_then(|dm_id| {
                app.remote
                    .dms
                    .iter()
                    .find(|(_, id)| id.as_str() == dm_id)
                    .map(|(name, _)| name.clone())
            })
            .unwrap_or_default()
    } else {
        hit.channel_name.clone()
    };
    SearchHit {
        message_id: hit.message_id,
        server,
        channel,
        is_dm: hit.dm_id.is_some(),
        author: crate::data::persist::leak(hit.author.name),
        time: hydrate::short_time(&hit.created_at),
        text: hit.content,
        color: rgb(hit.author.color),
    }
}

/// 用服务端最近窗口合并本地列表：窗口覆盖到的旧消息以服务端为准（可删除已删消息），
/// 更早历史与未确认的乐观消息保留。
fn merge_recent_messages(list: &mut Vec<Message>, mut incoming: Vec<Message>) {
    let cutoff = incoming
        .first()
        .map(|message| message.id.clone())
        .filter(|id| !id.is_empty());
    if let Some(cutoff) = cutoff {
        list.retain(|message| message.id.is_empty() || message.id < cutoff);
    }
    for message in incoming.drain(..) {
        merge_message(list, message);
    }
    sort_messages_by_id(list);
}

/// 按消息 id 排序；未拿到服务端 id 的乐观消息保持在末尾。
fn sort_messages_by_id(list: &mut [Message]) {
    list.sort_by(|left, right| match (left.id.is_empty(), right.id.is_empty()) {
        (true, true) => std::cmp::Ordering::Equal,
        (true, false) => std::cmp::Ordering::Greater,
        (false, true) => std::cmp::Ordering::Less,
        (false, false) => left.id.cmp(&right.id),
    });
}

/// 消息合并：同 id 或同 client_nonce 视为同一条，覆盖而不是追加。
/// 服务端回显可能先于 HTTP 响应到达，必须先按 nonce 命中本地乐观消息。
fn merge_message(list: &mut Vec<Message>, message: Message) {
    if !message.id.is_empty()
        && let Some(existing) = list.iter_mut().find(|item| item.id == message.id)
    {
        *existing = message;
        return;
    }
    if let Some(nonce) = message.client_nonce.clone()
        && let Some(existing) = list
            .iter_mut()
            .find(|item| item.client_nonce.as_deref() == Some(nonce.as_str()))
    {
        *existing = message;
        return;
    }
    list.push(message);
}

/// 生成客户端幂等 nonce（前缀区分贴纸 / GIF / 文本）。
fn next_nonce(prefix: &str, len: usize) -> String {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    format!("{prefix}-{stamp}-{len}")
}

/// 逐个上传待发送附件；任一失败即返回错误（已上传的附件仍会被后续清理策略回收）。
fn upload_jobs_for(uploads: &[PendingUpload]) -> Vec<UploadJob> {
    uploads
        .iter()
        .map(|upload| UploadJob {
            name: upload.filename.clone(),
            total: upload.size,
            sent: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        })
        .collect()
}

fn upload_tracks(
    jobs: &[UploadJob],
) -> Vec<(Arc<std::sync::atomic::AtomicU64>, Arc<std::sync::atomic::AtomicBool>)> {
    jobs.iter()
        .map(|job| (job.sent.clone(), job.cancel.clone()))
        .collect()
}

async fn upload_all(
    net: &crate::net::NetClient,
    uploads: &[PendingUpload],
    tracks: &[(Arc<std::sync::atomic::AtomicU64>, Arc<std::sync::atomic::AtomicBool>)],
) -> Result<Vec<String>, crate::net::NetError> {
    let mut ids = Vec::with_capacity(uploads.len());
    for (upload, (sent, cancel)) in uploads.iter().zip(tracks) {
        ids.push(
            net.upload_attachment_tracked(
                upload.path.clone(),
                upload.filename.clone(),
                upload.mime.clone(),
                sent.clone(),
                cancel.clone(),
            )
            .await?,
        );
    }
    Ok(ids)
}

fn human_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

/// 有上限的 FIFO 图片缓存：避免长会话/大量表情与附件持续占用内存。
pub(crate) struct BoundedCache<V> {
    entries: HashMap<String, V>,
    order: VecDeque<String>,
    cap: usize,
}

impl<V> BoundedCache<V> {
    fn new(cap: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            cap: cap.max(1),
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&V> {
        self.entries.get(key)
    }

    pub(crate) fn insert(&mut self, key: String, value: V) {
        if self.entries.insert(key.clone(), value).is_none() {
            self.order.push_back(key);
        }
        while self.order.len() > self.cap {
            if let Some(oldest) = self.order.pop_front() {
                self.entries.remove(&oldest);
            }
        }
    }
}

/// UI 用的视频平铺项。
#[derive(Clone)]
pub(crate) struct VideoTile {
    pub identity: String,
    pub kind: String,
    pub local: bool,
    pub speaking: bool,
    pub frame: std::sync::Arc<gpui_kit::RenderImage>,
    pub seq: u64,
}

/// 待上传的本地文件：真正发送时才读取字节并上传。
#[derive(Clone, Debug)]
pub(crate) struct PendingUpload {
    pub path: std::path::PathBuf,
    pub filename: String,
    pub mime: String,
    pub size: u64,
}

/// 虚拟列表同步用的快照：会话、首尾消息与会话内条数。
#[derive(Default)]
pub(crate) struct ChatListTrack {
    pub(crate) key: String,
    pub(crate) first: String,
    pub(crate) last: String,
    pub(crate) len: usize,
}

/// 上传进度：`sent` 由网络线程写入，UI 按固定间隔重绘。
#[derive(Clone)]
pub(crate) struct UploadJob {
    pub(crate) name: String,
    pub(crate) total: u64,
    pub(crate) sent: Arc<std::sync::atomic::AtomicU64>,
    pub(crate) cancel: Arc<std::sync::atomic::AtomicBool>,
}

#[derive(Clone)]
pub(crate) struct VoicePlaylistItem {
    pub(crate) key: String,
    pub(crate) url: String,
    pub(crate) duration_ms: u32,
    pub(crate) label: String,
}

pub(crate) struct VoicePlaybackState {
    pub(crate) key: String,
    pub(crate) url: String,
    pub(crate) duration_ms: u32,
    pub(crate) position_ms: u32,
    pub(crate) started: Option<std::time::Instant>,
    pub(crate) handle: Option<crate::ui::sound::PlaybackHandle>,
    pub(crate) generation: u64,
    pub(crate) rate: f32,
}

impl VoicePlaybackState {
    /// 当前音频位置：已播放墙钟时间按速度折算。
    pub(crate) fn current_position_ms(&self) -> u32 {
        let elapsed = self
            .started
            .map(|started| started.elapsed().as_millis() as u32)
            .unwrap_or(0);
        (self.position_ms as f32 + elapsed as f32 * self.rate)
            .min(self.duration_ms as f32) as u32
    }
}

pub(crate) struct VoiceDownloadState {
    pub(crate) sent: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub(crate) total: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub(crate) cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

pub(crate) struct VoiceUploadState {
    pub(crate) sent: Arc<std::sync::atomic::AtomicU64>,
    pub(crate) total: u64,
    pub(crate) cancel: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) done: Arc<std::sync::atomic::AtomicBool>,
}

pub(crate) struct VoiceDraft {
    path: std::path::PathBuf,
    pub(crate) duration_ms: u32,
    pub(crate) waveform: Vec<u8>,
}

/// 单个会话的未发送消息草稿（文本 + 可选附件）。
#[derive(Clone)]
pub(crate) struct MessageDraft {
    pub(crate) text: String,
    pub(crate) attachment: Option<Attachment>,
}

/// 资料卡展示用的用户信息，由 app 从 friends / members 聚合而来。
pub(crate) struct ProfileInfo {
    pub(crate) name: &'static str,
    pub(crate) color: u32,
    pub(crate) online: bool,
    pub(crate) activity: &'static str,
    pub(crate) role: &'static str,
}

/// 计算未读分隔线位置：优先用最后已读消息 id，否则按未读条数从底部推算。
/// 返回 `(分隔线前的消息数, 显示条数)`；没有可展示的分隔线时返回 None。
fn divider_position(ids: &[&str], unread: usize, last_read: Option<&str>) -> Option<(usize, usize)> {
    let total = ids.len();
    if unread == 0 || total == 0 {
        return None;
    }
    if let Some(last_id) = last_read.filter(|id| !id.is_empty()) {
        if let Some(position) = ids.iter().position(|id| *id == last_id) {
            let remaining = total - position - 1;
            if remaining == 0 {
                return None;
            }
            return Some((position + 1, unread.min(remaining).max(1)));
        }
        // 最后已读比当前窗口还早：整个窗口都是新消息。
        if !ids[0].is_empty() && ids[0] > last_id {
            return Some((0, unread.min(total).max(1)));
        }
        return None;
    }
    if unread >= total {
        return None;
    }
    Some((total - unread, unread))
}

/// 文本是否包含 `handle`（如 `@demo`），且后面不是 ASCII 用户名允许字符。
fn contains_mention_handle(text: &str, handle: &str) -> bool {
    let mut start = 0;
    while let Some(position) = text[start..].find(handle) {
        let end = start + position + handle.len();
        let boundary = text[end..]
            .chars()
            .next()
            .map_or(true, |next| {
                !(next.is_ascii_alphanumeric() || next == '_' || next == '-')
            });
        if boundary {
            return true;
        }
        start = start + position + 1;
    }
    false
}

/// 通知目标是否落在服务器筛选内；私信/好友只在「全部服务器」时命中。
fn target_matches_server(target: &NotificationTarget, filter: Option<usize>) -> bool {
    filter.map_or(true, |index| {
        matches!(target, NotificationTarget::Channel { server, .. } if *server == index)
            || matches!(target, NotificationTarget::Group { .. })
    })
}

/// 通知搜索：空查询匹配全部；否则标题或正文包含关键词（不区分大小写）。
pub(crate) fn notification_matches_query(title: &str, body: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || title.to_lowercase().contains(&query)
        || body.to_lowercase().contains(&query)
}

/// 把滚动容器的子元素下标换算成消息下标（含加载更早按钮、分组间距与未读分隔线）。
#[allow(dead_code)]
fn scroll_item_message_index(
    authors: &[&str],
    has_more: bool,
    divider_at: Option<usize>,
    item: usize,
) -> Option<usize> {
    let mut child = usize::from(has_more);
    let mut last_author: Option<&str> = None;
    let mut last_message = (!authors.is_empty()).then_some(0);
    for (index, author) in authors.iter().enumerate() {
        if divider_at == Some(index) {
            if item == child {
                return Some(index);
            }
            child += 1;
            last_author = None;
        }
        if last_author != Some(*author) {
            if item == child {
                return Some(index);
            }
            child += 1;
        }
        if item == child {
            return Some(index);
        }
        if item >= child {
            last_message = Some(index);
        }
        child += 1;
        last_author = Some(*author);
    }
    last_message
}

/// 浏览位置文件：与 session 文件同目录，按用户 id 区分账号。
fn scroll_memory_file(session_file: &std::path::Path, me_id: &str) -> std::path::PathBuf {
    let name = if me_id.is_empty() {
        "anonymous".to_string()
    } else {
        me_id.replace(['/', '\\'], "_")
    };
    session_file.with_file_name(format!("scroll-memory-{name}.json"))
}

fn save_scroll_memory_file(
    path: &std::path::Path,
    memory: &std::collections::HashMap<String, String>,
) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec(memory)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
    std::fs::write(path, json)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn load_scroll_memory_file(
    path: &std::path::Path,
) -> std::collections::HashMap<String, String> {
    std::fs::read(path)
        .ok()
        .and_then(|raw| serde_json::from_slice(&raw).ok())
        .unwrap_or_default()
}

/// 收件箱静音来源文件：与 session 文件同目录，按用户 id 区分。
fn notification_mutes_file(session_file: &std::path::Path, me_id: &str) -> std::path::PathBuf {
    let name = if me_id.is_empty() {
        "anonymous".to_string()
    } else {
        me_id.replace(['/', '\\'], "_")
    };
    session_file.with_file_name(format!("notification-mutes-{name}.json"))
}

fn save_notification_mutes_file(path: &std::path::Path, muted: &[String]) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec(muted)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
    std::fs::write(path, json)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn load_notification_mutes_file(path: &std::path::Path) -> Vec<String> {
    std::fs::read(path)
        .ok()
        .and_then(|raw| serde_json::from_slice(&raw).ok())
        .unwrap_or_default()
}

/// 偏好文件：与 session 文件同目录，按用户 id 区分。
fn preferences_file(session_file: &std::path::Path, me_id: &str) -> std::path::PathBuf {
    let name = if me_id.is_empty() {
        "anonymous".to_string()
    } else {
        me_id.replace(['/', '\\'], "_")
    };
    session_file.with_file_name(format!("preferences-{name}.json"))
}

fn save_preferences_file(
    path: &std::path::Path,
    preferences: &persist::Preferences,
) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec(preferences)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
    std::fs::write(path, json)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn load_preferences_file(path: &std::path::Path) -> Option<persist::Preferences> {
    std::fs::read(path)
        .ok()
        .and_then(|raw| serde_json::from_slice(&raw).ok())
}

fn apply_read_receipts(
    messages: &mut [Message],
    me_id: &str,
    rows: Vec<crate::net::dto::ReadStateDto>,
) {
    let entries: Vec<(&'static str, &'static str, u32, String)> = rows
        .into_iter()
        .filter(|row| row.user_id != me_id && !row.last_read_message_id.is_empty())
        .map(|row| {
            let time = if row.updated_at.is_empty() {
                "—"
            } else {
                hydrate::short_time(&row.updated_at)
            };
            (
                persist::leak(row.name),
                time,
                row.color,
                row.last_read_message_id,
            )
        })
        .collect();
    for message in messages.iter_mut() {
        if message.author != "你" || message.id.is_empty() {
            continue;
        }
        let readers: Vec<ReadReceipt> = entries
            .iter()
            .filter(|(_, _, _, last_read)| last_read.as_str() >= message.id.as_str())
            .map(|(name, time, color, _)| ReadReceipt::new(*name, *time, *color))
            .collect();
        if readers.is_empty() {
            message.readers.clear();
            if message.delivery == DeliveryStatus::Read {
                message.delivery = DeliveryStatus::Delivered;
            }
        } else {
            message.readers = readers;
            message.delivery = DeliveryStatus::Read;
        }
    }
}

/// 找出消息文本里 @我 / @everyone / @here 的下标，供 Alt+↑/↓ 定位。
fn mention_positions(texts: &[&str], username: &str, display_name: &str) -> Vec<usize> {
    let handles: Vec<String> = [username, display_name]
        .into_iter()
        .filter(|name| !name.trim().is_empty())
        .map(|name| format!("@{}", name.to_lowercase()))
        .collect();
    texts
        .iter()
        .enumerate()
        .filter(|(_, text)| {
            let text = text.to_lowercase();
            text.contains("@everyone")
                || text.contains("@here")
                || handles
                    .iter()
                    .any(|handle| contains_mention_handle(&text, handle))
        })
        .map(|(index, _)| index)
        .collect()
}

/// 取基础用户名：兼容早期「Nova —— 管理员」这种把角色写进名字的展示格式。
/// 现在角色独立存在 `Member.role` 上，名称本身已经不含后缀。
fn base_name(display: &'static str) -> &'static str {
    display.split(" —— ").next().unwrap_or(display)
}

/// 书签身份用的正文：贴纸 / GIF / 附件消息正文为空，用占位文案代替，
/// 保证收藏、取消收藏与列表展示三处用的是同一个字符串。
fn bookmark_body(message: &Message) -> String {
    if !message.text.trim().is_empty() {
        return message.text.clone();
    }
    if message.sticker.is_some() {
        "[贴纸]".into()
    } else if message.gif.is_some() {
        "[GIF]".into()
    } else if message.attachment.is_some() {
        "[附件]".into()
    } else {
        "[空消息]".into()
    }
}

/// 搜索命中判定：正文或作者名包含关键词（调用方已把 query 转小写）。
/// 搜索中心的高级过滤器：从查询串解析 `from:` / `has:` / `before:` / `after:`，剩余为普通关键词。
#[derive(Default, Clone)]
pub(crate) struct SearchFilters {
    /// 普通关键词（小写）；为空表示只按过滤条件匹配。
    pub text: String,
    /// 作者名片段，任一命中即可。
    pub from: Vec<String>,
    /// 消息属性：link / image / file / attachment / sticker / gif / reaction / edited / mention / pinned。
    pub has: Vec<String>,
    pub before: Option<String>,
    pub after: Option<String>,
    pub in_channel: Option<String>,
    pub mentions: Option<String>,
    pub pinned: Option<bool>,
}

impl SearchFilters {
    pub fn parse(raw: &str) -> Self {
        let mut filters = Self::default();
        let mut words = Vec::new();
        for token in raw.split_whitespace() {
            if let Some(value) = token.strip_prefix("from:") {
                if !value.is_empty() {
                    filters.from.push(value.to_lowercase());
                }
            } else if let Some(value) = token.strip_prefix("has:") {
                if !value.is_empty() {
                    filters.has.push(value.to_lowercase());
                }
            } else if let Some(value) = token.strip_prefix("before:") {
                if !value.is_empty() {
                    filters.before = Some(value.to_lowercase());
                }
            } else if let Some(value) = token.strip_prefix("after:") {
                if !value.is_empty() {
                    filters.after = Some(value.to_lowercase());
                }
            } else if let Some(value) = token.strip_prefix("in:") {
                if !value.is_empty() {
                    filters.in_channel = Some(value.trim_start_matches('#').to_lowercase());
                }
            } else if let Some(value) = token.strip_prefix("mentions:") {
                if !value.is_empty() {
                    filters.mentions = Some(value.trim_start_matches('@').to_lowercase());
                }
            } else if let Some(value) = token.strip_prefix("pinned:") {
                filters.pinned = Some(matches!(
                    value.to_lowercase().as_str(),
                    "1" | "true" | "yes" | "是"
                ));
            } else {
                words.push(token);
            }
        }
        filters.text = words.join(" ").to_lowercase();
        filters
    }

    /// 是否没有任何约束（空关键词且无过滤条件）。
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
            && self.from.is_empty()
            && self.has.is_empty()
            && self.before.is_none()
            && self.after.is_none()
            && self.in_channel.is_none()
            && self.mentions.is_none()
            && self.pinned.is_none()
    }

    /// UI 展示用的已应用条件标签。
    pub fn chips(&self) -> Vec<String> {
        let mut chips = Vec::new();
        for value in &self.from {
            chips.push(format!("from:{value}"));
        }
        for value in &self.has {
            chips.push(format!("has:{value}"));
        }
        if let Some(value) = &self.before {
            chips.push(format!("before:{value}"));
        }
        if let Some(value) = &self.after {
            chips.push(format!("after:{value}"));
        }
        if let Some(value) = &self.in_channel {
            chips.push(format!("in:{value}"));
        }
        if let Some(value) = &self.mentions {
            chips.push(format!("mentions:{value}"));
        }
        if let Some(value) = &self.pinned {
            chips.push(format!("pinned:{value}"));
        }
        chips
    }

    /// 同时满足关键词、作者、属性与时间条件才算命中。
    pub fn matches(&self, message: &Message) -> bool {
        if !self.text.is_empty() && !message.text.to_lowercase().contains(&self.text) {
            return false;
        }
        if !self.from.is_empty()
            && !self
                .from
                .iter()
                .any(|name| message.author.to_lowercase().contains(name))
        {
            return false;
        }
        if let Some(value) = &self.mentions {
            if !message.text.to_lowercase().contains(&format!("@{value}")) {
                return false;
            }
        }
        if let Some(value) = &self.pinned {
            if message.pinned != *value {
                return false;
            }
        }
        // 多个 has: 是 AND 关系。
        for feature in &self.has {
            let ok = match feature.as_str() {
                "link" => message.text.contains("http") || message.text.contains("链接"),
                "image" => message
                    .attachment
                    .as_ref()
                    .is_some_and(|attachment| attachment.is_image()),
                "file" => message
                    .attachment
                    .as_ref()
                    .is_some_and(|attachment| !attachment.is_image()),
                "attachment" => message.attachment.is_some(),
                "sticker" => message.sticker.is_some(),
                "gif" => message.gif.is_some(),
                "reaction" => !message.reactions.is_empty(),
                "edited" => message.is_edited(),
                "mention" => message.text.contains('@'),
                "pinned" => message.pinned,
                _ => false,
            };
            if !ok {
                return false;
            }
        }
        // 时间基于种子数据的前缀：今天/刚刚 > 昨天 > 更早。
        let rank = if message.time.starts_with("刚刚") || message.time.starts_with("今天") {
            2
        } else if message.time.starts_with("昨天") {
            1
        } else {
            0
        };
        if let Some(value) = &self.after {
            let min = match value.as_str() {
                "today" => 2,
                "yesterday" => 1,
                _ => i32::MIN,
            };
            if rank < min {
                return false;
            }
        }
        if let Some(value) = &self.before {
            let max = match value.as_str() {
                "today" => 2,
                "yesterday" => 1,
                _ => i32::MAX,
            };
            if rank >= max {
                return false;
            }
        }
        true
    }

    /// 在频道维度匹配；`in:` 只对服务器频道有效。
    pub fn matches_in(&self, message: &Message, channel_name: &str) -> bool {
        if let Some(value) = &self.in_channel {
            if !channel_name.to_lowercase().contains(value) {
                return false;
            }
        }
        self.matches(message)
    }
}

impl DiscordApp {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer = cx.new(|cx| {
            InputState::new(window, cx).placeholder("发送消息到 #闲聊  (Enter 发送)")
        });
        let voice_transcript_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("编辑语音转写文本")
        });
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索"));
        let inbox_search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索通知"));
        let dm_search = cx.new(|cx| InputState::new(window, cx).placeholder("查找或开始对话"));
        let group_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("群组名称（可留空）"));
        let group_rename_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("群组名称"));
        let group_announcement_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("群公告（留空即清除）"));
        let group_role_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("自定义角色名称"));
        let eventsub_url_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("https://example.com/hook"));
        let eventsub_secret_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("HMAC 密钥（至少 16 位）"));
        let dev_app_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("应用名称"));
        let dev_app_description_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("应用用途（至少 20 字）"));
        let dev_app_website_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("官网或文档（可选）"));
        let app_review_note =
            cx.new(|cx| InputState::new(window, cx).placeholder("审核意见（拒绝时必填）"));
        let appeal_reason_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("说明情况（至少 10 个字）"));
        let schedule_custom_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("自定义分钟数，例如 120"));
        let editor = cx.new(|cx| InputState::new(window, cx).placeholder("编辑消息"));
        let server_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入服务器名称"));
        let channel_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入频道名称"));
        let add_friend_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入用户名#标签，例如 Zoe#1234"));
        let group_input = cx.new(|cx| InputState::new(window, cx).placeholder("输入分组名称"));
        let topic_input = cx.new(|cx| InputState::new(window, cx).placeholder("输入频道主题"));
        let invite_input = cx.new(|cx| InputState::new(window, cx).placeholder("邀请链接"));
        let category_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入分类名称"));
        let account_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("显示名称"));
        let account_username_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("用户名#0001"));
        let account_email_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("邮箱地址"));
        let account_bio_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("一句话介绍自己"));
        let account_status_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("例如：专注开发中"));
        let delete_password_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入当前密码以确认"));
        let report_reason_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("举报原因（至少 2 个字）"));
        let report_detail_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("补充说明（可选）"));
        let hold_target_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("目标 id（消息/频道/用户）"));
        let hold_note_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("备注（可选）"));
        let login_email = cx.new(|cx| InputState::new(window, cx).placeholder("you@example.com"));
        let login_password = cx.new(|cx| InputState::new(window, cx).placeholder("密码（至少 8 位）"));
        let login_username = cx.new(|cx| InputState::new(window, cx).placeholder("用户名（注册时使用）"));
        let login_reset_token =
            cx.new(|cx| InputState::new(window, cx).placeholder("邮件中的重置码"));
        let login_new_password =
            cx.new(|cx| InputState::new(window, cx).placeholder("新密码（至少 8 位）"));
        let email_token_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("邮件中的验证码"));
        let support_subject =
            cx.new(|cx| InputState::new(window, cx).placeholder("一句话描述问题"));
        let support_body =
            cx.new(|cx| InputState::new(window, cx).placeholder("复现步骤、期望结果与截图说明"));
        let server_name_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("服务器名称"));
        let command_name_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("命令名（小写，如 deploy）"));
        let command_response_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("回复模板，可含 {args}"));
        let bot_name_edit = cx.new(|cx| InputState::new(window, cx).placeholder("机器人名称"));
        let bot_app_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索应用名称或用途"));
        let twofa_code_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("6 位验证码或恢复码"));
        let old_password_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("当前密码"));
        let new_password_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("新密码（至少 8 位）"));
        let webhook_name_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("Webhook 名称"));
        let role_name_edit = cx.new(|cx| InputState::new(window, cx).placeholder("角色名称"));
        let role_icon_edit = cx.new(|cx| InputState::new(window, cx).placeholder("角色图标（emoji 或短文本）"));
        let automod_name_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("规则名称，例如 广告拦截"));
        let automod_keyword_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入关键词后回车添加"));
        let automod_domains_edit = cx.new(|cx| {
            InputState::new(window, cx).placeholder("允许的域名，逗号分隔，如 example.com")
        });
        let automod_limit_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("数量上限"));
        let automod_window_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("时间窗（秒）"));
        let automod_schedule_from_edit = cx.new(|cx| {
            InputState::new(window, cx).placeholder("生效时间 ISO，例如 2026-12-05T00:00Z")
        });
        let automod_schedule_until_edit = cx.new(|cx| {
            InputState::new(window, cx).placeholder("结束时间 ISO，留空表示长期")
        });
        let automod_daily_from_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("每日开始，如 22:00（UTC）"));
        let automod_daily_until_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("每日结束，如 06:00（UTC）"));
        let permission_template_name_edit = cx.new(|cx| {
            InputState::new(window, cx).placeholder("模板名称，例如：标准版")
        });
        let server_review_note =
            cx.new(|cx| InputState::new(window, cx).placeholder("审核意见（拒绝时必填）"));
        let automod_holiday_date_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("日期 YYYY-MM-DD"));
        let automod_holiday_name_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("节日名称（可选）"));
        let oncall_note_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("值班备注（可选）"));
        let oncall_shift_start_edit = cx.new(|cx| {
            InputState::new(window, cx).placeholder("轮班开始 ISO，例如 2026-12-07T22:00Z")
        });
        let oncall_shift_end_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("轮班结束 ISO"));
        let member_search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索成员"));
        let member_nick_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("服务器昵称"));
        let server_desc_edit =
            cx.new(|cx| InputState::new(window, cx).placeholder("用一两句话介绍这个服务器"));
        let discover_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索服务器或关键词"));
        let search_center_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索消息，支持 from: / has: / after:"));
        let help_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索帮助主题，例如 话题 / 快捷键"));
        let forward_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索频道或私信"));
        let quick_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("跳转到频道或私信…"));
        let gif_search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索 GIF 标签…"));
        let poll_question_edit = cx.new(|cx| InputState::new(window, cx).placeholder("投票问题…"));
        let poll_option_edit = cx.new(|cx| InputState::new(window, cx).placeholder("添加一个选项"));
        let event_title_edit = cx.new(|cx| InputState::new(window, cx).placeholder("活动标题"));
        let event_desc_edit = cx.new(|cx| InputState::new(window, cx).placeholder("简单介绍一下这个活动…"));
        // 论坛：搜索 / 发帖标题正文标签 / 回帖输入。
        let forum_search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索帖子"));
        let forum_title_edit = cx.new(|cx| InputState::new(window, cx).placeholder("帖子标题"));
        let forum_body_edit = cx.new(|cx| InputState::new(window, cx).placeholder("详细描述你的问题或想法…"));
        let forum_tag_edit = cx.new(|cx| InputState::new(window, cx).placeholder("输入标签后回车添加"));
        let forum_reply_edit = cx.new(|cx| InputState::new(window, cx).placeholder("写下你的回复…"));
        // 书签面板：跨会话搜索。
        let bookmark_search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索书签"));
        let thread_input = cx.new(|cx| InputState::new(window, cx).placeholder("回复话题…"));
        let root_focus = cx.focus_handle();

        cx.subscribe_in(&composer, window, |this, _, event: &InputEvent, window, cx| {
            match event {
                InputEvent::PressEnter { secondary: false, .. } => this.send_message(window, cx),
                InputEvent::Change => {
                    this.refresh_mention(cx);
                    this.refresh_command_query(cx);
                    this.refresh_emoji_autocomplete(cx);
                    this.maybe_send_typing(cx);
                }
                _ => {}
            }
        })
        .detach();

        cx.subscribe_in(&editor, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.commit_edit(window, cx);
            }
        })
        .detach();

        cx.subscribe_in(&search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_query = this.search.read(cx).value().to_string();
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&inbox_search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.inbox_query = this.inbox_search.read(cx).value().to_string();
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&dm_search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.dm_query = this.dm_search.read(cx).value().to_string();
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&bot_app_search, window, |_, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&server_name_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.create_server(window, cx);
            }
        })
        .detach();

        cx.subscribe_in(&channel_name_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.create_channel(window, cx);
            }
        })
        .detach();

        cx.subscribe_in(&add_friend_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.send_friend_request(window, cx);
            }
        })
        .detach();

        for input in [&login_email, &login_username, &login_password] {
            cx.subscribe_in(input, window, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.submit_auth(cx);
                }
            })
            .detach();
        }
        for input in [&login_reset_token, &login_new_password] {
            cx.subscribe_in(input, window, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.submit_password_reset(cx);
                }
            })
            .detach();
        }
        cx.subscribe_in(&email_token_input, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.verify_email_code(cx);
            }
        })
        .detach();

        // 分组输入框同时服务「新建分组」与「重命名分组」，按当前弹层分发 Enter。
        cx.subscribe_in(&group_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                if this.show_create_group {
                    this.create_group(window, cx);
                } else if this.show_rename_group {
                    this.save_group_rename(window, cx);
                }
            }
        })
        .detach();

        // 分类输入框同时服务「新建分类」与「重命名分类」，按当前弹层分发 Enter。
        cx.subscribe_in(&category_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                if this.show_create_category {
                    this.create_category(window, cx);
                } else if this.show_rename_category {
                    this.save_category_rename(window, cx);
                }
            }
        })
        .detach();

        cx.subscribe_in(&search_center_input, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_center_query = this.search_center_input.read(cx).value().to_string();
                this.run_search(cx);
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&help_input, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.help_query = this.help_input.read(cx).value().to_string();
                // 搜索时把列表拉回全分类，避免结果被当前分类挡住。
                if !this.help_query.trim().is_empty() {
                    this.help_category = None;
                }
                this.help_article = None;
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&discover_search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.discover_filter = this.discover_search.read(cx).value().to_string();
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&forward_search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.forward_query = this.forward_search.read(cx).value().to_string();
                cx.notify();
            }
        })
        .detach();

        // 论坛：搜索框实时过滤；标签框回车加标签；回帖框回车发送。
        cx.subscribe_in(&forum_search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.forum_query = this.forum_search.read(cx).value().trim().to_string();
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&bookmark_search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.bookmark_query = this.bookmark_search.read(cx).value().trim().to_string();
                cx.notify();
            }
        })
        .detach();
        cx.subscribe_in(&forum_tag_edit, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.add_forum_tag(window, cx);
            }
        })
        .detach();
        cx.subscribe_in(&forum_reply_edit, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.send_forum_reply(window, cx);
            }
        })
        .detach();

        cx.subscribe_in(&quick_search, window, |this, _, event: &InputEvent, window, cx| {
            match event {
                InputEvent::Change => {
                    this.quick_query = this.quick_search.read(cx).value().to_string();
                    this.quick_selected = 0;
                    cx.notify();
                }
                InputEvent::PressEnter { secondary: false, .. } => {
                    this.activate_quick_selection(window, cx);
                }
                _ => {}
            }
        })
        .detach();

        cx.subscribe_in(&gif_search, window, |this, _, event: &InputEvent, window, cx| {
            match event {
                InputEvent::Change => {
                    this.gif_query = this.gif_search.read(cx).value().to_string();
                    cx.notify();
                }
                InputEvent::PressEnter { secondary: false, .. } => {
                    this.send_first_gif(window, cx);
                }
                _ => {}
            }
        })
        .detach();

        cx.subscribe_in(&thread_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.send_thread_reply(window, cx);
            }
        })
        .detach();

        // 服务器设置「概览」的两个输入框都按 Enter 保存。
        cx.subscribe_in(&server_name_edit, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.save_server_overview(cx);
            }
        })
        .detach();

        cx.subscribe_in(&server_desc_edit, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.save_server_overview(cx);
            }
        })
        .detach();

        // 昵称输入框按 Enter 保存（空值表示清除昵称）。
        cx.subscribe_in(&member_nick_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.save_member_nick(window, cx);
            }
        })
        .detach();

        // 角色名称输入框按 Enter 保存重命名。
        cx.subscribe_in(&role_name_edit, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.save_role_name(cx);
            }
        })
        .detach();

        // 自动审核：规则名回车新建规则，关键词回车添加到选中规则。
        cx.subscribe_in(
            &automod_name_edit,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.create_automod_rule(window, cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_keyword_edit,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.add_automod_keyword(window, cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_domains_edit,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_automod_config(cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_limit_edit,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_automod_config(cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_window_edit,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_automod_config(cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_schedule_from_edit,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_automod_schedule(cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_schedule_until_edit,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_automod_schedule(cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_daily_from_edit,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_automod_daily(cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &automod_daily_until_edit,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_automod_daily(cx);
                }
            },
        )
        .detach();

        cx.subscribe_in(
            &voice_transcript_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.save_voice_transcript(cx);
                }
            },
        )
        .detach();

        // 投票：选项框回车添加选项，问题框回车发起投票。
        cx.subscribe_in(
            &poll_option_edit,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.add_poll_option(window, cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &poll_question_edit,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.send_poll(window, cx);
                }
            },
        )
        .detach();

        // 日程：标题框回车创建活动。
        cx.subscribe_in(
            &event_title_edit,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                    this.create_event(window, cx);
                }
            },
        )
        .detach();

        cx.subscribe_in(&topic_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { secondary: false, .. }) {
                this.save_channel_topic(window, cx);
            }
        })
        .detach();

        let (net, auth_status) = match NetConfig::from_env() {
            Ok(config) if !config.demo => (Some(Arc::new(NetClient::spawn(config))), AuthStatus::Checking),
            _ => (None, AuthStatus::Demo),
        };
        let jump_dir = net
            .as_ref()
            .and_then(|client| client.config().session_file.parent().map(std::path::Path::to_path_buf));
        let notifier = terminal_notifier();
        let jump_helper = jump_dir.as_deref().and_then(setup_jump_helper);
        let (gateway_tx, gateway_rx) = async_channel::unbounded();

        let mut this = Self {
            view_mode: ViewMode::Server,
            servers: seed_servers(),
            active_server: 0,
            active_channel: "闲聊".into(),
            messages: seed_messages(),
            members: seed_members(),
            friends: seed_friends(),
            dm_conversations: seed_dm_conversations(),
            dm_messages: seed_dm_messages(),
            active_dm: None,
            composer,
            search,
            search_query: String::new(),
            inbox_search,
            inbox_query: String::new(),
            dm_search,
            dm_query: String::new(),
            editor,
            chat_list: gpui_kit::ListState::new(0, gpui_kit::ListAlignment::Bottom, px(800.)),
            chat_list_track: RefCell::new(ChatListTrack::default()),
            last_chat_scroll_item: 0,
            pending_chat_reveal: RefCell::new(None),
            collapsed: Vec::new(),
            collapsed_roles: Vec::new(),
            show_members: true,
            show_inbox: false,
            read_notifications: Vec::new(),
            inbox_filter: NotificationFilter::All,
            inbox_server_filter: None,
            cleared_notifications: Vec::new(),
            mic_on: true,
            push_to_talk: false,
            ptt_active: false,
            noise_suppression: true,
            echo_cancellation: true,
            auto_gain_control: true,
            headphones_on: true,
            notifications_on: true,
            emoji_picker_open: false,
            emoji_target: None,
            reply_to: None,
            reply_highlight: None,
            mention_prefix: None,
            emoji_prefix: None,
            emoji_candidates: Vec::new(),
            mention_candidates: Vec::new(),
            profile_target: None,
            menu_message: None,
            menu_message_point: None,
            show_pins: false,
            events: seed_events(),
            show_events: false,
            event_filter: EventFilter::All,
            selected_event: None,
            event_notice: None,
            show_event_create: false,
            event_title_edit,
            event_desc_edit,
            event_channel: "一般".into(),
            event_category: EventCategory::Community,
            event_starts_in: 60,
            event_duration: 60,
            group_dms: Vec::new(),
            group_messages: HashMap::new(),
            active_group: None,
            loaded_groups: Vec::new(),
            group_has_more: HashMap::new(),
            show_group_create: false,
            group_name_input,
            group_selected_ids: Vec::new(),
            group_notice: None,
            pending_group_open: None,
            show_appeal: false,
            appeal_server_id: String::new(),
            appeal_server_name: String::new(),
            appeal_reason_input,
            appeal_notice: None,
            server_appeals: Vec::new(),
            server_appeals_notice: None,
            show_group_info: false,
            group_rename_input,
            group_announcement_input,
            group_role_input,
            group_info_notice: None,
            group_call: None,
            group_call_connected: false,
            group_call_page: 0,
            slowmode_until: HashMap::new(),
            reminder_target: None,
            reminder_items: Vec::new(),
            group_invite_seconds: 0,
            group_call_invite: None,
            group_invite_ring: None,
            message_requests: seed_message_requests(),
            show_message_requests: false,
            message_request_filter: MessageRequestFilter::Pending,
            message_request_notice: None,
            forum_posts: seed_forum_posts(),
            forum_open: None,
            forum_sort: ForumSort::Recent,
            forum_query: String::new(),
            forum_search,
            show_forum_composer: false,
            forum_title_edit,
            forum_body_edit,
            forum_tag_edit,
            forum_tags_draft: Vec::new(),
            forum_reply_edit,
            forum_notice: None,
            bookmarks: seed_bookmarks(),
            show_bookmarks: false,
            bookmark_query: String::new(),
            bookmark_search,
            bookmark_notice: None,
            welcome_screens: seed_welcome_screens(),
            welcome_target: None,
            welcome_rule_agreed: false,
            welcome_selected: Vec::new(),
            welcome_joined: Vec::new(),
            boosts: seed_boosts(),
            boost_notice: None,
            voice_channel: None,
            auth_status,
            login_mode: LoginMode::Login,
            login_email,
            login_password,
            login_username,
            login_reset_token,
            login_new_password,
            login_notice: None,
            email_token_input,
            email_verify_notice: None,
            email_verified: false,
            support_subject,
            support_body,
            support_category: "bug".into(),
            support_notice: None,
            support_tickets: Vec::new(),
            service_status: None,
            service_sla: None,
            sla_days: 30,
            sla_notice: None,
            release_info: None,
            update_notice: None,
            update_downloading: false,
            update_checking: false,
            login_remember: false,
            login_busy: false,
            login_error: None,
            boot_message: String::new(),
            net,
            remote: RemoteIndex::default(),
            members_by_server: HashMap::new(),
            roles_by_server: HashMap::new(),
            permissions_by_server: HashMap::new(),
            gateway: None,
            gateway_tx,
            gateway_connected: false,
            gateway_retry_attempt: 0,
            gateway_retry_scheduled: false,
            last_event_id: None,
            loaded_channels: std::collections::HashSet::new(),
            typing_until: None,
            typing_name: None,
            last_typing_sent: None,
            structure_refreshing: false,
            pending_server_id: None,
            pending_channel: None,
            pending_forum_post: None,
            backend_notifications: Vec::new(),
            notification_has_more: false,
            notification_loading_more: false,
            automod_by_server: HashMap::new(),
            discovery_by_server: HashMap::new(),
            preview_channel_by_server: HashMap::new(),
            server_review_queue: Vec::new(),
            server_review_note,
            server_review_notice: None,
            ops_overview: None,
            ops_days: 7,
            ops_notice: None,
            audit_by_server: HashMap::new(),
            has_more_messages: HashMap::new(),
            dm_has_more: HashMap::new(),
            last_read_ids: HashMap::new(),
            scroll_memory: HashMap::new(),
            muted_notification_targets: Vec::new(),
            loading_older: false,
            loaded_dms: std::collections::HashSet::new(),
            my_status: UserStatus::Online,
            show_status_menu: false,
            me: seed_me(),
            account_name_input,
            account_username_input,
            account_email_input,
            account_bio_input,
            account_status_input,
            delete_password_input,
            show_delete_account: false,
            privacy_notice: None,
            show_report_message: false,
            report_message_id: String::new(),
            report_server_id: None,
            report_reason_input,
            report_detail_input,
            report_notice: None,
            server_reports: Vec::new(),
            reports_filter: "pending".into(),
            reports_notice: None,
            retention_message_days: 0,
            retention_attachment_days: 0,
            retention_audit_days: 0,
            retention_notice: None,
            legal_holds: Vec::new(),
            hold_kind: "message".into(),
            hold_target_input,
            hold_note_input,
            account_notice: None,
            editing_message: None,
            show_settings: false,
            settings_section: SettingsSection::Account,
            theme_choice: ThemeChoice::Dark,
            language: crate::i18n::Language::Zh,
            compact_messages: false,
            show_timestamps: true,
            notification_sound: true,
            desktop_notifications: true,
            mention_pings: true,
            dnd_enabled: false,
            dnd_start_hour: 22,
            dnd_end_hour: 8,
            dnd_days: 0b111_1111,
            show_emoji: true,
            input_volume: 80,
            output_volume: 100,
            show_create_server: false,
            show_create_channel: false,
            create_template: None,
            server_name_input,
            channel_name_input,
            create_channel_kind: "text".into(),
            friend_tab: FriendTab::Online,
            friend_requests: seed_friend_requests(),
            friend_notice: None,
            blocked_users: Vec::new(),
            add_friend_input,
            friend_groups: seed_friend_groups(),
            collapsed_groups: Vec::new(),
            friend_group_menu: None,
            friend_group_picker: None,
            show_create_group: false,
            show_rename_group: false,
            rename_group_source: String::new(),
            group_input,
            channel_menu: None,
            show_channel_perms: false,
            channel_perm_channel: String::new(),
            channel_perm_channel_id: String::new(),
            channel_perm_role: None,
            channel_perm_states: HashMap::new(),
            channel_perm_notice: None,
            channel_perm_preview: None,
            channel_perm_previewing: false,
            channel_perm_batch_open: false,
            channel_perm_batch_selected: Vec::new(),
            show_member_perms: false,
            member_perm_name: String::new(),
            member_perm_data: None,
            member_perm_notice: None,
            show_edit_topic: false,
            edit_topic_target: String::new(),
            topic_input,
            show_server_menu: false,
            server_notify_page: false,
            show_invite: false,
            invite_input,
            category_menu: None,
            show_rename_category: false,
            show_create_category: false,
            rename_category_source: String::new(),
            category_input,
            create_channel_category: None,
            attachment_drafts: Vec::new(),
            show_attachment_picker: false,
            pending_uploads: Vec::new(),
            upload_error: None,
            failed_uploads: HashMap::new(),
            pending_dm_messages: Vec::new(),
            upload_jobs: Vec::new(),
            upload_ticker: false,
            jump_request: None,
            jump_helper,
            jump_dir: jump_dir.clone(),
            notifier,
            stickers: seed_stickers(),
            sticker_pack: sticker_packs().first().copied().unwrap_or("日常"),
            sticker_packs: sticker_packs(),
            show_sticker_picker: false,
            gifs: seed_gifs(),
            gif_categories: gif_categories(),
            gif_category: "热门",
            gif_query: String::new(),
            show_gif_picker: false,
            gif_search,
            show_poll_composer: false,
            show_schedule: false,
            schedule_pending: Vec::new(),
            schedule_notice: None,
            schedule_loading: false,
            schedule_backup: None,
            schedule_custom_input,
            poll_question_edit,
            poll_option_edit,
            poll_options_draft: Vec::new(),
            poll_multiple: false,
            show_server_settings: false,
            server_settings_section: ServerSettingsSection::Overview,
            server_name_edit,
            server_desc_edit,
            command_name_edit,
            command_response_edit,
            commands_notice: None,
            bots_by_server: HashMap::new(),
            webhooks_by_server: HashMap::new(),
            bot_name_edit,
            webhook_name_edit,
            webhook_channel: None,
            bot_secret: None,
            webhook_secret: None,
            integrations_notice: None,
            event_subscriptions: Vec::new(),
            eventsub_url_input,
            eventsub_secret_input,
            eventsub_notice: None,
            developer_apps: Vec::new(),
            dev_app_name_input,
            dev_app_description_input,
            dev_app_website_input,
            dev_app_category: "utility".into(),
            dev_app_permissions: vec![
                "SEND_MESSAGES".into(),
                "READ_MESSAGE_HISTORY".into(),
                "EMBED_LINKS".into(),
            ],
            dev_app_notice: None,
            dev_app_secret: None,
            dev_analytics: None,
            dev_analytics_app: None,
            dev_analytics_days: 7,
            dev_analytics_notice: None,
            app_review_queue: Vec::new(),
            app_review_note,
            app_review_notice: None,
            security_sessions: Vec::new(),
            security_audit: Vec::new(),
            security_notice: None,
            twofa_enabled: false,
            twofa_secret: None,
            recovery_codes: Vec::new(),
            twofa_code_edit,
            old_password_edit,
            new_password_edit,
            server_emojis: vec![
                "🎨", "🚀", "🔥", "✅", "👀", "🦀", "🎧", "🎮", "🍜", "🌙", "💡", "🐧",
            ],
            removed_server_emojis: Vec::new(),
            server_emoji_cache: HashMap::new(),
            emoji_images: BoundedCache::new(256),
            image_loading: RefCell::new(std::collections::HashSet::new()),
            emoji_notice: None,
            catalog_loaded: false,
            roles: seed_roles(),
            selected_role: None,
            role_name_edit,
            role_icon_edit,
            role_notice: None,
            role_permissions: seed_permissions(),
            permission_notice: None,
            automod_rules: seed_automod_rules(),
            selected_automod: None,
            automod_name_edit,
            automod_keyword_edit,
            automod_domains_edit,
            automod_limit_edit,
            automod_window_edit,
            automod_schedule_from_edit,
            automod_schedule_until_edit,
            automod_daily_from_edit,
            automod_daily_until_edit,
            automod_holidays: Vec::new(),
            automod_holiday_date_edit,
            automod_holiday_name_edit,
            oncall_user_id: None,
            oncall_user_name: String::new(),
            oncall_note: String::new(),
            oncall_note_edit,
            oncall_shifts: Vec::new(),
            oncall_calendar: None,
            oncall_history: Vec::new(),
            oncall_history_has_more: false,
            oncall_history_offset: 0,
            oncall_history_user: None,
            oncall_stats: None,
            oncall_trend: None,
            oncall_health: None,
            oncall_stats_days: 30,
            oncall_view: "list".into(),
            oncall_source: String::new(),
            oncall_shift_start_edit,
            oncall_shift_end_edit,
            automod_admin_notice: None,
            automod_notice: None,
            voice_notice: None,
            invites: seed_invites(),
            invite_channel: String::new(),
            invite_expiry: InviteExpiry::OneDay,
            invite_max_uses: 0,
            invite_copied_code: None,
            bans: seed_bans(),
            member_search,
            member_filter: MemberFilter::All,
            show_member_nick: false,
            member_nick_target: String::new(),
            member_nick_input,
            audit: seed_audit(),
            audit_filter: None,
            audit_export_notice: None,
            permission_changes: Vec::new(),
            permission_change_notice: None,
            permission_template_notice: None,
            permission_templates: Vec::new(),
            permission_template_name_edit,
            permission_template_diff: None,
            show_voice_room: false,
            voice_participants: Vec::new(),
            voice_room: None,
            voice_channel_id: None,
            voice_autojoin_done: false,
            voice_joining: false,
            voice_can_moderate: false,
            soundboard_sounds: Vec::new(),
            soundboard_open: false,
            soundboard_notice: None,
            voice_recorder: None,
            stage_data: None,
            stage_notice: None,
            stage_my_role: None,
            voice_preview: None,
            voice_upload: None,
            voice_playback: None,
            voice_playlist: Vec::new(),
            voice_manager_open: false,
            voice_manager_selected: std::collections::HashSet::new(),
            voice_transcribing: Vec::new(),
            translating: Vec::new(),
            voice_keyboard_target: None,
            voice_playback_rate: 1.0,
            voice_record_started: None,
            voice_record_seconds: 0,
            voice_record_levels: Vec::new(),
            voice_transcript_target: None,
            voice_tag_target: None,
            voice_transcript_input,
            bot_apps: Vec::new(),
            bot_app_search,
            bot_app_category: "all".into(),
            installed_bot_apps: std::collections::HashSet::new(),
            invite_analytics: None,
            voice_devices: None,
            voice_input_device: None,
            voice_output_device: None,
            voice_device_note: None,
            voice_cameras: None,
            voice_camera_device: None,
            voice_camera_quality: crate::voice::CameraQuality::Standard,
            voice_camera_actual: None,
            voice_camera_note: None,
            video_frames: HashMap::new(),
            remote_video_status: None,
            video_focus: None,
            pending_jump: None,
            call_history: Vec::new(),
            show_call_history: false,
            commands_by_server: HashMap::new(),
            command_usage_range: CommandUsageRange::All,
            command_query: None,
            call_ring: None,
            voice_camera_on: false,
            voice_screen_on: false,
            screen_paused: false,
            screen_target_last: None,
            screen_targets: Vec::new(),
            screen_picker_open: false,
            screen_picker_note: None,
            active_speakers: Vec::new(),
            voice_stats: None,
            voice_audio_processing: None,
            pip_position: (0.82, 0.76),
            voice_handle: None,
            dm_call: None,
            discover_servers: seed_discover_servers(),
            discover_recommended: Vec::new(),
            discover_detail: None,
            discover_search,
            discover_filter: String::new(),
            discover_category: None,
            discover_has_more: false,
            discover_loading: false,
            member_menu: None,
            show_search_center: false,
            search_center_input,
            search_center_query: String::new(),
            search_scope: SearchScope::CurrentServer,
            search_results: Vec::new(),
            search_has_more: false,
            search_loading_more: false,
            search_filters: SearchFilters::default(),
            show_help_center: false,
            help_input,
            help_query: String::new(),
            help_category: None,
            help_article: None,
            help_articles: seed_help_articles(),
            help_categories: help_categories(),
            forward_source: None,
            show_forward: false,
            forward_search,
            forward_query: String::new(),
            forward_notice: None,
            attachment_preview: None,
            attachment_notice: None,
            voice_download_notice: None,
            voice_download: None,
            export_notice: None,
            read_receipts: None,
            edit_history: None,
            threads: seed_threads(),
            show_thread: false,
            thread_root: None,
            thread_input,
            show_quick_switcher: false,
            quick_search,
            quick_query: String::new(),
            quick_selected: 0,
            mention_cursor: None,
            root_focus,
            drafts: HashMap::new(),
            current_session: String::new(),
            saved_json: String::new(),
            persist_note: None,
            preferences_notice: None,
            appearance_sub: None,
            pending_theme: None,
            saved_preferences_json: String::new(),
        };
        // 让输入框在首个会话就归属正确的键，默认频道草稿也能被保存。
        this.current_session = this.session_key();
        this.sync_invite_channel();
        if let Some(dir) = jump_dir.clone() {
            let (jump_tx, jump_rx) = async_channel::unbounded::<String>();
            let request_path = dir.join("jump-request");
            std::thread::spawn(move || {
                loop {
                    if let Ok(content) = std::fs::read_to_string(&request_path) {
                        let target = content.trim().to_string();
                        let _ = std::fs::remove_file(&request_path);
                        if !target.is_empty() {
                            let _ = jump_tx.send_blocking(target);
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_millis(400));
                }
            });
            cx.spawn(async move |this, cx| {
                while let Ok(target) = jump_rx.recv().await {
                    let _ = this.update(cx, |app, cx| {
                        app.jump_request = Some(target);
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        // 系统外观变化（如日落切换深色）时，仅「跟随系统」主题需要重新应用色板。
        let weak = cx.entity().downgrade();
        this.appearance_sub = Some(window.observe_window_appearance(move |window, cx| {
            let _ = weak.update(cx, |app, cx| {
                if app.theme_choice == ThemeChoice::System {
                    app.set_theme(ThemeChoice::System, window, cx);
                    cx.notify();
                }
            });
        }));
        // 有本地快照就覆盖种子数据；没有则以种子数据启动并立即记一次基线。
        this.restore_state(window, cx);
        if this.auth_status == AuthStatus::Checking {
            this.check_health(cx);
        }
        this.start_event_loop(gateway_rx, cx);
        window.focus(&this.root_focus, cx);
        this
    }

    // -----------------------------------------------------------------------
    // 会话索引与消息访问
    // -----------------------------------------------------------------------

    /// 当前服务器频道的 `服务器/频道` 键。
    pub(crate) fn active_key(&self) -> String {
        format!(
            "{}/{}",
            self.servers[self.active_server].name, self.active_channel
        )
    }

    /// 输入框内容归属的会话键：频道「服务器/频道」、私信「dm:好友」，其他视图为空（不保留草稿）。
    pub(crate) fn session_key(&self) -> String {
        match self.view_mode {
            ViewMode::Server => self.active_key(),
            ViewMode::DirectMessage => match &self.active_group {
                Some(group_id) => format!("group:{group_id}"),
                None => format!("dm:{}", self.active_dm.as_deref().unwrap_or("")),
            },
            ViewMode::Friends | ViewMode::Discover => String::new(),
        }
    }

    /// 切换会话前调用：把输入框现有文本与待发附件存入旧会话（current_session 尚未更新）。
    /// 内容为空则删除该会话草稿，避免侧栏出现空草稿标记。
    fn save_draft(&mut self, cx: &mut Context<Self>) {
        let key = self.current_session.clone();
        if key.is_empty() {
            return;
        }
        let text = self.composer.read(cx).value().trim().to_string();
        let attachment = self.attachment_drafts.first().cloned();
        self.attachment_drafts.clear();
        self.pending_uploads.clear();
        if text.is_empty() && attachment.is_none() {
            self.drafts.remove(&key);
        } else {
            self.drafts
                .insert(key.clone(), MessageDraft { text: text.clone(), attachment });
        }
        // 同步到服务端，供其他设备读取（附件是本地路径，不跨设备）
        if self.is_online()
            && let Some(scope) = self.scope_for_session(&key)
            && let Some(net) = self.net.clone()
        {
            cx.spawn(async move |this, cx| {
                let _ = net.execute(api::save_draft(&scope, &text), true).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
        }
    }

    /// 会话键（服务器/频道、dm:好友）→ 服务端草稿 scope（channel:<id> / dm:<id>）。
    fn scope_for_session(&self, key: &str) -> Option<String> {
        if let Some(id) = self.remote.channels.get(key) {
            return Some(format!("channel:{id}"));
        }
        if let Some(friend) = key.strip_prefix("dm:")
            && let Some(id) = self.remote.dms.get(friend)
        {
            return Some(format!("dm:{id}"));
        }
        None
    }

    /// 服务端 scope → 本地会话键。
    fn session_key_for_scope(&self, scope: &str) -> Option<String> {
        if let Some(id) = scope.strip_prefix("channel:") {
            return self
                .remote
                .channels
                .iter()
                .find(|(_, value)| value.as_str() == id)
                .map(|(key, _)| key.clone());
        }
        if let Some(id) = scope.strip_prefix("dm:") {
            return self
                .remote
                .dms
                .iter()
                .find(|(_, value)| value.as_str() == id)
                .map(|(key, _)| key.clone());
        }
        None
    }

    /// 首屏同步后拉取跨设备草稿；本地正在输入的会话不覆盖。
    fn sync_drafts_from_server(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::DraftDto>>(api::drafts(), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                let Ok(rows) = result else {
                    return;
                };
                for row in rows {
                    let Some(key) = app.session_key_for_scope(&row.scope) else {
                        continue;
                    };
                    if key == app.current_session {
                        continue;
                    }
                    if row.content.trim().is_empty() {
                        app.drafts.remove(&key);
                    } else {
                        app.drafts.insert(
                            key,
                            MessageDraft {
                                text: row.content,
                                attachment: None,
                            },
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 切换会话后调用：更新归属键并恢复该会话草稿。
    fn load_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.session_key();
        self.current_session = key.clone();
        let draft = if key.is_empty() {
            None
        } else {
            self.drafts.get(&key).cloned()
        };
        let text = draft.as_ref().map(|d| d.text.clone()).unwrap_or_default();
        self.attachment_drafts = draft.and_then(|d| d.attachment).into_iter().collect();
        // set_value 不发 Change 事件，不会触发 @提及刷新，这里静默恢复即可。
        self.composer
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    /// 侧栏草稿标记判定：指定会话键是否存在非空草稿。
    pub(crate) fn has_draft(&self, key: &str) -> bool {
        !key.is_empty() && self.drafts.contains_key(key)
    }

    /// 当前服务器某频道是否有草稿。
    pub(crate) fn channel_has_draft(&self, name: &str) -> bool {
        self.has_draft(&format!("{}/{}", self.servers[self.active_server].name, name))
    }

    /// 某好友私信是否有草稿。
    pub(crate) fn dm_has_draft(&self, friend: &str) -> bool {
        self.has_draft(&format!("dm:{friend}"))
    }

    /// 当前服务器的借用引用，供视图读取名称/徽标。
    pub(crate) fn active_server_ref(&self) -> &crate::data::Server {
        &self.servers[self.active_server]
    }

    /// 当前会话主题（频道用 topic，私信用好友名）。
    pub(crate) fn active_topic(&self) -> String {
        if self.view_mode == ViewMode::DirectMessage {
            if let Some(group) = self
                .active_group
                .as_ref()
                .and_then(|id| self.group_dms.iter().find(|group| &group.id == id))
            {
                return format!("{} 位成员", group.members.len());
            }
            return format!("与 {} 的私信", self.active_dm.as_deref().unwrap_or(""));
        }
        for category in &self.servers[self.active_server].categories {
            for channel in &category.channels {
                if channel.name == self.active_channel {
                    return channel.topic.clone();
                }
            }
        }
        String::new()
    }

    /// 当前会话的消息列表（克隆，供视图只读渲染）。
    pub(crate) fn current_messages(&self) -> Vec<Message> {
        match self.view_mode {
            ViewMode::Server => self
                .messages
                .get(&self.active_key())
                .cloned()
                .unwrap_or_default(),
            ViewMode::DirectMessage => self
                .active_dm
                .as_ref()
                .and_then(|name| self.dm_messages.get(name).cloned())
                .unwrap_or_default(),
            ViewMode::Friends | ViewMode::Discover => Vec::new(),
        }
    }

    /// 同步虚拟列表条数：会话切换重置；首尾变化用 splice 保持滚动锚点。
    pub(crate) fn sync_chat_list(&self, key: &str, first: &str, last: &str, count: usize) {
        let mut track = self.chat_list_track.borrow_mut();
        if track.key != key {
            self.chat_list.reset(count);
            *track = ChatListTrack {
                key: key.to_string(),
                first: first.to_string(),
                last: last.to_string(),
                len: count,
            };
            return;
        }
        if track.len == count && track.first == first && track.last == last {
            return;
        }
        let old_len = track.len;
        if count == old_len && track.first == first && track.last != last {
            if count > 0 {
                self.chat_list.splice(count - 1..count, 1);
            }
        } else if count > old_len && track.first == first {
            self.chat_list.splice(old_len..old_len, count - old_len);
        } else if count > old_len && track.last == last {
            self.chat_list.splice(0..0, count - old_len);
        } else if count < old_len && track.last == last {
            self.chat_list.splice(0..(old_len - count), 0);
        } else {
            self.chat_list.reset(count);
        }
        *track = ChatListTrack {
            key: key.to_string(),
            first: first.to_string(),
            last: last.to_string(),
            len: count,
        };
    }

    /// 当前会话消息的只读切片：渲染与滚动定位每帧都要用，避免复制整个列表。
    pub(crate) fn current_messages_slice(&self) -> &[Message] {
        match self.view_mode {
            ViewMode::Server => self
                .messages
                .get(&self.active_key())
                .map(Vec::as_slice)
                .unwrap_or(&[]),
            ViewMode::DirectMessage => match &self.active_group {
                Some(group_id) => self
                    .group_messages
                    .get(group_id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
                None => self
                    .active_dm
                    .as_ref()
                    .and_then(|name| self.dm_messages.get(name))
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            },
            ViewMode::Friends | ViewMode::Discover => &[],
        }
    }

    /// 当前会话消息的可变引用。
    fn current_messages_mut(&mut self) -> Option<&mut Vec<Message>> {
        match self.view_mode {
            ViewMode::Server => {
                let key = self.active_key();
                self.messages.get_mut(&key)
            }
            ViewMode::DirectMessage => match &self.active_group {
                Some(group_id) => self.group_messages.get_mut(group_id),
                None => self
                    .active_dm
                    .as_ref()
                    .and_then(|name| self.dm_messages.get_mut(name)),
            },
            ViewMode::Friends | ViewMode::Discover => None,
        }
    }

    /// 当前会话标题。
    pub(crate) fn session_title(&self) -> String {
        match self.view_mode {
            ViewMode::Server => self.active_channel.clone(),
            ViewMode::DirectMessage => match &self.active_group {
                Some(group_id) => self
                    .group_dms
                    .iter()
                    .find(|group| &group.id == group_id)
                    .map(|group| group.name.clone())
                    .unwrap_or_else(|| "群组私信".into()),
                None => self.active_dm.clone().unwrap_or_default(),
            },
            ViewMode::Friends => "好友".into(),
            ViewMode::Discover => "探索".into(),
        }
    }

    /// 当前会话是否为私信。
    pub(crate) fn is_dm(&self) -> bool {
        self.view_mode == ViewMode::DirectMessage
    }

    pub(crate) fn active_group_member_count(&self) -> usize {
        self.active_group
            .as_ref()
            .and_then(|id| self.group_dms.iter().find(|group| &group.id == id))
            .map(|group| group.members.len())
            .unwrap_or(0)
    }

    pub(crate) fn is_group(&self) -> bool {
        self.view_mode == ViewMode::DirectMessage && self.active_group.is_some()
    }

    /// 当前私信好友的在线状态。
    pub(crate) fn active_dm_online(&self) -> bool {
        self.active_dm
            .as_ref()
            .and_then(|name| self.friends.iter().find(|f| f.name == name.as_str()))
            .map(|f| f.online)
            .unwrap_or(false)
    }

    /// 按名字聚合资料卡信息（角色取自成员身上的 `role`）。
    pub(crate) fn profile_info(&self, display: &'static str) -> ProfileInfo {
        let base = base_name(display);
        let friend = self.friends.iter().find(|f| f.name == base);
        let member = self.members.iter().find(|m| base_name(m.name) == base);

        let color = friend.map(|f| f.color).or_else(|| member.map(|m| m.color)).unwrap_or(palette::accent());
        let online = friend
            .map(|f| f.online)
            .or_else(|| member.map(|m| m.online))
            .unwrap_or(false);
        let activity = friend
            .map(|f| f.activity)
            .or_else(|| {
                member
                    .map(|m| m.custom_status)
                    .filter(|status| !status.is_empty())
            })
            .unwrap_or(if online { "正在使用 GPUI Kit" } else { "离线" });
        let role = member.and_then(|m| m.role).unwrap_or("成员");

        ProfileInfo {
            name: base,
            color,
            online,
            activity,
            role,
        }
    }

    /// 角色名对应的颜色；角色表里找不到时给默认强调色。
    pub(crate) fn role_color(&self, name: &str) -> u32 {
        self.roles
            .iter()
            .find(|role| role.name == name)
            .map(|role| role.color)
            .unwrap_or(palette::accent())
    }

    /// 按角色聚合成员栏：顺序跟随角色表（角色表即层级），再补「在线」「离线」兜底组。
    /// 空角色不出现在成员栏（但仍可以在服务器设置里管理）。
    pub(crate) fn member_groups(&self) -> Vec<MemberGroup> {
        let mut groups: Vec<MemberGroup> = Vec::new();

        for role in &self.roles {
            let member_indices: Vec<usize> = self
                .members
                .iter()
                .enumerate()
                .filter(|(_, member)| member.role == Some(role.name.as_str()))
                .map(|(index, _)| index)
                .collect();
            if member_indices.is_empty() {
                continue;
            }
            groups.push(MemberGroup {
                title: role.name.clone(),
                color: role.color,
                icon: role.icon.clone(),
                key: format!("role-{}", role.name),
                member_indices,
            });
        }

        // 无角色成员按在线状态归入兜底组。
        let online: Vec<usize> = self
            .members
            .iter()
            .enumerate()
            .filter(|(_, member)| member.online && member.role.is_none())
            .map(|(index, _)| index)
            .collect();
        let offline: Vec<usize> = self
            .members
            .iter()
            .enumerate()
            .filter(|(_, member)| !member.online && member.role.is_none())
            .map(|(index, _)| index)
            .collect();

        if !online.is_empty() {
            groups.push(MemberGroup {
                title: "在线".into(),
                color: palette::text_muted(),
                icon: String::new(),
                key: "role-online".into(),
                member_indices: online,
            });
        }
        if !offline.is_empty() {
            groups.push(MemberGroup {
                title: "离线".into(),
                color: palette::text_dim(),
                icon: String::new(),
                key: "role-offline".into(),
                member_indices: offline,
            });
        }

        groups
    }

    /// 切换成员栏角色分组的折叠状态。
    pub(crate) fn toggle_role_group(&mut self, key: String) {
        if let Some(pos) = self.collapsed_roles.iter().position(|k| k == &key) {
            self.collapsed_roles.remove(pos);
        } else {
            self.collapsed_roles.push(key);
        }
    }

    // -----------------------------------------------------------------------
    // 收件箱 / 通知中心
    // -----------------------------------------------------------------------

    /// 通知的唯一 key（用于已读/清除判定）：优先用服务端 ID，本地聚合用目标标识。
    fn notification_key(notification: &Notification) -> String {
        if !notification.id.is_empty() {
            return format!("id:{}", notification.id);
        }
        match &notification.target {
            NotificationTarget::Channel { server, channel } => {
                format!("channel:{server}:{channel}")
            }
            NotificationTarget::Dm(friend) => format!("dm:{friend}"),
            NotificationTarget::Group { id, .. } => format!("group:{id}"),
            NotificationTarget::Friends => "friends".into(),
        }
    }

    /// 静音使用的目标 key：频道带上服务器名，避免服务器顺序变化后误静音。
    fn notification_target_key(&self, notification: &Notification) -> String {
        match &notification.target {
            NotificationTarget::Channel { server, channel } => {
                let server_name = self
                    .servers
                    .get(*server)
                    .map(|item| item.name.clone())
                    .unwrap_or_else(|| format!("server-{server}"));
                format!("channel:{server_name}:{channel}")
            }
            NotificationTarget::Dm(friend) => format!("dm:{friend}"),
            NotificationTarget::Group { id, .. } => format!("group:{id}"),
            NotificationTarget::Friends => "friends".into(),
        }
    }

    /// 静音来源的展示名。
    pub(crate) fn muted_target_label(&self, key: &str) -> String {
        if key == "friends" {
            return "好友请求".into();
        }
        if let Some(rest) = key.strip_prefix("channel:")
            && let Some((server, channel)) = rest.split_once(':')
        {
            return format!("{server} / #{channel}");
        }
        if let Some(friend) = key.strip_prefix("dm:") {
            return format!("@{friend}");
        }
        key.to_string()
    }

    /// 静音某条通知所属的来源（频道/私信/好友请求）。
    pub(crate) fn mute_notification(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(notification) = self.notifications().get(index).cloned() else {
            return;
        };
        let key = self.notification_target_key(&notification);
        let label = self.muted_target_label(&key);
        if !self.muted_notification_targets.contains(&key) {
            self.muted_notification_targets.push(key);
            self.persist_notification_mutes();
            self.automod_notice = Some(format!("已静音：{label}"));
        }
        cx.notify();
    }

    /// 取消静音某个来源。
    pub(crate) fn unmute_notification_target(
        &mut self,
        key: String,
        cx: &mut Context<Self>,
    ) {
        let label = self.muted_target_label(&key);
        if let Some(position) = self
            .muted_notification_targets
            .iter()
            .position(|item| *item == key)
        {
            self.muted_notification_targets.remove(position);
            self.persist_notification_mutes();
            self.automod_notice = Some(format!("已取消静音：{label}"));
        }
        cx.notify();
    }

    /// 服务端通知类型字符串 → 本地来源类型。
    fn backend_notification_kind(kind: &str) -> NotificationKind {
        match kind {
            "mention" => NotificationKind::Mention,
            "dm" => NotificationKind::Dm,
            "friend_request" => NotificationKind::FriendRequest,
            "report" | "system" => NotificationKind::System,
            _ => NotificationKind::UnreadChannel,
        }
    }

    /// 把服务端通知的目标 ID 解析成本地可跳转的目标。
    fn backend_notification_target(
        &self,
        target_kind: &str,
        target_id: &str,
        title: &str,
    ) -> NotificationTarget {
        match target_kind {
            "channel" => self
                .remote
                .channels
                .iter()
                .find(|(_, id)| id.as_str() == target_id)
                .and_then(|(key, _)| key.split_once('/'))
                .and_then(|(server, channel)| {
                    self.servers
                        .iter()
                        .position(|candidate| candidate.name == server)
                        .map(|server| NotificationTarget::Channel {
                            server,
                            channel: channel.to_string(),
                        })
                })
                .unwrap_or(NotificationTarget::Friends),
            // 私信通知的 title 是发送者显示名，直接用于打开会话。
            "dm" => NotificationTarget::Dm(title.to_string()),
            "group" => NotificationTarget::Group {
                id: target_id.to_string(),
            },
            _ => NotificationTarget::Friends,
        }
    }

    /// 单条服务端通知 → 本地通知（含目标解析与时间展示）。
    fn notification_from_dto(&self, item: &crate::net::dto::NotificationDto) -> Notification {
        let target =
            self.backend_notification_target(&item.target_kind, &item.target_id, &item.title);
        Notification {
            id: item.id.clone(),
            kind: Self::backend_notification_kind(&item.kind),
            title: item.title.clone(),
            body: item.body.clone(),
            time: hydrate::short_time(&item.created_at),
            created_at: item.created_at.clone(),
            color: 0x5865f2,
            read: item.read,
            target,
        }
    }

    /// 用服务端返回的通知重建收件箱（启动同步与实时刷新共用）。
    pub(crate) fn ingest_backend_notifications(
        &mut self,
        items: Vec<crate::net::dto::NotificationDto>,
    ) {
        let mapped: Vec<Notification> = items
            .iter()
            .map(|item| self.notification_from_dto(item))
            .collect();
        self.backend_notifications = mapped;
    }

    /// 加载更早的通知（游标为当前列表最后一条的服务端 id）。
    pub(crate) fn load_more_notifications(&mut self, cx: &mut Context<Self>) {
        if !self.notification_has_more
            || self.notification_loading_more
            || !self.is_online()
        {
            return;
        }
        let Some(before) = self
            .backend_notifications
            .last()
            .map(|notification| notification.id.clone())
            .filter(|id| !id.is_empty())
        else {
            self.notification_has_more = false;
            cx.notify();
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.notification_loading_more = true;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::NotificationPageDto>(
                    api::notifications_before(&before),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.notification_loading_more = false;
                if let Ok(page) = result {
                    app.notification_has_more = page.has_more;
                    let mut seen: std::collections::HashSet<String> = app
                        .backend_notifications
                        .iter()
                        .map(|notification| notification.id.clone())
                        .collect();
                    let mut additions = Vec::new();
                    for item in &page.items {
                        if item.id.is_empty() || !seen.insert(item.id.clone()) {
                            continue;
                        }
                        additions.push(app.notification_from_dto(item));
                    }
                    app.backend_notifications.extend(additions);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 从未读频道、未读私信、收到的好友请求与 @提及 聚合通知列表。
    pub(crate) fn notifications(&self) -> Vec<Notification> {
        let items = if !self.backend_notifications.is_empty() {
            self.backend_notifications.clone()
        } else {
            self.aggregated_notifications()
        };
        items
            .into_iter()
            .filter(|n| !self.cleared_notifications.contains(&Self::notification_key(n)))
            .filter(|n| {
                !self
                    .muted_notification_targets
                    .contains(&self.notification_target_key(n))
            })
            .collect()
    }

    /// 本地演示数据聚合出的通知（无后端或后端为空时回退）。
    fn aggregated_notifications(&self) -> Vec<Notification> {
        let mut items: Vec<Notification> = Vec::new();

        // @提及：扫描所有会话消息中含 @已知好友 的文本。
        let scan_mentions = |key: &str, target: &NotificationTarget, fallback_color: u32| {
            let mut found: Vec<Notification> = Vec::new();
            for message in self.messages.get(key).into_iter().flatten() {
                for token in message.text.split_whitespace() {
                    if let Some(mention) = token.strip_prefix('@') {
                        if self.resolve_mention(mention).is_some() {
                            found.push(Notification {
                                id: String::new(),
                                kind: NotificationKind::Mention,
                                title: format!("{} 在消息中提到了你", message.author),
                                body: message.text.clone(),
                                time: message.time,
                                created_at: String::new(),
                                color: fallback_color,
                                read: false,
                                target: target.clone(),
                            });
                            break;
                        }
                    }
                }
            }
            found
        };

        for (server_index, server) in self.servers.iter().enumerate() {
            for category in &server.categories {
                for channel in &category.channels {
                    // 静音频道不进收件箱，也不产生 @提及通知（仍可正常翻消息）。
                    // 频道选「跟随服务器」时，继承服务器的默认级别一起判断。
                    let effective = match channel.notify {
                        NotifyLevel::Inherit => server.notify,
                        level => level,
                    };
                    if effective.is_muted() {
                        continue;
                    }
                    if channel.unread > 0 && channel.kind == ChannelKind::Text {
                        items.push(Notification {
                            id: String::new(),
                            kind: NotificationKind::UnreadChannel,
                            title: format!("#{} 有 {} 条未读消息", channel.name, channel.unread),
                            body: channel.topic.clone(),
                            time: "最近",
                            created_at: String::new(),
                            color: server.color,
                            read: false,
                            target: NotificationTarget::Channel {
                                server: server_index,
                                channel: channel.name.clone(),
                            },
                        });
                    }
                    let key = format!("{}/{}", server.name, channel.name);
                    let target = NotificationTarget::Channel {
                        server: server_index,
                        channel: channel.name.clone(),
                    };
                    items.extend(scan_mentions(&key, &target, server.color));
                }
            }
        }

        for conversation in &self.dm_conversations {
            if conversation.unread > 0 {
                items.push(Notification {
                    id: String::new(),
                    kind: NotificationKind::Dm,
                    title: format!("{} 发来 {} 条私信", conversation.friend, conversation.unread),
                    body: conversation.preview.to_string(),
                    time: "最近",
                    created_at: String::new(),
                    color: conversation.color,
                    read: false,
                    target: NotificationTarget::Dm(conversation.friend.to_string()),
                });
            }
        }

        for request in self.friend_requests.iter().filter(|r| r.incoming) {
            items.push(Notification {
                id: String::new(),
                kind: NotificationKind::FriendRequest,
                title: format!("{} 想添加你为好友", request.name),
                body: "前往好友页处理请求".into(),
                time: "最近",
                created_at: String::new(),
                color: request.color,
                read: false,
                target: NotificationTarget::Friends,
            });
        }

        items
    }

    /// 通知是否已读：服务端已读状态或本地已读集合任一命中。
    pub(crate) fn notification_is_read(&self, notification: &Notification) -> bool {
        notification.read
            || self
                .read_notifications
                .contains(&Self::notification_key(notification))
    }

    /// 未读通知数量：服务端未读 + 本地未读集合。
    pub(crate) fn unread_notification_count(&self) -> usize {
        self.notifications()
            .iter()
            .filter(|n| !self.notification_is_read(n))
            .count()
    }

    /// 切换收件箱筛选。
    pub(crate) fn set_inbox_filter(
        &mut self,
        filter: NotificationFilter,
        cx: &mut Context<Self>,
    ) {
        self.inbox_filter = filter;
        cx.notify();
    }

    /// 清空收件箱搜索（输入框与过滤词同步）。
    pub(crate) fn clear_inbox_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.inbox_query.clear();
        self.inbox_search.update(cx, |input, cx| {
            input.set_value("", window, cx);
        });
        cx.notify();
    }

    /// 切换收件箱的服务器筛选（None 表示所有服务器）。
    pub(crate) fn set_inbox_server_filter(
        &mut self,
        server: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        self.inbox_server_filter = server;
        cx.notify();
    }

    /// 通知是否落在当前服务器筛选内；私信/好友通知只在「全部服务器」时显示。
    fn notification_in_server(&self, notification: &Notification) -> bool {
        target_matches_server(&notification.target, self.inbox_server_filter)
    }

    /// 打开/关闭收件箱面板。
    pub(crate) fn toggle_inbox(&mut self, cx: &mut Context<Self>) {
        self.show_inbox = !self.show_inbox;
        if self.show_inbox {
            self.inbox_server_filter = None;
            self.show_pins = false;
            self.show_events = false;
            self.show_message_requests = false;
            self.show_bookmarks = false;
            self.close_thread(); self.close_read_receipts(); self.close_edit_history();
            self.show_status_menu = false;
        }
        cx.notify();
    }

    /// 标记某条通知为已读（本地状态；服务端同步由 `sync_notification_read` 负责）。
    fn mark_notification_read(&mut self, notification: &Notification) {
        if !notification.id.is_empty()
            && let Some(item) = self
                .backend_notifications
                .iter_mut()
                .find(|item| item.id == notification.id)
        {
            item.read = true;
        }
        let key = Self::notification_key(notification);
        if !self.read_notifications.contains(&key) {
            self.read_notifications.push(key);
        }
    }

    /// 通知来自服务端时，把已读状态写回服务端，实现跨设备同步。
    fn sync_notification_read(&self, notification: &Notification, cx: &mut Context<Self>) {
        if notification.id.is_empty() {
            return;
        }
        let (Some(net), id) = (self.net.clone(), notification.id.clone()) else {
            return;
        };
        let ids = vec![id];
        cx.spawn(async move |this, cx| {
            let _ = net.execute(api::mark_notifications(&ids), true).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    /// 单条通知切换已读：已读 → 标为未读；未读 → 标为已读。
    pub(crate) fn toggle_notification_read(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(notification) = self.notifications().get(index).cloned() else {
            return;
        };
        if self.notification_is_read(&notification) {
            let key = Self::notification_key(&notification);
            self.read_notifications.retain(|item| item != &key);
            if !notification.id.is_empty()
                && let Some(item) = self
                    .backend_notifications
                    .iter_mut()
                    .find(|item| item.id == notification.id)
            {
                item.read = false;
            }
            if !notification.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                let ids = vec![notification.id.clone()];
                cx.spawn(async move |this, cx| {
                    let _ = net
                        .execute(api::mark_notifications_unread(&ids), true)
                        .await;
                    let _ = this.update(cx, |_, cx| cx.notify());
                })
                .detach();
            }
        } else {
            self.mark_notification_read(&notification);
            self.sync_notification_read(&notification, cx);
        }
        cx.notify();
    }

    /// 点击通知：按目标跳转会话并标记已读。
    pub(crate) fn open_notification(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {        let Some(notification) = self.notifications().get(index).cloned() else {
            return;
        };
        self.mark_notification_read(&notification);
        self.sync_notification_read(&notification, cx);
        self.show_inbox = false;
        match notification.target {
            NotificationTarget::Channel { server, channel } => {
                self.view_mode = ViewMode::Server;
                self.active_server = server;
                self.active_channel = channel;
                self.reset_session(window, cx);
            }
            NotificationTarget::Dm(friend) => self.open_dm(friend, window, cx),
            NotificationTarget::Group { id, .. } => self.open_group(id, window, cx),
            NotificationTarget::Friends => {
                self.view_mode = ViewMode::Friends;
                self.friend_tab = FriendTab::Pending;
                self.reset_session(window, cx);
            }
        }
        cx.notify();
    }

    /// 将全部当前通知标记为已读，并同步到服务端。
    pub(crate) fn mark_all_notifications_read(&mut self, cx: &mut Context<Self>) {
        let items: Vec<Notification> = self
            .notifications()
            .into_iter()
            .filter(|notification| self.notification_in_server(notification))
            .collect();
        let unread_backend_ids: Vec<String> = items
            .iter()
            .filter(|notification| !notification.read && !notification.id.is_empty())
            .map(|notification| notification.id.clone())
            .collect();
        for notification in &items {
            self.mark_notification_read(notification);
        }
        if let Some(net) = self.net.clone() {
            let mark_all = self.inbox_server_filter.is_none();
            if mark_all && !self.backend_notifications.is_empty() {
                cx.spawn(async move |this, cx| {
                    let _ = net.execute(api::mark_all_notifications(), true).await;
                    let _ = this.update(cx, |_, cx| cx.notify());
                })
                .detach();
            } else if !unread_backend_ids.is_empty() {
                cx.spawn(async move |this, cx| {
                    let _ = net.execute(api::mark_notifications(&unread_backend_ids), true).await;
                    let _ = this.update(cx, |_, cx| cx.notify());
                })
                .detach();
            }
        }
        cx.notify();
    }

    /// 清除已读通知（仅隐藏，不删除服务端记录；重新点开收件箱也不会立刻复活）。
    pub(crate) fn clear_read_notifications(&mut self, cx: &mut Context<Self>) {
        let items = self.notifications();
        let read_keys: Vec<String> = items
            .iter()
            .filter(|n| self.notification_is_read(n) && self.notification_in_server(n))
            .map(Self::notification_key)
            .collect();
        for key in read_keys {
            if !self.cleared_notifications.contains(&key) {
                self.cleared_notifications.push(key);
            }
        }
        cx.notify();
    }

    /// 解析 `@名字` 片段：仅当匹配已知好友/成员时返回其静态名，用于高亮与资料卡。
    pub(crate) fn resolve_mention(&self, token: &str) -> Option<&'static str> {
        if let Some(friend) = self.friends.iter().find(|f| f.name == token) {
            return Some(friend.name);
        }
        self.members
            .iter()
            .find(|m| base_name(m.name) == token)
            .map(|m| base_name(m.name))
    }

    /// 输入框内容变化时刷新 @补全：取末尾正在输入的 `@前缀` 匹配好友/成员基础名。
    fn refresh_mention(&mut self, cx: &mut Context<Self>) {
        let value = self.composer.read(cx).value().to_string();
        // 取最后一段以空白分隔的 token。
        let tail = value.rsplit(char::is_whitespace).next().unwrap_or("");

        let Some(prefix) = tail.strip_prefix('@') else {
            self.mention_prefix = None;
            self.mention_candidates.clear();
            cx.notify();
            return;
        };

        let lower = prefix.to_lowercase();
        let mut candidates: Vec<&'static str> = Vec::new();
        for friend in &self.friends {
            if !candidates.contains(&friend.name) {
                candidates.push(friend.name);
            }
        }
        for member in &self.members {
            let base = base_name(member.name);
            if !candidates.contains(&base) {
                candidates.push(base);
            }
        }
        candidates.retain(|name| name.to_lowercase().starts_with(&lower));

        self.mention_prefix = Some(prefix.to_string());
        self.mention_candidates = candidates;
        cx.notify();
    }

    /// 选中候选：把输入框末尾的 `@前缀` 替换成 `@完整名 `，并关闭补全。
    pub(crate) fn apply_mention(
        &mut self,
        name: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = self.composer.read(cx).value().to_string();
        let replaced = match value.rfind('@') {
            Some(pos) => {
                let mut next = value[..pos].to_string();
                next.push('@');
                next.push_str(name);
                next.push(' ');
                next
            }
            None => value,
        };
        self.composer
            .update(cx, |input, cx| input.set_value(replaced, window, cx));
        self.mention_prefix = None;
        self.mention_candidates.clear();
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 会话切换
    // -----------------------------------------------------------------------

    /// 清空搜索框并重置过滤条件。
    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_query.clear();
        self.search
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// 清空私信侧栏的搜索框与过滤词。
    pub(crate) fn clear_dm_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dm_query.clear();
        self.dm_search
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// 切换服务器，默认进入第一个分类的第一个频道。
    pub(crate) fn select_server(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.view_mode = ViewMode::Server;
        self.active_group = None;
        self.active_server = index;
        let server_name = self.servers[index].name.clone();
        if let Some(members) = self.members_by_server.get(&server_name) {
            self.members = members.clone();
        }
        if let Some(roles) = self.roles_by_server.get(&server_name) {
            self.roles = roles.clone();
        }
        if let Some(permissions) = self.permissions_by_server.get(&server_name) {
            self.role_permissions = permissions.clone();
        }
        if let Some(rules) = self.automod_by_server.get(&server_name) {
            self.automod_rules = rules.clone();
        }
        if let Some(entries) = self.audit_by_server.get(&server_name) {
            self.audit = entries.clone();
        }
        self.active_channel = self.first_text_channel().unwrap_or_default();
        self.sync_invite_channel();
        self.reset_session(window, cx);
        self.ensure_channel_loaded(cx);
        self.position_after_open(cx);
        self.refresh_channel_read_states(cx);
        if self.is_stage_view() {
            self.refresh_stage(cx);
        }
        self.refresh_server_emojis(cx);
        self.refresh_catalog(cx);
    }

    /// 切换当前服务器的频道。
    pub(crate) fn select_channel(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_channel == name && self.view_mode == ViewMode::Server {
            return;
        }
        self.view_mode = ViewMode::Server;
        self.active_channel = name;
        self.reset_session(window, cx);
        self.ensure_channel_loaded(cx);
        self.position_after_open(cx);
        self.refresh_channel_read_states(cx);
    }

    pub(crate) fn refresh_group_list(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::GroupDmDto>>(api::group_dms(), true)
                .await;
            if let Ok(rows) = result {
                let _ = this.update(cx, |app, cx| {
                    app.group_dms = rows;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn refresh_group_summary(&mut self, group_id: String, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::GroupDmDto>(api::group_dm(&group_id), true)
                .await;
            if let Ok(summary) = result {
                let _ = this.update(cx, |app, cx| {
                    if let Some(existing) =
                        app.group_dms.iter_mut().find(|item| item.id == summary.id)
                    {
                        *existing = summary;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// 打开群组私信：加载最近 50 条并标记已读。
    pub(crate) fn open_group(
        &mut self,
        group_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.view_mode = ViewMode::DirectMessage;
        if self
            .group_call_invite
            .as_ref()
            .is_some_and(|invite| invite.group_id == group_id)
        {
            self.group_call_invite = None;
            self.group_invite_ring = None;
        }
        self.active_group = Some(group_id.clone());
        self.active_dm = None;
        self.reset_session(window, cx);
        self.ensure_group_loaded(group_id.clone(), cx);
        self.position_after_open(cx);
        self.mark_group_read(group_id.clone(), cx);
        self.refresh_group_call(group_id, cx);
        cx.notify();
    }

    fn ensure_group_loaded(&mut self, group_id: String, cx: &mut Context<Self>) {
        if !self.is_online() || self.loaded_groups.contains(&group_id) {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.loaded_groups.push(group_id.clone());
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<PageDto<crate::net::dto::GroupMessageDto>>(
                    api::group_messages(&group_id, None, 50),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(page) => {
                    let mut messages: Vec<Message> = page
                        .items
                        .iter()
                        .map(|dto| {
                            let mut message = hydrate::group_message_from(dto);
                            if dto.author.id == app.remote.me_id {
                                message.author = "你";
                            }
                            message
                        })
                        .collect();
                    hydrate::resolve_reply_refs(&mut messages);
                    app.group_messages.insert(group_id.clone(), messages);
                    app.group_has_more.insert(group_id.clone(), page.has_more);
                    app.position_after_open(cx);
                    cx.notify();
                }
                Err(error) => {
                    app.loaded_groups.retain(|id| id != &group_id);
                    app.automod_notice = Some(format!("加载群组私信失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn mark_group_read(&mut self, group_id: String, cx: &mut Context<Self>) {
        if let Some(group) = self.group_dms.iter_mut().find(|group| group.id == group_id) {
            group.unread = 0;
        }
        if let Some(net) = self.net.clone() {
            cx.spawn(async move |_this, _cx| {
                let _ = net.execute(api::group_read(&group_id), true).await;
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn open_group_info(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(group) = self
            .active_group
            .as_ref()
            .and_then(|id| self.group_dms.iter().find(|group| &group.id == id))
        else {
            return;
        };
        let name = group.name.clone();
        let announcement = group.announcement.clone();
        self.show_group_info = true;
        self.group_info_notice = None;
        self.group_rename_input
            .update(cx, |input, cx| input.set_value(&name, window, cx));
        self.group_announcement_input
            .update(cx, |input, cx| input.set_value(&announcement, window, cx));
        self.group_role_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    pub(crate) fn close_group_info(&mut self, cx: &mut Context<Self>) {
        self.show_appeal = false;
        self.show_group_info = false;
        self.group_info_notice = None;
        cx.notify();
    }

    pub(crate) fn rename_active_group(&mut self, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let name = self.group_rename_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            self.group_info_notice = Some("名称不能为空".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::rename_group_dm(&group_id, &name), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) => "群名已更新".into(),
                    Err(error) => format!("修改失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 群主保存或清空群公告。
    pub(crate) fn save_group_announcement(&mut self, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let text = self
            .group_announcement_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.chars().count() > 1000 {
            self.group_info_notice = Some("群公告最多 1000 字".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        let me = self.remote.me_id.clone();
        if let Some(group) = self.group_dms.iter_mut().find(|group| group.id == group_id) {
            group.announcement = text.clone();
            group.announcement_by = if text.is_empty() { None } else { Some(me) };
        }
        self.group_info_notice = Some(if text.is_empty() {
            "正在清除群公告…".into()
        } else {
            "正在保存群公告…".into()
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::update_group_announcement(&group_id, &text), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) if text.is_empty() => "群公告已清除".into(),
                    Ok(_) => "群公告已保存".into(),
                    Err(error) => format!("公告保存失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn create_group_role(&mut self, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let name = self.group_role_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            self.group_info_notice = Some("角色名称不能为空".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::create_group_role(&group_id, &name, 0x99AAB5), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) => "角色已创建".into(),
                    Err(error) => format!("创建失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_group_role_permission(
        &mut self,
        role_id: String,
        flag: String,
        value: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let (manage, edit) = match flag.as_str() {
            "can_manage_members" => (Some(value), None),
            "can_edit_info" => (None, Some(value)),
            _ => (None, None),
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::update_group_role(&group_id, &role_id, manage, edit),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) => "角色权限已更新".into(),
                    Err(error) => format!("更新失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_group_role(&mut self, role_id: String, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::delete_group_role(&group_id, &role_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) => "角色已删除".into(),
                    Err(error) => format!("删除失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn cycle_group_member_role(
        &mut self,
        user_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(group) = self.group_dms.iter().find(|group| group.id == group_id) else {
            return;
        };
        let current = group
            .members
            .iter()
            .find(|member| member.id == user_id)
            .and_then(|member| member.custom_role_id.clone());
        let ids: Vec<String> = group.roles.iter().map(|role| role.id.clone()).collect();
        let next = match current.as_ref().and_then(|id| ids.iter().position(|item| item == id)) {
            None => ids.first().cloned(),
            Some(index) if index + 1 < ids.len() => Some(ids[index + 1].clone()),
            Some(_) => None,
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::assign_group_custom_role(&group_id, &user_id, next.as_deref()),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) => "成员标签已更新".into(),
                    Err(error) => format!("更新失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 群主切换群组权限位。
    pub(crate) fn set_group_permission(
        &mut self,
        flag: String,
        value: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        if let Some(group) = self.group_dms.iter_mut().find(|group| group.id == group_id) {
            match flag.as_str() {
                "admin_can_manage_members" => group.admin_can_manage_members = value,
                "admin_can_edit_info" => group.admin_can_edit_info = value,
                "members_can_add" => group.members_can_add = value,
                _ => {}
            }
        }
        let (manage, edit, add) = match flag.as_str() {
            "admin_can_manage_members" => (Some(value), None, None),
            "admin_can_edit_info" => (None, Some(value), None),
            "members_can_add" => (None, None, Some(value)),
            _ => (None, None, None),
        };
        self.group_info_notice = Some("正在更新群组权限…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::update_group_permissions(&group_id, manage, edit, add), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) => "群组权限已更新".into(),
                    Err(error) => format!("权限更新失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 群主设置或取消管理员。
    pub(crate) fn set_group_member_role(
        &mut self,
        user_id: String,
        role: String,
        cx: &mut Context<Self>,
    ) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let promote = role == "admin";
        if let Some(group) = self.group_dms.iter_mut().find(|group| group.id == group_id)
            && let Some(member) = group.members.iter_mut().find(|member| member.id == user_id)
        {
            member.role = role.clone();
        }
        self.group_info_notice = Some(if promote {
            "正在设置管理员…".into()
        } else {
            "正在取消管理员…".into()
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::set_group_member_role(&group_id, &user_id, &role), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) if promote => "已设为管理员".into(),
                    Ok(_) => "已取消管理员".into(),
                    Err(error) => format!("角色修改失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn add_group_member(&mut self, user_id: String, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::add_group_members(&group_id, &[user_id]), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.group_info_notice = Some(match result {
                    Ok(_) => "已添加成员".into(),
                    Err(error) => format!("添加失败：{}", error.user_message()),
                });
                app.refresh_group_list(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn remove_group_member(&mut self, user_id: String, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let me = self.remote.me_id.clone();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::remove_group_member(&group_id, &user_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Err(error) = &result {
                    app.group_info_notice =
                        Some(format!("操作失败：{}", error.user_message()));
                }
                if user_id == me {
                    app.group_dms.retain(|group| group.id != group_id);
                    app.group_messages.remove(&group_id);
                    app.active_group = None;
                    app.active_dm = None;
                    app.show_group_info = false;
                    app.view_mode = ViewMode::Friends;
                } else {
                    app.refresh_group_list(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn accept_group_call_invite(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(call) = self.group_call_invite.take() else {
            return;
        };
        self.group_invite_ring = None;
        self.open_group(call.group_id.clone(), window, cx);
        self.join_group_call(cx);
    }

    pub(crate) fn dismiss_group_call_invite(&mut self, cx: &mut Context<Self>) {
        self.decline_group_call_invite("declined", cx);
    }

    pub(crate) fn decline_group_call_invite(
        &mut self,
        reason: &'static str,
        cx: &mut Context<Self>,
    ) {
        if let Some(call) = self.group_call_invite.take()
            && let Some(net) = self.net.clone()
        {
            let group_id = call.group_id.clone();
            cx.spawn(async move |_, _| {
                let _ = net
                    .execute(api::decline_group_call(&group_id, reason), true)
                    .await;
            })
            .detach();
        }
        self.group_invite_seconds = 0;
        self.group_invite_ring = None;
        cx.notify();
    }

    /// 群来电 45 秒未响应：本地关闭并记录超时拒绝。
    fn start_group_invite_countdown(&mut self, call_id: String, cx: &mut Context<Self>) {
        self.group_invite_seconds = 45;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                let keep = this
                    .update(cx, |app, cx| {
                        if app.group_call_invite.as_ref().map(|call| call.id.as_str())
                            != Some(call_id.as_str())
                        {
                            return false;
                        }
                        app.group_invite_seconds = app.group_invite_seconds.saturating_sub(1);
                        if app.group_invite_seconds == 0 {
                            app.decline_group_call_invite("timeout", cx);
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep {
                    return;
                }
            }
        })
        .detach();
    }

    pub(crate) fn refresh_group_call(&mut self, group_id: String, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<serde_json::Value>(api::group_call(&group_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.active_group.as_deref() != Some(group_id.as_str()) {
                    return;
                }
                match result {
                    Ok(value) => {
                        app.group_call = value
                            .get("call")
                            .filter(|call| !call.is_null())
                            .and_then(|call| {
                                serde_json::from_value::<crate::net::dto::GroupCallDto>(
                                    call.clone(),
                                )
                                .ok()
                            });
                        if app.group_call.is_none() {
                            app.group_call_connected = false;
                        }
                    }
                    Err(_) => {}
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn stop_group_voice(&mut self) {
        if let Some(handle) = self.voice_handle.take() {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::Disconnect);
        }
        self.group_call_connected = false;
        self.group_call_page = 0;
        if let Some((identity, _)) = &self.video_focus
            && self.video_frames.keys().all(|(who, _)| who != identity)
        {
            self.video_focus = None;
        }
    }

    pub(crate) fn start_group_call(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.leave_voice(cx);
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::start_group_call(&group_id, kind), true)
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(value) => {
                    if let Some(call) = value
                        .get("call")
                        .and_then(|call| {
                            serde_json::from_value::<crate::net::dto::GroupCallDto>(
                                call.clone(),
                            )
                            .ok()
                        })
                    {
                        app.group_call = Some(call);
                    }
                    let url = value.get("url").and_then(|v| v.as_str()).unwrap_or("");
                    let token = value.get("token").and_then(|v| v.as_str()).unwrap_or("");
                    if !url.is_empty() && !token.is_empty() {
                        app.start_voice_engine(url, token, cx);
                        app.group_call_connected = true;
                        if app.group_call.as_ref().is_some_and(|call| call.kind == "video") {
                            app.voice_camera_on = true;
                            if let Some(handle) = &app.voice_handle {
                                let _ = handle
                                    .commands
                                    .send_blocking(crate::voice::VoiceCommand::SetCamera(true));
                            }
                        }
                        app.sync_group_call_state(cx);
                    }
                    cx.notify();
                }
                Err(error) => {
                    app.automod_notice = Some(format!("发起通话失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn join_group_call(&mut self, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.leave_voice(cx);
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::join_group_call(&group_id), true).await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(value) => {
                    if let Some(call) = value.get("call").and_then(|call| {
                        serde_json::from_value::<crate::net::dto::GroupCallDto>(call.clone())
                            .ok()
                    }) {
                        app.group_call = Some(call);
                    }
                    let url = value.get("url").and_then(|v| v.as_str()).unwrap_or("");
                    let token = value.get("token").and_then(|v| v.as_str()).unwrap_or("");
                    if !url.is_empty() && !token.is_empty() {
                        app.start_voice_engine(url, token, cx);
                        app.group_call_connected = true;
                        if app.group_call.as_ref().is_some_and(|call| call.kind == "video") {
                            app.voice_camera_on = true;
                            if let Some(handle) = &app.voice_handle {
                                let _ = handle
                                    .commands
                                    .send_blocking(crate::voice::VoiceCommand::SetCamera(true));
                            }
                        }
                        app.sync_group_call_state(cx);
                    }
                    cx.notify();
                }
                Err(error) => {
                    app.automod_notice = Some(format!("加入通话失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn leave_group_call(&mut self, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        self.stop_group_voice();
        if let Some(net) = self.net.clone() {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::leave_group_call(&group_id), true).await;
                let _ = this.update(cx, |app, cx| {
                    if let Ok(value) = result {
                        let call = value
                            .get("call")
                            .filter(|call| !call.is_null())
                            .and_then(|call| {
                                serde_json::from_value::<crate::net::dto::GroupCallDto>(
                                    call.clone(),
                                )
                                .ok()
                            });
                        if call.as_ref().is_some_and(|call| call.state == "active") {
                            app.group_call = call;
                        } else {
                            app.group_call = None;
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn end_group_call(&mut self, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        self.stop_group_voice();
        if let Some(net) = self.net.clone() {
            cx.spawn(async move |this, cx| {
                let _ = net.execute(api::end_group_call(&group_id), true).await;
                let _ = this.update(cx, |app, cx| {
                    app.group_call = None;
                    app.group_call_connected = false;
                    cx.notify();
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn open_group_create(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_group_create = true;
        self.group_selected_ids.clear();
        self.group_notice = None;
        self.group_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    pub(crate) fn close_group_create(&mut self, cx: &mut Context<Self>) {
        self.show_group_create = false;
        self.group_notice = None;
        cx.notify();
    }

    pub(crate) fn toggle_group_member(&mut self, user_id: String, cx: &mut Context<Self>) {
        if let Some(pos) = self.group_selected_ids.iter().position(|id| id == &user_id) {
            self.group_selected_ids.remove(pos);
        } else if self.group_selected_ids.len() < 9 {
            self.group_selected_ids.push(user_id);
        }
        cx.notify();
    }

    pub(crate) fn create_group_dm(&mut self, cx: &mut Context<Self>) {
        if self.group_selected_ids.is_empty() {
            self.group_notice = Some("至少选择一位成员".into());
            cx.notify();
            return;
        }
        let name = self.group_name_input.read(cx).value().trim().to_string();
        let ids = self.group_selected_ids.clone();
        let Some(net) = self.net.clone() else {
            self.group_notice = Some("离线模式无法创建群组".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::create_group_dm(&name, &ids), true)
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(value) => {
                    if let Ok(group) =
                        serde_json::from_value::<crate::net::dto::GroupDmDto>(value)
                    {
                        if !app.group_dms.iter().any(|item| item.id == group.id) {
                            app.group_dms.insert(0, group.clone());
                        }
                        app.show_group_create = false;
                        app.pending_group_open = Some(group.id.clone());
                    }
                }
                Err(error) => {
                    app.group_notice = Some(format!("创建失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn finish_group_send(
        &mut self,
        group_id: &str,
        nonce: &str,
        result: Result<serde_json::Value, NetError>,
    ) {
        match result {
            Ok(value) => {
                let Ok(dto) = serde_json::from_value::<crate::net::dto::GroupMessageDto>(value)
                else {
                    return;
                };
                let mut message = hydrate::group_message_from(&dto);
                if dto.author.id == self.remote.me_id {
                    message.author = "你";
                }
                let list = self.group_messages.entry(group_id.to_string()).or_default();
                if let Some(existing) = list
                    .iter_mut()
                    .find(|item| item.client_nonce.as_deref() == Some(nonce))
                {
                    *existing = message;
                } else {
                    merge_message(list, message);
                }
            }
            Err(error) => {
                if let Some(list) = self.group_messages.get_mut(group_id)
                    && let Some(existing) = list
                        .iter_mut()
                        .find(|item| item.client_nonce.as_deref() == Some(nonce))
                {
                    existing.delivery = DeliveryStatus::Failed;
                }
                self.automod_notice = Some(format!("发送失败：{}", error.user_message()));
            }
        }
    }

    /// 打开与某好友的私信。
    pub(crate) fn open_dm(
        &mut self,
        friend: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.view_mode = ViewMode::DirectMessage;
        self.active_group = None;
        self.active_dm = Some(friend.clone());
        self.reset_session(window, cx);
        self.ensure_dm_loaded(friend, cx);
        self.position_after_open(cx);
        self.refresh_dm_read_states(cx);
    }

    /// 从好友发起新私信：若还没有会话则补建会话条目与空消息列表，再切入。
    pub(crate) fn start_dm(
        &mut self,
        friend: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.dm_conversations.iter().any(|c| c.friend == friend) {
            if self.is_online()
                && !self.remote.dms.contains_key(friend)
                && let Some(net) = self.net.clone()
            {
                let user_id = self
                    .remote
                    .friends
                    .get(friend)
                    .or_else(|| {
                        self.remote
                            .members
                            .get(&format!("{}/{}", self.active_server_name(), friend))
                    })
                    .cloned();
                if let Some(user_id) = user_id {
                    let friend_name = friend.to_string();
                    cx.spawn(async move |this, cx| {
                        let result = net.execute(api::open_dm(&user_id, None), true).await;
                        let _ = this.update(cx, |app, cx| {
                            match result {
                                Ok(value) => {
                                    if value.get("kind").and_then(|kind| kind.as_str()) == Some("dm") {
                                        if let Some(dm_id) = value
                                            .get("dm")
                                            .and_then(|dm| dm.get("id"))
                                            .and_then(|id| id.as_str())
                                        {
                                            app.remote
                                                .dms
                                                .insert(friend_name.clone(), dm_id.to_string());
                                        }
                                    } else {
                                        app.message_request_notice =
                                            Some("对方不是好友，已发送消息请求".into());
                                    }
                                    app.refresh_structure(cx);
                                }
                                Err(error) => {
                                    app.friend_notice = Some(error.user_message());
                                    cx.notify();
                                }
                            }
                        });
                    })
                    .detach();
                    return;
                }
            }
            let (color, online) = self
                .friends
                .iter()
                .find(|f| f.name == friend)
                .map(|f| (f.color, f.online))
                .or_else(|| {
                    // 从服务器成员发起的私信：用成员自己的颜色与在线态。
                    self.members
                        .iter()
                        .find(|m| base_name(m.name) == friend)
                        .map(|m| (m.color, m.online))
                })
                .unwrap_or((palette::accent(), false));
            self.dm_conversations.push(DmConversation {
                friend,
                color,
                online,
                unread: 0,
                preview: "开始新的对话",
            });
            self.dm_messages.entry(friend.to_string()).or_default();
        }
        self.open_dm(friend.to_string(), window, cx);
    }

    /// 进入好友页面。
    pub(crate) fn show_friends(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.view_mode = ViewMode::Friends;
        self.reset_session(window, cx);
    }

    /// 会话切换后的公共重置逻辑。
    /// 应用通知点击深链：频道 id 或私信 id。返回 false 表示映射暂不可用，下一帧重试。
    fn apply_deep_link(
        &mut self,
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((kind, id)) = target.split_once(':') else {
            return true;
        };
        match kind {
            "channel" => {
                let Some(key) = self.channel_key_for_id(id) else {
                    return false;
                };
                let Some((server_name, channel_name)) = key.split_once('/') else {
                    return true;
                };
                let Some(index) = self.servers.iter().position(|server| server.name == server_name)
                else {
                    return false;
                };
                if self.active_server != index {
                    self.active_server = index;
                    if let Some(members) = self.members_by_server.get(server_name) {
                        self.members = members.clone();
                    }
                    if let Some(roles) = self.roles_by_server.get(server_name) {
                        self.roles = roles.clone();
                    }
                    if let Some(permissions) = self.permissions_by_server.get(server_name) {
                        self.role_permissions = permissions.clone();
                    }
                    if let Some(rules) = self.automod_by_server.get(server_name) {
                        self.automod_rules = rules.clone();
                    }
                    if let Some(entries) = self.audit_by_server.get(server_name) {
                        self.audit = entries.clone();
                    }
                }
                self.view_mode = ViewMode::Server;
                self.active_channel = channel_name.to_string();
                self.sync_invite_channel();
                self.reset_session(window, cx);
                self.ensure_channel_loaded(cx);
                self.position_after_open(cx);
                self.refresh_channel_read_states(cx);
                true
            }
            "dm" => {
                let Some(friend) = self
                    .remote
                    .dms
                    .iter()
                    .find(|(_, dm_id)| dm_id.as_str() == id)
                    .map(|(friend, _)| friend.clone())
                else {
                    return false;
                };
                self.open_dm(friend, window, cx);
                true
            }
            _ => true,
        }
    }

    fn reset_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 先把输入框内容存回旧会话（current_session 仍是旧键），再重置。
        self.save_draft(cx);
        self.remember_scroll_position();
        self.clear_search(window, cx);
        self.clear_dm_search(window, cx);
        self.emoji_picker_open = false;
        self.emoji_target = None;
        self.reply_to = None;
        self.reply_highlight = None;
        self.mention_cursor = None;
        self.mention_prefix = None;
        self.mention_candidates.clear();
        self.profile_target = None;
        self.close_message_menu();
        self.close_thread(); self.close_read_receipts(); self.close_edit_history();
        self.reminder_target = None;
        self.reminder_items.clear();
        self.show_pins = false;
        self.show_bookmarks = false;
        self.clear_bookmark_search(window, cx);
        self.bookmark_notice = None;
        self.show_inbox = false;
        self.show_status_menu = false;
        self.show_create_server = false;
        self.show_create_channel = false;
        self.channel_menu = None;
        self.show_edit_topic = false;
        self.edit_topic_target.clear();
        self.show_server_menu = false;
        self.show_invite = false;
        self.category_menu = None;
        self.show_rename_category = false;
        self.show_create_category = false;
        self.rename_category_source.clear();
        self.create_channel_category = None;
        self.attachment_drafts.clear();
        self.pending_uploads.clear();
        self.upload_error = None;
        self.show_attachment_picker = false;
        self.show_sticker_picker = false;
        self.show_gif_picker = false;
        self.show_search_center = false;
        self.close_forward();
        self.forward_notice = None;
        if let Some(download) = self.voice_download.take() {
            download
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.voice_download_notice = None;
        self.voice_keyboard_target = None;
        self.voice_transcribing.clear();
        self.translating.clear();
        self.export_notice = None;
        self.automod_notice = None;
        self.close_poll_composer(window, cx);
        self.show_schedule = false;
        self.schedule_pending.clear();
        self.schedule_notice = None;
        self.schedule_loading = false;
        self.schedule_backup = None;
        self.show_events = false;
        self.show_event_create = false;
        self.event_notice = None;
        self.show_message_requests = false;
        self.message_request_notice = None;
        self.forum_open = None;
        self.clear_forum_search(window, cx);
        self.show_forum_composer = false;
        self.forum_tags_draft.clear();
        self.forum_notice = None;
        self.attachment_preview = None;
        self.member_menu = None;
        self.cancel_edit();

        let placeholder = match self.view_mode {
            ViewMode::Server => format!("发送消息到 #{}", self.active_channel),
            ViewMode::DirectMessage => {
                if let Some(group_id) = &self.active_group {
                    let name = self
                        .group_dms
                        .iter()
                        .find(|group| &group.id == group_id)
                        .map(|group| group.name.clone())
                        .unwrap_or_else(|| "群组".into());
                    format!("发送消息到 {name}")
                } else {
                    format!(
                        "发送消息到 @{}",
                        self.active_dm.as_deref().unwrap_or("")
                    )
                }
            }
            ViewMode::Friends => "选择好友开始对话".into(),
            ViewMode::Discover => "在服务器中发现新社区".into(),
        };
        self.composer.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx);
        });
        // 恢复目标会话草稿（含待发附件），并更新 current_session 为新键。
        self.load_draft(window, cx);

        self.chat_list.scroll_to_end();
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 新建服务器 / 频道
    // -----------------------------------------------------------------------

    /// 打开新建服务器弹层，清空输入草稿与模板选择。
    pub(crate) fn open_create_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.server_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.create_template = None;
        self.show_create_server = true;
        self.show_create_channel = false;
        self.channel_menu = None;
        self.show_server_menu = false;
        cx.notify();
    }

    /// 打开新建频道弹层，清空输入草稿。仅服务器视图可用。
    pub(crate) fn open_create_channel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view_mode != ViewMode::Server {
            return;
        }
        self.channel_name_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.create_channel_category = None;
        self.create_channel_kind = "text".into();
        self.show_create_channel = true;
        self.show_create_server = false;
        self.channel_menu = None;
        self.show_server_menu = false;
        cx.notify();
    }

    pub(crate) fn set_create_channel_kind(&mut self, kind: &str, cx: &mut Context<Self>) {
        self.create_channel_kind = kind.to_string();
        cx.notify();
    }

    pub(crate) fn close_create_server(&mut self) {
        self.show_create_server = false;
    }

    pub(crate) fn close_create_channel(&mut self) {
        self.show_create_channel = false;
    }

    /// 点选模板卡片：再点一次取消选择，回到「从零创建」。
    pub(crate) fn select_create_template(&mut self, key: &str, cx: &mut Context<Self>) {
        self.create_template = if self.create_template.as_deref() == Some(key) {
            None
        } else {
            Some(key.to_string())
        };
        cx.notify();
    }

    /// 按当前服务器数量轮换配色，让新建服务器有区分度。
    fn next_server_color(&self) -> u32 {
        // 品牌色要读当前主题，所以不能写成 const 数组。
        let colors: [u32; 6] = [
            palette::accent(),
            0xeb459e,
            0x57f287,
            0xfee75c,
            0x00a8fc,
            0x9b59b6,
        ];
        colors[self.servers.len() % colors.len()]
    }

    /// 创建服务器：按选中模板铺好分类与频道，写入专属欢迎屏幕并切换过去。
    pub(crate) fn create_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.server_name_input.read(cx).value().trim().to_string();
        let template = self
            .create_template
            .take()
            .and_then(|key| {
                crate::data::server_templates()
                    .iter()
                    .find(|template| template.key == key)
                    .copied()
            });
        // 名称留空时用模板名兜底，从零创建时仍然必须填名字。
        let name = if typed.is_empty() {
            template.map(|template| template.name.to_string()).unwrap_or_default()
        } else {
            typed
        };
        if name.is_empty() {
            return;
        }

        if self.is_online()
            && let Some(net) = self.net.clone()
        {
            let template_key = template.map(|template| template.key.to_string());
            self.server_name_input
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.show_create_server = false;
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::create_server(&name, template_key.as_deref(), false), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(value) => {
                        app.pending_server_id = value
                            .get("id")
                            .and_then(|id| id.as_str())
                            .map(str::to_string);
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("创建服务器失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }

        let server = match template {
            Some(template) => template.to_server(&name),
            None => {
                let color = self.next_server_color();
                Server::new(name.clone(), color)
            }
        };
        if let Some(template) = template {
            // 同名服务器的旧欢迎配置会被覆盖，避免残留上一份规则。
            self.welcome_screens.retain(|welcome| welcome.server != name);
            self.welcome_screens.push(template.to_welcome(&name));
        }

        self.servers.push(server);
        let index = self.servers.len() - 1;
        self.show_create_server = false;
        self.log_audit(
            AuditKind::Server,
            "创建了服务器",
            match template {
                Some(template) => format!("{name}（模板：{}）", template.name),
                None => name.clone(),
            },
        );
        self.select_server(index, window, cx);
        // 用模板建的服务器直接走一遍欢迎屏幕，介绍与规则才有机会被看到。
        if template.is_some() {
            self.open_welcome(name, cx);
        }
    }

    /// 创建频道：加入目标分类（默认第一个分类），并切换过去。
    pub(crate) fn create_channel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.channel_name_input.read(cx).value().trim().to_string();
        let target = self
            .create_channel_category
            .take()
            .and_then(|category| self.category_position(&category));
        if name.is_empty() || self.view_mode != ViewMode::Server {
            return;
        }
        if self.is_online() {
            let server_name = self.active_server_name();
            let server_id = self.remote.servers.get(&server_name).cloned();
            let category_id = if let Some(category) = self.create_channel_category.clone() {
                self.remote
                    .categories
                    .get(&format!("{server_name}/{category}"))
                    .cloned()
            } else {
                None
            };
            if let (Some(server_id), Some(net)) = (server_id, self.net.clone()) {
                self.channel_name_input
                    .update(cx, |input, cx| input.set_value("", window, cx));
                self.show_create_channel = false;
                self.pending_channel = Some(name.clone());
                let kind = self.create_channel_kind.clone();
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute(
                            api::create_channel(
                                &server_id,
                                &name,
                                &kind,
                                category_id.as_deref(),
                                &format!("欢迎来到 #{name}"),
                            ),
                            true,
                        )
                        .await;
                    let _ = this.update(cx, |app, cx| match result {
                        Ok(_) => app.refresh_structure(cx),
                        Err(error) => {
                            app.automod_notice = Some(format!("创建频道失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
                return;
            }
        }
        let server = &mut self.servers[self.active_server];
        if server.categories.is_empty() {
            return;
        }
        let ci = target.unwrap_or(0).min(server.categories.len() - 1);
        // 同名频道不重复创建（跨分类检查，避免侧栏出现两个同名频道）。
        if server.categories.iter().any(|category| {
            category
                .channels
                .iter()
                .any(|channel| channel.name == name)
        }) {
            return;
        }
        server.categories[ci]
            .channels
            .push(Channel::text(&name, &format!("欢迎来到 #{name}")));
        self.log_audit(AuditKind::Channel, "创建了频道", format!("#{name}"));
        self.show_create_channel = false;
        self.select_channel(name, window, cx);
    }

    // -----------------------------------------------------------------------
    // 频道管理（右键菜单 / 主题 / 删除）
    // -----------------------------------------------------------------------

    /// 当前服务器第一个文字频道名；删除当前频道后用它做回退。
    fn first_text_channel(&self) -> Option<String> {
        self.servers[self.active_server]
            .categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .find(|channel| channel.kind == ChannelKind::Text)
            .map(|channel| channel.name.clone())
    }

    /// 在当前服务器的所有分类里定位频道，返回 (分类下标, 频道下标)。
    fn channel_position(&self, name: &str) -> Option<(usize, usize)> {
        self.servers[self.active_server]
            .categories
            .iter()
            .enumerate()
            .find_map(|(ci, category)| {
                category
                    .channels
                    .iter()
                    .position(|channel| channel.name == name)
                    .map(|chi| (ci, chi))
            })
    }

    /// 频道类型；频道不存在时为 None。
    pub(crate) fn channel_kind(&self, name: &str) -> Option<ChannelKind> {
        let (ci, chi) = self.channel_position(name)?;
        Some(self.servers[self.active_server].categories[ci].channels[chi].kind)
    }

    /// 频道慢速模式秒数。
    pub(crate) fn channel_slowmode_of(&self, name: &str) -> u64 {
        let key = format!("{}/{}", self.active_server_name(), name);
        self.remote
            .slowmode_channels
            .get(&key)
            .copied()
            .unwrap_or(0)
    }

    /// 设置频道慢速模式：本地立即更新，失败时回滚并提示。
    pub(crate) fn set_channel_slowmode(&mut self, seconds: u64, cx: &mut Context<Self>) {
        let Some(name) = self.channel_menu.as_ref().map(|menu| menu.name.clone()) else {
            return;
        };
        let key = format!("{}/{}", self.active_server_name(), name);
        let previous = self
            .remote
            .slowmode_channels
            .insert(key.clone(), seconds)
            .unwrap_or(0);
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (
                self.remote.channels.get(&key).cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_channel(&channel_id, None, None, None, Some(seconds)),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.remote.slowmode_channels.insert(key.clone(), previous);
                        app.automod_notice = Some(format!("慢速模式设置失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 频道主题，供菜单与编辑弹层展示。
    pub(crate) fn channel_topic_of(&self, name: &str) -> String {
        self.channel_position(name)
            .map(|(ci, chi)| {
                self.servers[self.active_server].categories[ci].channels[chi]
                    .topic
                    .clone()
            })
            .unwrap_or_default()
    }

    /// 频道未读数，决定菜单里「标记为已读」是否高亮可用。
    pub(crate) fn channel_unread_of(&self, name: &str) -> usize {
        self.channel_position(name)
            .map(|(ci, chi)| {
                self.servers[self.active_server].categories[ci].channels[chi].unread
            })
            .unwrap_or(0)
    }

    /// 当前会话的未读数（频道 / 私信通用），用于未读分隔线与跳转浮标。
    pub(crate) fn current_unread_count(&self) -> usize {
        match self.view_mode {
            ViewMode::Server => self.channel_unread_of(&self.active_channel),
            ViewMode::DirectMessage => self
                .active_dm
                .as_ref()
                .and_then(|name| {
                    self.dm_conversations
                        .iter()
                        .find(|c| &c.friend == name)
                        .map(|c| c.unread)
                })
                .unwrap_or(0),
            ViewMode::Friends | ViewMode::Discover => 0,
        }
    }

    /// 未读分隔线插入位置：`Some((消息下标, 未读数))`。
    /// 优先用最后已读消息 id 精确定位；私信等没有 id 时退回未读条数推算。
    pub(crate) fn unread_divider(&self) -> Option<(usize, usize)> {
        let messages = self.current_messages();
        let unread = self.current_unread_count();
        if unread == 0 {
            return None;
        }
        let ids: Vec<&str> = messages.iter().map(|message| message.id.as_str()).collect();
        let key = self.session_key();
        let last_read = self.last_read_ids.get(&key).map(String::as_str);
        divider_position(&ids, unread, last_read)
    }

    /// 滚动容器是否已在底部。
    pub(crate) fn is_at_bottom(&self) -> bool {
        self.chat_list.is_scrolled_to_end().unwrap_or(true)
    }

    /// 消息下标 → 虚拟列表下标；搜索过滤时按可见结果重新计数。
    fn scroll_index_for_message(&self, target: usize) -> usize {
        let query = self.search_query.trim().to_lowercase();
        if query.is_empty() {
            return target;
        }
        self.current_messages_slice()
            .iter()
            .enumerate()
            .filter(|(_, message)| message.text.to_lowercase().contains(&query))
            .position(|(index, _)| index == target)
            .unwrap_or(0)
    }

    /// 未读分隔线所在的消息下标；没有分隔线时返回 None。
    fn scroll_index_for_divider(&self) -> Option<usize> {
        if !self.search_query.trim().is_empty() {
            return None;
        }
        self.unread_divider().map(|(at, _)| at)
    }

    /// 把当前滚动位置换算成消息下标。
    fn message_at_scroll_item(&self, item: usize) -> Option<usize> {
        if !self.search_query.trim().is_empty() {
            return None;
        }
        Some(item)
    }

    /// 浏览位置持久化文件路径（按账号区分）。
    fn scroll_memory_path(&self) -> Option<std::path::PathBuf> {
        let net = self.net.as_ref()?;
        Some(scroll_memory_file(net.session_file(), &self.remote.me_id))
    }

    fn persist_scroll_memory(&self) {
        let Some(path) = self.scroll_memory_path() else {
            return;
        };
        let _ = save_scroll_memory_file(&path, &self.scroll_memory);
    }

    fn load_scroll_memory(&mut self) {
        let Some(path) = self.scroll_memory_path() else {
            return;
        };
        self.scroll_memory = load_scroll_memory_file(&path);
    }

    fn notification_mutes_path(&self) -> Option<std::path::PathBuf> {
        let net = self.net.as_ref()?;
        Some(notification_mutes_file(net.session_file(), &self.remote.me_id))
    }

    fn persist_notification_mutes(&self) {
        let Some(path) = self.notification_mutes_path() else {
            return;
        };
        let _ = save_notification_mutes_file(&path, &self.muted_notification_targets);
    }

    fn load_notification_mutes(&mut self) {
        let Some(path) = self.notification_mutes_path() else {
            return;
        };
        self.muted_notification_targets = load_notification_mutes_file(&path);
    }

    fn preferences_path(&self) -> Option<std::path::PathBuf> {
        let net = self.net.as_ref()?;
        Some(preferences_file(net.session_file(), &self.remote.me_id))
    }

    /// 把偏好中出现的字段应用到当前状态；主题只返回选择，由调用方决定何时切换。
    fn apply_preferences_fields(
        &mut self,
        prefs: &persist::Preferences,
    ) -> (usize, Option<ThemeChoice>) {
        let mut applied = 0;
        if let Some(value) = prefs.compact_messages {
            self.compact_messages = value;
            applied += 1;
        }
        if let Some(value) = prefs.show_timestamps {
            self.show_timestamps = value;
            applied += 1;
        }
        if let Some(value) = prefs.show_emoji {
            self.show_emoji = value;
            applied += 1;
        }
        if let Some(value) = prefs.notifications_on {
            self.notifications_on = value;
            applied += 1;
        }
        if let Some(value) = prefs.notification_sound {
            self.notification_sound = value;
            applied += 1;
        }
        if let Some(value) = prefs.mention_pings {
            self.mention_pings = value;
            applied += 1;
        }
        if let Some(value) = prefs.desktop_notifications {
            self.desktop_notifications = value;
            applied += 1;
        }
        if let Some(value) = prefs.dnd_enabled {
            self.dnd_enabled = value;
            applied += 1;
        }
        if let Some(value) = prefs.dnd_start_hour {
            self.dnd_start_hour = value % 24;
            applied += 1;
        }
        if let Some(value) = prefs.dnd_end_hour {
            self.dnd_end_hour = value % 24;
            applied += 1;
        }
        if let Some(value) = prefs.dnd_days {
            self.dnd_days = value & 0b111_1111;
            applied += 1;
        }
        let has_new_dnd = prefs.dnd_enabled.is_some()
            || prefs.dnd_start_hour.is_some()
            || prefs.dnd_end_hour.is_some()
            || prefs.dnd_days.is_some();
        if !has_new_dnd
            && let Some(key) = prefs.dnd_schedule.as_deref()
        {
            match DndSchedule::from_key(key).hours() {
                Some((start, end)) => {
                    self.dnd_enabled = true;
                    self.dnd_start_hour = start;
                    self.dnd_end_hour = end;
                }
                None => self.dnd_enabled = false,
            }
            applied += 1;
        }
        if let Some(value) = prefs.mic_on {
            self.mic_on = value;
            applied += 1;
        }
        if let Some(value) = prefs.push_to_talk {
            self.push_to_talk = value;
            applied += 1;
        }
        if let Some(value) = prefs.noise_suppression {
            self.noise_suppression = value;
            applied += 1;
        }
        if let Some(value) = prefs.echo_cancellation {
            self.echo_cancellation = value;
            applied += 1;
        }
        if let Some(value) = prefs.auto_gain_control {
            self.auto_gain_control = value;
            applied += 1;
        }
        if let Some(value) = prefs.headphones_on {
            self.headphones_on = value;
            applied += 1;
        }
        if let Some(value) = prefs.show_members {
            self.show_members = value;
            applied += 1;
        }
        if let Some(value) = prefs.input_volume {
            self.input_volume = Self::clamp_volume(value as i16);
            applied += 1;
        }
        if let Some(value) = prefs.output_volume {
            self.output_volume = Self::clamp_volume(value as i16);
            applied += 1;
        }
        if let Some(value) = prefs.camera_device_id.as_deref() {
            if !value.is_empty() {
                self.voice_camera_device = Some(value.to_string());
                applied += 1;
            }
        }
        if let Some(value) = prefs.camera_quality.as_deref()
            && let Some(quality) = crate::voice::CameraQuality::from_key(value)
        {
            self.voice_camera_quality = quality;
            applied += 1;
        }
        if let Some(value) = prefs.voice_playback_rate {
            let rate = f32::from(value) / 100.0;
            if crate::ui::sound::VOICE_RATES
                .iter()
                .any(|candidate| (candidate - rate).abs() < 0.001)
            {
                self.voice_playback_rate = rate;
                applied += 1;
            }
        }
        if let Some(value) = prefs.language.as_deref() {
            self.language = crate::i18n::Language::from_key(value);
            applied += 1;
        }
        let theme = prefs.theme.as_deref().map(|key| {
            applied += 1;
            ThemeChoice::from_key(key)
        });
        (applied, theme)
    }

    /// 登录/启动时读取账号偏好文件；主题留到首帧有 Window 时再应用。
    fn load_preferences(&mut self) {
        let Some(path) = self.preferences_path() else {
            return;
        };
        if let Some(prefs) = load_preferences_file(&path) {
            let (_, theme) = self.apply_preferences_fields(&prefs);
            if let Some(theme) = theme
                && theme != self.theme_choice
            {
                self.pending_theme = Some(theme);
            }
        }
        self.saved_preferences_json =
            serde_json::to_string(&self.current_preferences()).unwrap_or_default();
    }

    /// 每帧比较偏好 JSON，变化才写盘，避免逐键触发 IO。
    fn autosave_preferences(&mut self) {
        if self.auth_status != AuthStatus::Ready {
            return;
        }
        let Some(path) = self.preferences_path() else {
            return;
        };
        let preferences = self.current_preferences();
        let Ok(json) = serde_json::to_string(&preferences) else {
            return;
        };
        if json == self.saved_preferences_json {
            return;
        }
        if save_preferences_file(&path, &preferences).is_ok() {
            self.saved_preferences_json = json;
        }
    }

    /// 切换会话前记录当前顶部消息；已在底部则不记，回到最新时清除。
    fn remember_scroll_position(&mut self) {
        if !self.search_query.trim().is_empty() {
            return;
        }
        let key = self.current_session.clone();
        if key.is_empty() {
            return;
        }
        if self.is_at_bottom() {
            if self.scroll_memory.remove(&key).is_some() {
                self.persist_scroll_memory();
            }
            return;
        }
        let Some(index) = self.message_at_scroll_item(self.last_chat_scroll_item) else {
            return;
        };
        let id = self
            .current_messages()
            .get(index)
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty());
        if let Some(id) = id {
            self.scroll_memory.insert(key, id);
            self.persist_scroll_memory();
        }
    }

    /// 当前会话是否停在「上次浏览位置」而不是最新消息。
    pub(crate) fn has_remembered_position(&self) -> bool {
        let key = self.session_key();
        let Some(id) = self.scroll_memory.get(&key) else {
            return false;
        };
        let messages = self.current_messages();
        let Some(last) = messages.last() else {
            return false;
        };
        !last.id.is_empty() && &last.id != id
    }

    /// 跳到第一条未读：把未读分隔线滚到顶部，不标记已读。
    pub(crate) fn scroll_to_first_unread(&mut self, cx: &mut Context<Self>) {
        match self.scroll_index_for_divider() {
            Some(item) => {
                self.pending_chat_reveal.replace(Some(item));
            }
            None => self.chat_list.scroll_to_end(),
        }
        cx.notify();
    }

    /// 打开会话后的滚动位置：有待定位消息 → 定位；有未读 → 分隔线；否则到底。
    fn position_after_open(&mut self, cx: &mut Context<Self>) {
        if self.pending_jump.is_some() {
            self.try_reveal_pending(cx);
            return;
        }
        // 消息还没加载完：先保持未读，加载完成后会再次定位。
        if self.current_messages().is_empty() {
            self.chat_list.scroll_to_end();
            return;
        }
        if self.current_unread_count() == 0 {
            // 回到上次浏览位置；位置就是最新一条则直接到底。
            let key = self.session_key();
            let remembered = self.scroll_memory.get(&key).cloned();
            if let Some(id) = remembered
                && let Some(index) = self
                    .current_messages()
                    .iter()
                    .position(|message| message.id == id)
                && index + 1 < self.current_messages().len()
            {
                let item = self.scroll_index_for_message(index);
                self.pending_chat_reveal.replace(Some(item));
                cx.notify();
                return;
            }
            self.chat_list.scroll_to_end();
            return;
        }
        match self.scroll_index_for_divider() {
            Some(item) => {
                self.pending_chat_reveal.replace(Some(item));
                cx.notify();
            }
            // 未读条数覆盖了整个窗口：没有可展示的分隔线，直接到底并标记已读。
            None => self.jump_to_latest(cx),
        }
    }

    /// 用户滚动到消息底部时，把当前会话标记为已读并同步服务端。
    pub(crate) fn on_message_scroll(&mut self, cx: &mut Context<Self>) {
        // 打开会话/跳转定位尚未应用时，避免把未读误标为已读。
        if self.pending_chat_reveal.borrow().is_some() {
            return;
        }
        if !self.is_at_bottom() {
            return;
        }
        let key = self.session_key();
        let had_memory = self.scroll_memory.remove(&key).is_some();
        if had_memory {
            self.persist_scroll_memory();
        }
        if self.current_unread_count() == 0 {
            if had_memory {
                cx.notify();
            }
            return;
        }
        self.jump_to_latest(cx);
    }

    /// 跳到最新：滚到底部并把当前会话标记为已读（分隔线与浮标随之消失）。
    pub(crate) fn jump_to_latest(&mut self, cx: &mut Context<Self>) {
        if self.scroll_memory.remove(&self.session_key()).is_some() {
            self.persist_scroll_memory();
        }
        self.chat_list.scroll_to_end();
        if self.current_messages().is_empty() {
            cx.notify();
            return;
        }
        self.mark_current_read();
        match self.view_mode {
            ViewMode::Server => self.mark_active_channel_read(cx),
            ViewMode::DirectMessage => self.mark_current_dm_read(cx),
            ViewMode::Friends | ViewMode::Discover => {}
        }
        cx.notify();
    }

    /// 清除当前会话的未读计数并记录最后已读消息 id。
    fn mark_current_read(&mut self) {
        let key = self.session_key();
        match self
            .current_messages()
            .last()
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty())
        {
            Some(id) => {
                self.last_read_ids.insert(key, id);
            }
            None => {
                self.last_read_ids.remove(&key);
            }
        }
        match self.view_mode {
            ViewMode::Server => {
                if let Some((ci, chi)) = self.channel_position(&self.active_channel) {
                    self.servers[self.active_server].categories[ci].channels[chi].unread = 0;
                }
            }
            ViewMode::DirectMessage => {
                if let Some(name) = self.active_dm.as_ref() {
                    if let Some(conversation) = self
                        .dm_conversations
                        .iter_mut()
                        .find(|c| &c.friend == name)
                    {
                        conversation.unread = 0;
                    }
                }
            }
            ViewMode::Friends | ViewMode::Discover => {}
        }
    }

    /// 打开频道操作菜单，并收起其它浮层，避免叠层。
    pub(crate) fn open_channel_menu(&mut self, name: String, anchor: MenuAnchor) {
        self.channel_menu = Some(ChannelMenuState {
            name,
            anchor,
            page: ChannelMenuPage::Actions,
        });
        self.category_menu = None;
        self.show_server_menu = false;
        self.profile_target = None;
        self.close_message_menu();
        self.show_channel_perms = false;
        self.show_member_perms = false;
        self.member_perm_data = None;
        self.channel_perm_states.clear();
        self.channel_perm_notice = None;
        self.channel_perm_preview = None;
        self.channel_perm_batch_open = false;
        self.channel_perm_batch_selected.clear();
        self.show_pins = false;
        self.show_inbox = false;
        self.show_status_menu = false;
        self.emoji_picker_open = false;
    }

    /// 关闭频道操作菜单。
    pub(crate) fn close_channel_menu(&mut self) {
        self.channel_menu = None;
    }

    /// 打开频道权限向导。
    pub(crate) fn open_channel_permissions(
        &mut self,
        channel_name: String,
        cx: &mut Context<Self>,
    ) {
        let server = self.active_server_name();
        let channel_id = self
            .remote
            .channels
            .get(&format!("{server}/{channel_name}"))
            .cloned()
            .unwrap_or_default();
        self.show_channel_perms = true;
        self.channel_perm_channel = channel_name;
        self.channel_perm_channel_id = channel_id;
        self.channel_perm_role = self.roles.first().map(|role| role.name.clone());
        self.channel_perm_states.clear();
        self.channel_perm_notice = None;
        self.close_channel_menu();
        if self.is_online() && !self.channel_perm_channel_id.is_empty() {
            self.load_channel_overrides(cx);
        } else {
            self.channel_perm_notice = Some("离线状态无法加载频道权限".into());
        }
        cx.notify();
    }

    pub(crate) fn close_channel_permissions(&mut self, cx: &mut Context<Self>) {
        self.show_channel_perms = false;
        self.channel_perm_notice = None;
        cx.notify();
    }

    fn channel_perm_role_id(&self) -> Option<String> {
        let role = self.channel_perm_role.as_ref()?;
        let server = self.active_server_name();
        self.remote
            .roles
            .get(&format!("{server}/{role}"))
            .cloned()
    }

    /// 当前选中角色在某项频道权限上的状态。
    pub(crate) fn channel_override_state(&self, permission: &str) -> PermissionState {
        self.channel_perm_role_id()
            .and_then(|role_id| {
                self.channel_perm_states
                    .get(&(role_id, permission.to_string()))
                    .copied()
            })
            .unwrap_or_default()
    }

    pub(crate) fn select_channel_perm_role(&mut self, role: String, cx: &mut Context<Self>) {
        self.channel_perm_role = Some(role);
        cx.notify();
    }

    pub(crate) fn set_channel_override(
        &mut self,
        permission: String,
        state: PermissionState,
        cx: &mut Context<Self>,
    ) {
        let Some(role_id) = self.channel_perm_role_id() else {
            self.channel_perm_notice = Some("角色尚未同步".into());
            cx.notify();
            return;
        };
        self.channel_perm_states.insert((role_id, permission), state);
        self.channel_perm_preview = None;
        cx.notify();
    }

    pub(crate) fn load_channel_overrides(&mut self, cx: &mut Context<Self>) {
        if self.channel_perm_channel_id.is_empty() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        let channel_id = self.channel_perm_channel_id.clone();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::ChannelOverridesDto>(
                    api::channel_overrides(&channel_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(list) => {
                        app.channel_perm_states.clear();
                        for item in list.items {
                            app.channel_perm_states.insert(
                                (item.role_id, item.permission),
                                PermissionState::from_api(&item.state),
                            );
                        }
                    }
                    Err(error) => {
                        app.channel_perm_notice =
                            Some(format!("加载频道权限失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 预览当前角色覆盖变更对成员的影响。
    pub(crate) fn preview_channel_overrides(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || self.channel_perm_channel_id.is_empty() {
            self.channel_perm_notice = Some("离线状态无法预览".into());
            cx.notify();
            return;
        }
        let Some(role_id) = self.channel_perm_role_id() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let channel_id = self.channel_perm_channel_id.clone();
        let items: Vec<serde_json::Value> = crate::data::CHANNEL_PERMISSIONS
            .iter()
            .map(|(permission, _)| {
                serde_json::json!({
                    "role_id": role_id.as_str(),
                    "permission": permission,
                    "state": self.channel_override_state(permission).api_value(),
                })
            })
            .collect();
        self.channel_perm_previewing = true;
        self.channel_perm_notice = Some("正在预览影响…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::OverridePreviewDto>(
                    api::preview_channel_overrides(
                        &channel_id,
                        serde_json::Value::Array(items),
                    ),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.channel_perm_previewing = false;
                match result {
                    Ok(preview) => {
                        app.channel_perm_notice = Some(format!(
                            "预览完成：{} 名成员会受到影响",
                            preview.items.len()
                        ));
                        app.channel_perm_preview = Some(preview);
                    }
                    Err(error) => {
                        app.channel_perm_notice =
                            Some(format!("预览失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 展开/收起批量应用频道选择。
    pub(crate) fn toggle_channel_perm_batch(&mut self, cx: &mut Context<Self>) {
        self.channel_perm_batch_open = !self.channel_perm_batch_open;
        cx.notify();
    }

    pub(crate) fn toggle_channel_perm_batch_channel(
        &mut self,
        channel: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self
            .channel_perm_batch_selected
            .iter()
            .position(|item| item == &channel)
        {
            self.channel_perm_batch_selected.remove(index);
        } else {
            self.channel_perm_batch_selected.push(channel);
        }
        cx.notify();
    }

    /// 把当前角色的权限批量应用到选中频道。
    pub(crate) fn apply_channel_permission_batch(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() {
            self.channel_perm_notice = Some("离线状态无法批量应用".into());
            cx.notify();
            return;
        }
        if self.channel_perm_batch_selected.is_empty() {
            self.channel_perm_notice = Some("请先选择目标频道".into());
            cx.notify();
            return;
        }
        let Some(role_id) = self.channel_perm_role_id() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let server_name = self.active_server_name();
        let server_id = self.remote.servers.get(&server_name).cloned();
        let channel_ids: Vec<String> = self
            .channel_perm_batch_selected
            .iter()
            .filter_map(|name| {
                self.remote
                    .channels
                    .get(&format!("{server_name}/{name}"))
                    .cloned()
            })
            .collect();
        if channel_ids.is_empty() {
            self.channel_perm_notice = Some("目标频道尚未同步".into());
            cx.notify();
            return;
        }
        let Some(server_id) = server_id else {
            return;
        };
        let items: Vec<serde_json::Value> = crate::data::CHANNEL_PERMISSIONS
            .iter()
            .map(|(permission, _)| {
                serde_json::json!({
                    "role_id": role_id.as_str(),
                    "permission": permission,
                    "state": self.channel_override_state(permission).api_value(),
                })
            })
            .collect();
        self.channel_perm_notice = Some("正在批量应用…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::batch_channel_overrides(
                        &server_id,
                        &channel_ids,
                        serde_json::Value::Array(items),
                    ),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.channel_perm_notice =
                            Some(format!("已应用到 {} 个频道", channel_ids.len()));
                        app.channel_perm_batch_open = false;
                        app.channel_perm_batch_selected.clear();
                        app.load_channel_overrides(cx);
                    }
                    Err(error) => {
                        app.channel_perm_notice =
                            Some(format!("批量应用失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn save_channel_overrides(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || self.channel_perm_channel_id.is_empty() {
            self.channel_perm_notice = Some("离线状态无法保存频道权限".into());
            cx.notify();
            return;
        }
        let Some(role_id) = self.channel_perm_role_id() else {
            self.channel_perm_notice = Some("角色尚未同步".into());
            cx.notify();
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let channel_id = self.channel_perm_channel_id.clone();
        let items: Vec<serde_json::Value> = crate::data::CHANNEL_PERMISSIONS
            .iter()
            .map(|(permission, _)| {
                serde_json::json!({
                    "role_id": role_id.as_str(),
                    "permission": permission,
                    "state": self.channel_override_state(permission).api_value(),
                })
            })
            .collect();
        self.channel_perm_notice = Some("正在保存频道权限…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::write_channel_overrides(&channel_id, serde_json::Value::Array(items)),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.channel_perm_notice = Some("频道权限已保存".into());
                        app.channel_perm_preview = None;
                        app.load_channel_overrides(cx);
                    }
                    Err(error) => {
                        app.channel_perm_notice =
                            Some(format!("保存失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 套用频道权限模板到当前角色（仅本地，需保存生效）。
    pub(crate) fn apply_channel_permission_preset(
        &mut self,
        preset: ChannelPermissionPreset,
        cx: &mut Context<Self>,
    ) {
        let Some(role_id) = self.channel_perm_role_id() else {
            self.channel_perm_notice = Some("角色尚未同步".into());
            cx.notify();
            return;
        };
        for (permission, state) in crate::data::channel_permission_preset(preset) {
            self.channel_perm_states
                .insert((role_id.clone(), permission.to_string()), state);
        }
        self.channel_perm_notice = Some(format!("已套用「{}」模板，点击保存生效", preset.label()));
        cx.notify();
    }

    pub(crate) fn reset_channel_overrides(&mut self, cx: &mut Context<Self>) {
        let Some(role_id) = self.channel_perm_role_id() else {
            return;
        };
        for (permission, _) in crate::data::CHANNEL_PERMISSIONS {
            self.channel_perm_states
                .insert((role_id.clone(), permission.to_string()), PermissionState::Unset);
        }
        self.save_channel_overrides(cx);
    }

    /// 打开成员频道权限检查。
    pub(crate) fn open_member_permissions(
        &mut self,
        member_name: String,
        cx: &mut Context<Self>,
    ) {
        if self.view_mode != ViewMode::Server {
            return;
        }
        let member_name = member_name
            .split(" —— ")
            .next()
            .unwrap_or(&member_name)
            .to_string();
        let server = self.active_server_name();
        let user_id = self.remote.people.get(&member_name).cloned();
        let channel_id = self
            .remote
            .channels
            .get(&format!("{server}/{}", self.active_channel))
            .cloned();
        self.show_member_perms = true;
        self.member_perm_name = member_name;
        self.member_perm_data = None;
        self.member_perm_notice = None;
        self.close_member_menu(cx);
        if let (Some(user_id), Some(channel_id)) = (user_id, channel_id) {
            self.load_member_permissions(user_id, channel_id, cx);
        } else {
            self.member_perm_notice = Some("成员或频道尚未同步".into());
        }
        cx.notify();
    }

    fn load_member_permissions(
        &mut self,
        user_id: String,
        channel_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            self.member_perm_notice = Some("离线状态无法检查权限".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::MemberPermissionsDto>(
                    api::member_channel_permissions(&channel_id, &user_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(data) => app.member_perm_data = Some(data),
                    Err(error) => {
                        app.member_perm_notice =
                            Some(format!("加载失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn close_member_permissions(&mut self, cx: &mut Context<Self>) {
        self.show_member_perms = false;
        self.member_perm_notice = None;
        cx.notify();
    }

    /// 频道通知级别；没单独设过就是「跟随服务器」。
    pub(crate) fn channel_notify_of(&self, name: &str) -> NotifyLevel {
        self.channel_position(name)
            .map(|(ci, chi)| self.servers[self.active_server].categories[ci].channels[chi].notify)
            .unwrap_or(NotifyLevel::Inherit)
    }

    /// 频道是否静音（按生效级别判断，含「跟随服务器」继承来的静音）。
    pub(crate) fn channel_muted(&self, name: &str) -> bool {
        self.effective_notify_of(name).is_muted()
    }

    /// 把菜单翻到通知设置页（复用同一个卡片与遮罩）。
    pub(crate) fn open_channel_notify_page(&mut self) {
        if let Some(menu) = self.channel_menu.as_mut() {
            menu.page = ChannelMenuPage::Notify;
        }
    }

    /// 通知设置页返回操作页。
    pub(crate) fn close_channel_notify_page(&mut self) {
        if let Some(menu) = self.channel_menu.as_mut() {
            menu.page = ChannelMenuPage::Actions;
        }
    }

    /// 设置频道通知级别。写入后面板保持打开，方便逐项对比。
    pub(crate) fn set_channel_notify(&mut self, level: NotifyLevel, cx: &mut Context<Self>) {
        let Some(name) = self.channel_menu.as_ref().map(|menu| menu.name.clone()) else {
            return;
        };
        if let Some((ci, chi)) = self.channel_position(&name) {
            self.servers[self.active_server].categories[ci].channels[chi].notify = level;
        }
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (
                self.remote
                    .channels
                    .get(&format!("{}/{}", self.active_server_name(), name))
                    .cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::set_channel_notify(&channel_id, notify_key(level)), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("通知设置失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 标题栏铃铛：直接打开当前频道的通知设置页。
    pub(crate) fn open_active_channel_notify(&mut self, cx: &mut Context<Self>) {
        if self.view_mode != ViewMode::Server || self.active_channel.is_empty() {
            return;
        }
        let name = self.active_channel.clone();
        self.open_channel_menu(name, MenuAnchor::Header);
        self.open_channel_notify_page();
        cx.notify();
    }

    /// 把菜单指向的频道标记为已读（清除未读角标）。
    pub(crate) fn mark_channel_read(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.channel_menu.take().map(|menu| menu.name) else {
            return;
        };
        if let Some((ci, chi)) = self.channel_position(&name) {
            self.servers[self.active_server].categories[ci].channels[chi].unread = 0;
        }
        self.mark_active_channel_read(cx);
        cx.notify();
    }

    /// 打开频道主题编辑弹层，输入框预填当前主题。
    pub(crate) fn open_topic_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.channel_menu.take().map(|menu| menu.name) else {
            return;
        };
        if !matches!(
            self.channel_kind(&name),
            Some(ChannelKind::Text) | Some(ChannelKind::Forum)
        ) {
            cx.notify();
            return;
        }
        let topic = self.channel_topic_of(&name);
        self.topic_input
            .update(cx, |input, cx| input.set_value(topic, window, cx));
        self.edit_topic_target = name;
        self.show_edit_topic = true;
        cx.notify();
    }

    /// 保存频道主题：写回频道，标题栏立即刷新。
    pub(crate) fn save_channel_topic(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let topic = self.topic_input.read(cx).value().trim().to_string();
        if topic.is_empty() || self.edit_topic_target.is_empty() {
            return;
        }
        let name = self.edit_topic_target.clone();
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (
                self.remote
                    .channels
                    .get(&format!("{}/{}", self.active_server_name(), name))
                    .cloned(),
                self.net.clone(),
            )
        {
            let topic_value = topic.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_channel(&channel_id, None, Some(&topic_value), None, None), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("保存主题失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        if let Some((ci, chi)) = self.channel_position(&name) {
            self.servers[self.active_server].categories[ci].channels[chi].topic = topic;
        }
        self.topic_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.edit_topic_target.clear();
        self.show_edit_topic = false;
        cx.notify();
    }

    /// 关闭主题编辑弹层（取消）。
    pub(crate) fn close_topic_editor(&mut self) {
        self.show_edit_topic = false;
        self.edit_topic_target.clear();
    }

    /// 删除菜单指向的频道：至少保留一个文字频道，删掉当前频道后回退到第一个文字频道。
    pub(crate) fn delete_channel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.channel_menu.take() else {
            return;
        };
        let Some((ci, chi)) = self.channel_position(&menu.name) else {
            return;
        };

        let channel_id = self
            .remote
            .channels
            .get(&format!("{}/{}", self.active_server_name(), menu.name))
            .cloned();
        let (kind, text_count) = {
            let server = &self.servers[self.active_server];
            let kind = server.categories[ci].channels[chi].kind;
            let text_count = server
                .categories
                .iter()
                .flat_map(|category| category.channels.iter())
                .filter(|channel| channel.kind == ChannelKind::Text)
                .count();
            (kind, text_count)
        };
        // 服务器至少要留一个文字频道，否则没有可发送消息的地方。
        if kind == ChannelKind::Text && text_count <= 1 {
            cx.notify();
            return;
        }
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (channel_id, self.net.clone())
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::delete_channel(&channel_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("删除频道失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }

        // 删掉的正是当前连接的语音频道时先断开。
        let in_voice = self
            .voice_channel
            .as_ref()
            .map(|(index, channel)| *index == self.active_server && channel == &menu.name)
            .unwrap_or(false);
        if in_voice {
            self.leave_voice(cx);
        }

        let server = &mut self.servers[self.active_server];
        server.categories[ci].channels.remove(chi);
        // 空分类一并移除，避免频道栏出现空分组。
        if server.categories[ci].channels.is_empty() {
            server.categories.remove(ci);
        }

        // 该频道的历史消息一起清掉，避免重新创建同名频道时带出旧记录。
        let server_name = self.servers[self.active_server].name.clone();
        let key = format!("{server_name}/{}", menu.name);
        self.messages.remove(&key);
        // 论坛频道的帖子随频道一起清掉。
        self.forum_posts
            .retain(|post| !(post.server == server_name && post.channel == menu.name));
        // 指向该频道的邀请失效：撤销掉，免得列表里留下死链接。
        self.invites
            .retain(|invite| !(invite.server == server_name && invite.channel == menu.name));
        self.sync_invite_channel();
        self.log_audit(AuditKind::Channel, "删除了频道", format!("#{}", menu.name));

        if self.view_mode == ViewMode::Server && self.active_channel == menu.name {
            if let Some(next) = self.first_text_channel() {
                self.active_channel = next;
            }
        }
        self.reset_session(window, cx);
    }

    // -----------------------------------------------------------------------
    // 分类管理（右键菜单 / 重命名 / 标记已读 / 删除）
    // -----------------------------------------------------------------------

    /// 在当前服务器的分类里按名称定位下标。
    fn category_position(&self, name: &str) -> Option<usize> {
        self.servers[self.active_server]
            .categories
            .iter()
            .position(|category| category.name == name)
    }

    /// 分类下的频道数量，供菜单头部展示。
    pub(crate) fn category_channel_count(&self, name: &str) -> usize {
        self.category_position(name)
            .map(|ci| self.servers[self.active_server].categories[ci].channels.len())
            .unwrap_or(0)
    }

    /// 分类内的未读总数，决定「标记为已读」是否可用。
    pub(crate) fn category_unread_count(&self, name: &str) -> usize {
        self.category_position(name)
            .map(|ci| {
                self.servers[self.active_server].categories[ci]
                    .channels
                    .iter()
                    .map(|channel| channel.unread)
                    .sum()
            })
            .unwrap_or(0)
    }

    /// 分类是否可以删除：至少要留下一个包含文字频道的其它分类。
    pub(crate) fn category_deletable(&self, name: &str) -> bool {
        let Some(ci) = self.category_position(name) else {
            return false;
        };
        if self.servers[self.active_server].categories.len() <= 1 {
            return false;
        }
        self.servers[self.active_server]
            .categories
            .iter()
            .enumerate()
            .any(|(index, category)| {
                index != ci
                    && category
                        .channels
                        .iter()
                        .any(|channel| channel.kind == ChannelKind::Text)
            })
    }

    /// 打开分类操作菜单；同时收起其它浮层，避免叠层。
    pub(crate) fn open_category_menu(&mut self, name: String, anchor: MenuAnchor) {
        self.category_menu = Some(CategoryMenuState { name, anchor });
        self.show_server_menu = false;
        self.channel_menu = None;
        self.profile_target = None;
        self.close_message_menu();
        self.show_pins = false;
        self.show_inbox = false;
        self.show_status_menu = false;
        self.emoji_picker_open = false;
    }

    /// 关闭分类操作菜单。
    pub(crate) fn close_category_menu(&mut self) {
        self.category_menu = None;
    }

    /// 把分类内所有频道标记为已读。
    pub(crate) fn mark_category_read(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.category_menu.take().map(|menu| menu.name) else {
            return;
        };
        if let Some(ci) = self.category_position(&name) {
            for channel in &mut self.servers[self.active_server].categories[ci].channels {
                channel.unread = 0;
            }
        }
        cx.notify();
    }

    /// 在菜单指向的分类里新建频道。
    pub(crate) fn open_category_create_channel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(name) = self.category_menu.take().map(|menu| menu.name) else {
            return;
        };
        self.open_create_channel(window, cx);
        // open_create_channel 会重置目标分类，确认弹层真的打开了再写回。
        if self.show_create_channel {
            self.create_channel_category = Some(name);
        }
    }

    /// 打开新建分类弹层：仅服务器视图可用，输入框清空。
    pub(crate) fn open_create_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view_mode != ViewMode::Server {
            return;
        }
        self.category_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.show_server_menu = false;
        self.channel_menu = None;
        self.category_menu = None;
        self.show_rename_category = false;
        self.rename_category_source.clear();
        self.show_create_category = true;
        cx.notify();
    }

    /// 创建分类：追加到当前服务器末尾；空名或与现有分类重名不生效。
    pub(crate) fn create_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.category_input.read(cx).value().trim().to_string();
        if name.is_empty() || self.view_mode != ViewMode::Server {
            return;
        }
        if self.category_position(&name).is_some() {
            cx.notify();
            return;
        }
        if self.is_online()
            && let (Some(server_id), Some(net)) =
                (self.remote.servers.get(&self.active_server_name()).cloned(), self.net.clone())
        {
            let category_name = name.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::create_category(&server_id, &category_name), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("创建分类失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            self.category_input
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.show_create_category = false;
            return;
        }
        self.servers[self.active_server]
            .categories
            .push(Category::new(name, Vec::new()));
        self.category_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.show_create_category = false;
        cx.notify();
    }

    /// 关闭新建分类弹层（取消）。
    pub(crate) fn close_create_category(&mut self) {
        self.show_create_category = false;
    }

    /// 打开分类重命名弹层，输入框预填当前名称。
    pub(crate) fn open_category_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.category_menu.take().map(|menu| menu.name) else {
            return;
        };
        self.category_input
            .update(cx, |input, cx| input.set_value(name.clone(), window, cx));
        self.show_create_category = false;
        self.rename_category_source = name;
        self.show_rename_category = true;
        cx.notify();
    }

    /// 保存分类名：写回名称并迁移折叠状态；空名或与现有分类重名则不生效。
    pub(crate) fn save_category_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.category_input.read(cx).value().trim().to_string();
        let source = std::mem::take(&mut self.rename_category_source);
        self.show_rename_category = false;
        self.category_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        if value.is_empty() || source.is_empty() || value == source {
            cx.notify();
            return;
        }
        // 同一服务器内不允许分类重名，否则按名称定位会产生歧义。
        if self.category_position(&value).is_some() {
            cx.notify();
            return;
        }
        let Some(ci) = self.category_position(&source) else {
            cx.notify();
            return;
        };
        let server_name = self.servers[self.active_server].name.clone();
        if self.is_online()
            && let (Some(category_id), Some(net)) = (
                self.remote
                    .categories
                    .get(&format!("{server_name}/{source}"))
                    .cloned(),
                self.net.clone(),
            )
        {
            let new_name = value.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::patch_category(&category_id, &new_name), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("重命名分类失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        self.servers[self.active_server].categories[ci].name = value.clone();

        // 折叠状态以「服务器/分类」为 key，改名后同步迁移，保持原有展开状态。
        let old_key = format!("{server_name}/{source}");
        let new_key = format!("{server_name}/{value}");
        if let Some(pos) = self.collapsed.iter().position(|key| key == &old_key) {
            self.collapsed[pos] = new_key;
        }
        cx.notify();
    }

    /// 关闭分类重命名弹层（取消）。
    pub(crate) fn close_category_rename(&mut self) {
        self.show_rename_category = false;
        self.rename_category_source.clear();
    }

    /// 删除分类：分类内频道与历史消息一并移除，当前频道被删时回退到第一个文字频道。
    pub(crate) fn delete_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.category_menu.take().map(|menu| menu.name) else {
            return;
        };
        let Some(ci) = self.category_position(&name) else {
            return;
        };
        // 至少留下一个包含文字频道的分类，否则没有可发送消息的地方。
        if !self.category_deletable(&name) {
            cx.notify();
            return;
        }

        let server_name = self.servers[self.active_server].name.clone();
        let removed: Vec<String> = self.servers[self.active_server].categories[ci]
            .channels
            .iter()
            .map(|channel| channel.name.clone())
            .collect();

        // 正在连接的语音频道落在该分类里时先断开。
        let in_voice = self
            .voice_channel
            .as_ref()
            .map(|(index, channel)| *index == self.active_server && removed.contains(channel))
            .unwrap_or(false);
        if in_voice {
            self.leave_voice(cx);
        }

        self.servers[self.active_server].categories.remove(ci);
        for channel in &removed {
            self.messages.remove(&format!("{server_name}/{channel}"));
        }
        if self.view_mode == ViewMode::Server && removed.contains(&self.active_channel) {
            self.active_channel = self.first_text_channel().unwrap_or_default();
        }
        // 折叠 key 一并清掉，避免重建同名分类后仍然处于折叠状态。
        let key = format!("{server_name}/{name}");
        self.collapsed.retain(|item| item != &key);
        self.reset_session(window, cx);
    }

    // -----------------------------------------------------------------------
    // 服务器菜单（邀请 / 静音 / 标记已读 / 离开）
    // -----------------------------------------------------------------------

    /// 打开/关闭服务器下拉菜单；打开时收起其它浮层。
    pub(crate) fn toggle_server_menu(&mut self, cx: &mut Context<Self>) {
        self.show_server_menu = !self.show_server_menu;
        // 每次展开都回到操作页，避免上次停在通知页留下错位状态。
        self.server_notify_page = false;
        if self.show_server_menu {
            self.channel_menu = None;
            self.category_menu = None;
            self.profile_target = None;
            self.close_message_menu();
            self.show_pins = false;
            self.show_inbox = false;
            self.show_status_menu = false;
            self.emoji_picker_open = false;
        }
        cx.notify();
    }

    pub(crate) fn close_server_menu(&mut self) {
        self.show_server_menu = false;
        self.server_notify_page = false;
    }

    /// 服务器默认通知级别（没有「继承」这一级，兜底 All）。
    pub(crate) fn server_notify_default(&self) -> NotifyLevel {
        match self.servers[self.active_server].notify {
            NotifyLevel::Inherit => NotifyLevel::All,
            level => level,
        }
    }

    /// 频道实际生效的通知级别：自己设过就用自己，选「跟随服务器」则取服务器默认。
    pub(crate) fn effective_notify_of(&self, name: &str) -> NotifyLevel {
        match self.channel_notify_of(name) {
            NotifyLevel::Inherit => self.server_notify_default(),
            level => level,
        }
    }

    /// 当前服务器里有多少个频道仍是「跟随服务器」，用于通知页脚注。
    pub(crate) fn inherit_channel_count(&self) -> usize {
        self.servers[self.active_server]
            .categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .filter(|channel| channel.notify == NotifyLevel::Inherit)
            .count()
    }

    /// 打开服务器通知设置页（在同一个服务器菜单卡片里翻页）。
    pub(crate) fn open_server_notify_page(&mut self, cx: &mut Context<Self>) {
        self.server_notify_page = true;
        cx.notify();
    }

    /// 通知设置页返回服务器操作页。
    pub(crate) fn close_server_notify_page(&mut self, cx: &mut Context<Self>) {
        self.server_notify_page = false;
        cx.notify();
    }

    /// 设置服务器默认通知级别；选「关闭通知」即等同于静音整个服务器。
    pub(crate) fn set_server_notify(&mut self, level: NotifyLevel, cx: &mut Context<Self>) {
        self.servers[self.active_server].notify = level;
        if self.is_online()
            && let (Some(server_id), Some(net)) =
                (self.remote.servers.get(&self.active_server_name()).cloned(), self.net.clone())
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::set_server_notify(&server_id, notify_key(level)), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("服务器通知设置失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 静音 / 取消静音当前服务器：静音写 Nothing，取消静音回到 All。
    pub(crate) fn toggle_server_mute(&mut self, cx: &mut Context<Self>) {
        let current = self.server_notify_default();
        self.servers[self.active_server].notify = if current.is_muted() {
            NotifyLevel::All
        } else {
            NotifyLevel::Nothing
        };
        self.show_server_menu = false;
        self.server_notify_page = false;
        cx.notify();
    }

    /// 把当前服务器所有频道标记为已读。
    pub(crate) fn mark_server_read(&mut self, cx: &mut Context<Self>) {
        for category in &mut self.servers[self.active_server].categories {
            for channel in &mut category.channels {
                channel.unread = 0;
            }
        }
        self.show_server_menu = false;
        cx.notify();
    }

    /// 邀请码：ASCII 名转小写 slug，纯中文名用序号兜底。
    pub(crate) fn invite_code(&self) -> String {
        let slug: String = self.servers[self.active_server]
            .name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if slug.is_empty() {
            format!("gpui-{}", self.active_server + 1)
        } else {
            slug
        }
    }

    /// 打开邀请弹层，链接按当前服务器最新一条邀请预填。
    pub(crate) fn open_invite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let link = format!("discord.gg/{}", self.primary_invite_code());
        self.invite_input
            .update(cx, |input, cx| input.set_value(link, window, cx));
        self.show_server_menu = false;
        self.show_server_settings = false;
        self.show_invite = true;
        cx.notify();
    }

    pub(crate) fn close_invite(&mut self) {
        self.show_invite = false;
    }

    /// 复制邀请链接到剪贴板并关闭弹层。
    pub(crate) fn copy_invite(&mut self, cx: &mut Context<Self>) {
        let link = self.invite_input.read(cx).value().to_string();
        if !link.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(link.clone()));
        }
        // 在线模式下，粘贴别人的邀请码再点主按钮 = 接受邀请加入该服务器。
        if self.is_online()
            && let Some(code) = link
                .trim()
                .rsplit('/')
                .next()
                .map(str::to_string)
                .filter(|code| !code.is_empty() && code != "discord.gg")
        {
            let own_codes: Vec<String> = self
                .invites
                .iter()
                .filter(|invite| invite.server == self.active_server_name())
                .map(|invite| invite.code.clone())
                .collect();
            if !own_codes.iter().any(|own| own == &code)
                && let Some(net) = self.net.clone()
            {
                cx.spawn(async move |this, cx| {
                    let result = net.execute(api::accept_invite(&code), true).await;
                    let _ = this.update(cx, |app, cx| match result {
                        Ok(value) => {
                            if let Some(server) = value.get("server").and_then(|item| item.get("id")) {
                                app.pending_server_id =
                                    server.as_str().map(str::to_string);
                            }
                            app.automod_notice = Some("已通过邀请加入服务器".into());
                            app.refresh_structure(cx);
                        }
                        Err(error) => {
                            app.automod_notice = Some(format!("接受邀请失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
                self.show_invite = false;
                cx.notify();
                return;
            }
        }
        self.show_invite = false;
        cx.notify();
    }

    /// 离开当前服务器：至少保留一个，离开后切到第一个服务器。
    pub(crate) fn leave_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_server_menu = false;
        if self.servers.len() <= 1 {
            cx.notify();
            return;
        }

        let name = self.servers[self.active_server].name.clone();
        if self.is_online()
            && let (Some(server_id), Some(net)) =
                (self.remote.servers.get(&name).cloned(), self.net.clone())
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::leave_server(&server_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("离开服务器失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let leaving_voice = self
            .voice_channel
            .as_ref()
            .map(|(index, _)| *index == self.active_server)
            .unwrap_or(false);
        self.servers.remove(self.active_server);
        // 该服务器的历史消息与活动一并清掉。
        let prefix = format!("{name}/");
        self.messages.retain(|key, _| !key.starts_with(&prefix));
        self.remove_events_of_server(&name);
        self.remove_forum_posts_of_server(&name);
        self.remove_bookmarks_of_server(&name);
        self.remove_welcome_of_server(&name);
        self.remove_boost_of_server(&name);

        if leaving_voice {
            self.leave_voice(cx);
        } else if let Some((index, channel)) = self.voice_channel.clone() {
            // 被删服务器之前的连接位置不受影响，之后的整体前移一位。
            if index > self.active_server {
                self.voice_channel = Some((index - 1, channel));
            }
        }

        self.active_server = self.active_server.min(self.servers.len() - 1);
        self.active_channel = self.first_text_channel().unwrap_or_default();
        self.view_mode = ViewMode::Server;
        self.reset_session(window, cx);
    }

    // -----------------------------------------------------------------------
    // 消息与回应
    // -----------------------------------------------------------------------

    /// 发送当前草稿到当前会话。
    pub(crate) fn toggle_voice_message(&mut self, cx: &mut Context<Self>) {
        if let Some(recorder) = self.voice_recorder.take() {
            match recorder.stop() {
                Ok((path, duration_ms)) => {
                    let waveform = crate::voice::record::waveform(&path, 32);
                    self.voice_preview = Some(VoiceDraft {
                        path,
                        duration_ms,
                        waveform,
                    });
                    self.voice_record_started = None;
                    self.voice_record_seconds = 0;
                    self.automod_notice = Some("录音完成，可试听、删除或发送".into());
                }
                Err(reason) => {
                    self.voice_record_started = None;
                    self.voice_record_seconds = 0;
                    self.voice_record_levels.clear();
                    self.automod_notice = Some(reason);
                }
            }
            cx.notify();
            return;
        }
        if self.voice_preview.is_some() {
            self.automod_notice = Some("请先发送或删除当前录音".into());
            cx.notify();
            return;
        }
        if !self.is_online() {
            self.automod_notice = Some("离线模式无法录制语音消息".into());
            cx.notify();
            return;
        }
        match crate::voice::record::Recorder::start() {
            Ok(recorder) => {
                let levels = recorder.levels();
                self.voice_recorder = Some(recorder);
                self.voice_record_started = Some(std::time::Instant::now());
                self.voice_record_seconds = 0;
                self.voice_record_levels.clear();
                self.automod_notice = Some("录音中…点击方块停止".into());
                cx.spawn(async move |this, cx| {
                    while let Ok(level) = levels.recv().await {
                        let keep = this
                            .update(cx, |app, cx| {
                                if app.voice_recorder.is_none() {
                                    return false;
                                }
                                app.voice_record_levels.push(level);
                                if app.voice_record_levels.len() > 48 {
                                    app.voice_record_levels.remove(0);
                                }
                                cx.notify();
                                true
                            })
                            .unwrap_or(false);
                        if !keep {
                            return;
                        }
                    }
                })
                .detach();
                cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(500))
                            .await;
                        let keep = this
                            .update(cx, |app, cx| {
                                if app.voice_recorder.is_none() {
                                    return false;
                                }
                                if let Some(started) = app.voice_record_started {
                                    app.voice_record_seconds =
                                        started.elapsed().as_secs().min(600) as u32;
                                    cx.notify();
                                }
                                true
                            })
                            .unwrap_or(false);
                        if !keep {
                            return;
                        }
                    }
                })
                .detach();
            }
            Err(reason) => {
                self.automod_notice = Some(reason);
                self.voice_record_started = None;
            }
        }
        cx.notify();
    }

    pub(crate) fn cancel_voice_recording(&mut self, cx: &mut Context<Self>) {
        if let Some(recorder) = self.voice_recorder.take()
            && let Ok((path, _)) = recorder.stop()
        {
            let _ = std::fs::remove_file(path);
        }
        self.voice_record_started = None;
        self.voice_record_seconds = 0;
        self.voice_record_levels.clear();
        self.automod_notice = Some("已取消录音".into());
        cx.notify();
    }

    /// 选中语音卡片并把键盘焦点交给应用根元素。
    pub(crate) fn focus_voice_card(
        &mut self,
        key: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.voice_keyboard_target = Some(key);
        self.root_focus.focus(window, cx);
        cx.notify();
    }

    /// 把消息翻译为当前界面语言。
    pub(crate) fn translate_message(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(message) = self.current_messages().get(index).cloned() else {
            return;
        };
        if message.id.is_empty() || message.text.trim().is_empty() {
            return;
        }
        if self.translating.iter().any(|id| id == &message.id) {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        let target = if self.language.key() == "zh" { "zh" } else { "en" };
        self.translating.push(message.id.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::translate_message(&message.id, target), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.translating.retain(|id| id != &message.id);
                match result {
                    Ok(value) => {
                        let text = value
                            .get("translation")
                            .and_then(|item| item.as_str())
                            .unwrap_or("")
                            .to_string();
                        if !text.is_empty() {
                            for messages in app
                                .messages
                                .values_mut()
                                .chain(app.dm_messages.values_mut())
                                .chain(app.group_messages.values_mut())
                            {
                                if let Some(item) =
                                    messages.iter_mut().find(|item| item.id == message.id)
                                {
                                    item.translation = text.clone();
                                    item.translation_lang = target.to_string();
                                }
                            }
                        }
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("翻译失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 请求语音消息转写；成功后本地更新文本，等待实时事件同步。
    pub(crate) fn toggle_voice_tag(
        &mut self,
        message_id: String,
        tag: String,
        current: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let mut tags = current;
        if let Some(index) = tags.iter().position(|item| *item == tag) {
            tags.remove(index);
        } else if tags.len() < 4 {
            tags.push(tag);
        } else {
            self.automod_notice = Some("最多 4 个语音标签".into());
            cx.notify();
            return;
        }
        self.voice_tag_target = Some(message_id.clone());
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::update_voice_tags(&message_id, &tags), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        for messages in app.messages.values_mut() {
                            if let Some(message) = messages
                                .iter_mut()
                                .find(|message| message.id == message_id)
                                && let Some(voice) = message.voice.as_mut()
                            {
                                voice.tags = tags.clone();
                            }
                        }
                    }
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("保存标签失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn begin_voice_transcript_edit(
        &mut self,
        message_id: String,
        transcript: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.voice_transcript_target = Some(message_id);
        self.voice_transcript_input
            .update(cx, |input, cx| input.set_value(&transcript, window, cx));
        cx.notify();
    }

    pub(crate) fn cancel_voice_transcript_edit(&mut self, cx: &mut Context<Self>) {
        self.voice_transcript_target = None;
        cx.notify();
    }

    pub(crate) fn save_voice_transcript(&mut self, cx: &mut Context<Self>) {
        let Some(message_id) = self.voice_transcript_target.clone() else {
            return;
        };
        let transcript = self
            .voice_transcript_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::update_voice_transcript(&message_id, &transcript),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        for messages in app.messages.values_mut() {
                            if let Some(message) = messages
                                .iter_mut()
                                .find(|message| message.id == message_id)
                                && let Some(voice) = message.voice.as_mut()
                            {
                                voice.transcript = transcript.clone();
                            }
                        }
                        app.voice_transcript_target = None;
                    }
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("保存转写失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn request_voice_transcript(
        &mut self,
        message_id: String,
        cx: &mut Context<Self>,
    ) {
        if message_id.is_empty() || self.voice_transcribing.iter().any(|id| id == &message_id) {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.voice_transcribing.push(message_id.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::transcribe_voice_message(&message_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.voice_transcribing.retain(|id| id != &message_id);
                match result {
                    Ok(value) => {
                        let transcript = value
                            .get("transcript")
                            .and_then(|item| item.as_str())
                            .unwrap_or("")
                            .to_string();
                        if !transcript.is_empty() {
                            for messages in app
                                .messages
                                .values_mut()
                                .chain(app.dm_messages.values_mut())
                                .chain(app.group_messages.values_mut())
                            {
                                if let Some(message) =
                                    messages.iter_mut().find(|item| item.id == message_id)
                                    && let Some(voice) = message.voice.as_mut()
                                {
                                    voice.transcript = transcript.clone();
                                }
                            }
                        }
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("转写失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_voice_playback(
        &mut self,
        key: String,
        url: String,
        duration_ms: u32,
        cx: &mut Context<Self>,
    ) {
        let duration_ms = duration_ms.max(1000);
        if let Some(state) = self.voice_playback.as_mut()
            && state.key == key
        {
            if state.handle.is_some() {
                let position = state.current_position_ms();
                state.position_ms = position;
                state.started = None;
                state.handle = None;
                state.generation += 1;
                cx.notify();
                return;
            }
            let position = state.position_ms;
            state.handle = Some(crate::ui::sound::play_remote_controlled(
                url.clone(),
                position,
                state.rate,
            ));
            state.started = Some(std::time::Instant::now());
            state.generation += 1;
            let generation = state.generation;
            self.spawn_voice_playback_ticker(key, generation, cx);
            cx.notify();
            return;
        }
        let rate = self.voice_playback_rate;
        self.voice_playback = Some(VoicePlaybackState {
            key: key.clone(),
            url: url.clone(),
            duration_ms,
            position_ms: 0,
            started: Some(std::time::Instant::now()),
            handle: Some(crate::ui::sound::play_remote_controlled(url, 0, rate)),
            generation: 1,
            rate,
        });
        self.spawn_voice_playback_ticker(key, 1, cx);
        cx.notify();
    }

    /// 切换语音播放速度；播放中从当前位置按新速度继续，暂停中只更新速度。
    pub(crate) fn cycle_voice_playback_rate(&mut self, key: &str, cx: &mut Context<Self>) {
        let current = self
            .voice_playback
            .as_ref()
            .filter(|state| state.key == key)
            .map(|state| state.rate)
            .unwrap_or(self.voice_playback_rate);
        let next = crate::ui::sound::next_rate(current);
        self.voice_playback_rate = next;
        let mut restart = None;
        if let Some(state) = self.voice_playback.as_mut()
            && state.key == key
        {
            let position = state.current_position_ms();
            state.position_ms = position;
            state.rate = next;
            state.generation += 1;
            if state.handle.is_some() {
                state.handle = Some(crate::ui::sound::play_remote_controlled(
                    state.url.clone(),
                    state.position_ms,
                    next,
                ));
                state.started = Some(std::time::Instant::now());
                restart = Some((state.key.clone(), state.generation));
            } else {
                state.started = None;
            }
        }
        if let Some((key, generation)) = restart {
            self.spawn_voice_playback_ticker(key, generation, cx);
        }
        cx.notify();
    }

    pub(crate) fn seek_voice_playback(
        &mut self,
        key: &str,
        fraction: f32,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.voice_playback.as_mut() else {
            return;
        };
        if state.key != key {
            return;
        }
        let position = (fraction.clamp(0.0, 1.0) * state.duration_ms as f32) as u32;
        state.position_ms = position.min(state.duration_ms);
        state.generation += 1;
        if state.handle.is_some() {
            state.handle = Some(crate::ui::sound::play_remote_controlled(
                state.url.clone(),
                state.position_ms,
                state.rate,
            ));
            state.started = Some(std::time::Instant::now());
            let generation = state.generation;
            self.spawn_voice_playback_ticker(key.to_string(), generation, cx);
        }
        cx.notify();
    }

    fn spawn_voice_playback_ticker(
        &mut self,
        key: String,
        generation: u64,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let keep = this
                    .update(cx, |app, cx| {
                        let Some(state) = app.voice_playback.as_mut() else {
                            return false;
                        };
                        if state.key != key
                            || state.generation != generation
                            || state.handle.is_none()
                        {
                            return false;
                        }
                        let elapsed = state
                            .started
                            .map(|started| started.elapsed().as_millis() as u32)
                            .unwrap_or(0);
                        let position =
                            (state.position_ms as f32 + elapsed as f32 * state.rate)
                                .min(state.duration_ms as f32) as u32;
                        if position >= state.duration_ms {
                            app.advance_voice_playlist(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep {
                    return;
                }
            }
        })
        .detach();
    }

    pub(crate) fn export_voice_bundle(&mut self, cx: &mut Context<Self>) {
        let selected = self.voice_manager_selected.clone();
        let items: Vec<(String, String, String, String, Vec<String>, u32)> = self
            .current_messages()
            .iter()
            .filter(|message| message.voice.is_some())
            .filter(|message| {
                selected.is_empty() || selected.contains(&message.id)
            })
            .filter_map(|message| {
                message.voice.as_ref().map(|voice| {
                    (
                        message.id.clone(),
                        voice.url.clone(),
                        message.author.to_string(),
                        message.time.to_string(),
                        voice.tags.clone(),
                        voice.duration_ms,
                    )
                })
            })
            .collect();
        if items.is_empty() {
            self.automod_notice = Some("没有可导出的语音消息".into());
            cx.notify();
            return;
        }
        if items.iter().any(|item| item.1.is_empty()) {
            self.automod_notice = Some("部分语音缺少下载地址，已跳过".into());
        }
        let Some(parent) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        self.automod_notice = Some(format!("正在打包 {} 条语音…", items.len()));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    use std::io::Read;
                    let stamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|value| value.as_secs())
                        .unwrap_or_default();
                    let folder = parent.join(format!("voice-export-{stamp}"));
                    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
                    let mut markdown = String::from("# 语音导出\n\n");
                    let mut saved = 0;
                    for (message_id, url, author, time, tags, duration_ms) in items {
                        if url.is_empty() {
                            continue;
                        }
                        let Ok(response) = ureq::get(&url).call() else {
                            continue;
                        };
                        let mut data = Vec::new();
                        if response
                            .into_reader()
                            .read_to_end(&mut data)
                            .is_err()
                            || data.is_empty()
                        {
                            continue;
                        }
                        let filename = crate::voice::download_filename(&message_id, &url);
                        if std::fs::write(folder.join(&filename), &data).is_err() {
                            continue;
                        }
                        saved += 1;
                        let seconds = duration_ms / 1000;
                        markdown.push_str(&format!(
                            "- **{author}** [{seconds_min}:{seconds_rest:02}] `{filename}` {tags}\n",
                            seconds_min = seconds / 60,
                            seconds_rest = seconds % 60,
                            tags = if tags.is_empty() {
                                String::new()
                            } else {
                                tags.iter()
                                    .map(|tag| format!("#{tag}"))
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            }
                        ));
                        if !time.is_empty() {
                            markdown.push_str(&format!("  - 时间：{time}\n"));
                        }
                    }
                    std::fs::write(folder.join("transcripts.md"), markdown)
                        .map_err(|error| error.to_string())?;
                    let archive = parent.join(format!("voice-export-{stamp}.zip"));
                    let zip_ok = std::process::Command::new("zip")
                        .arg("-q")
                        .arg("-r")
                        .arg(&archive)
                        .arg(format!("voice-export-{stamp}"))
                        .current_dir(&parent)
                        .status()
                        .is_ok_and(|status| status.success());
                    Ok::<(usize, Option<std::path::PathBuf>, std::path::PathBuf), String>((
                        saved,
                        zip_ok.then_some(archive),
                        folder,
                    ))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.automod_notice = Some(match result {
                    Ok((count, zip, folder)) => {
                        if let Some(zip) = zip {
                            format!("已导出 {count} 条语音：{}", zip.display())
                        } else {
                            format!(
                                "已导出 {count} 条语音（未生成 zip）：{}",
                                folder.display()
                            )
                        }
                    }
                    Err(error) => format!("语音打包失败：{error}"),
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_voice_manager(&mut self, cx: &mut Context<Self>) {
        self.voice_manager_open = !self.voice_manager_open;
        if !self.voice_manager_open {
            self.voice_manager_selected.clear();
        }
        cx.notify();
    }

    pub(crate) fn toggle_voice_manager_select(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.voice_manager_selected.insert(id.clone()) {
            self.voice_manager_selected.remove(&id);
        }
        cx.notify();
    }

    pub(crate) fn voice_manager_select_all(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .current_messages()
            .iter()
            .filter(|message| message.voice.is_some() && !message.id.is_empty())
            .map(|message| message.id.clone())
            .collect();
        if ids.iter().all(|id| self.voice_manager_selected.contains(id)) {
            self.voice_manager_selected.clear();
        } else {
            self.voice_manager_selected.extend(ids);
        }
        cx.notify();
    }

    pub(crate) fn voice_manager_transcribe(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.voice_manager_selected.iter().cloned().collect();
        for id in ids {
            self.request_voice_transcript(id, cx);
        }
        self.automod_notice = Some("已提交批量转写".into());
        cx.notify();
    }

    pub(crate) fn voice_manager_copy(&mut self, cx: &mut Context<Self>) {
        let mut lines = Vec::new();
        for message in self.current_messages() {
            if let Some(voice) = &message.voice
                && self.voice_manager_selected.contains(&message.id)
            {
                let seconds = voice.duration_ms / 1000;
                lines.push(format!(
                    "{} [{}:{:02}] {}",
                    message.author,
                    seconds / 60,
                    seconds % 60,
                    if voice.transcript.is_empty() {
                        "(未转写)"
                    } else {
                        voice.transcript.as_str()
                    }
                ));
            }
        }
        if lines.is_empty() {
            self.automod_notice = Some("请先选择语音消息".into());
        } else {
            cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\n")));
            self.automod_notice = Some(format!("已复制 {} 条语音转写", lines.len()));
        }
        cx.notify();
    }

    pub(crate) fn voice_manager_tag_important(&mut self, cx: &mut Context<Self>) {
        let targets: Vec<(String, Vec<String>)> = self
            .current_messages()
            .iter()
            .filter(|message| self.voice_manager_selected.contains(&message.id))
            .filter_map(|message| {
                message.voice.as_ref().map(|voice| {
                    let mut tags = voice.tags.clone();
                    if !tags.iter().any(|tag| tag == "重要") {
                        if tags.len() < 4 {
                            tags.push("重要".into());
                        }
                    }
                    (message.id.clone(), tags)
                })
            })
            .collect();
        if targets.is_empty() {
            self.automod_notice = Some("请先选择语音消息".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            for (message_id, tags) in targets {
                let _ = net
                    .execute(api::update_voice_tags(&message_id, &tags), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    for messages in app.messages.values_mut() {
                        if let Some(message) = messages
                            .iter_mut()
                            .find(|message| message.id == message_id)
                            && let Some(voice) = message.voice.as_mut()
                        {
                            voice.tags = tags.clone();
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn enqueue_voice_playlist(
        &mut self,
        key: String,
        url: String,
        duration_ms: u32,
        label: String,
        cx: &mut Context<Self>,
    ) {
        if !self.voice_playlist.iter().any(|item| item.key == key) {
            self.voice_playlist.push(VoicePlaylistItem {
                key: key.clone(),
                url: url.clone(),
                duration_ms,
                label,
            });
        }
        if self.voice_playback.is_none() {
            self.play_voice_playlist_key(&key, cx);
        } else {
            self.automod_notice = Some("已加入语音播放列表".into());
        }
        cx.notify();
    }

    fn play_voice_playlist_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(item) = self
            .voice_playlist
            .iter()
            .find(|item| item.key == key)
            .cloned()
        else {
            return;
        };
        self.toggle_voice_playback(item.key, item.url, item.duration_ms, cx);
        self.automod_notice = Some(format!("正在播放：{}", item.label));
    }

    pub(crate) fn advance_voice_playlist(&mut self, cx: &mut Context<Self>) {
        let current = self.voice_playback.as_ref().map(|state| state.key.clone());
        self.voice_playback = None;
        if let Some(key) = current
            && let Some(index) = self
                .voice_playlist
                .iter()
                .position(|item| item.key == key)
        {
            self.voice_playlist.remove(index);
        }
        if let Some(next) = self.voice_playlist.first().cloned() {
            self.play_voice_playlist_key(&next.key, cx);
        }
        cx.notify();
    }

    pub(crate) fn clear_voice_playlist(&mut self, cx: &mut Context<Self>) {
        self.voice_playlist.clear();
        self.automod_notice = Some("已清空语音播放列表".into());
        cx.notify();
    }

    pub(crate) fn play_voice_preview(&mut self) {
        if let Some(preview) = &self.voice_preview {
            crate::ui::sound::play_local(preview.path.clone());
        }
    }

    pub(crate) fn discard_voice_preview(&mut self, cx: &mut Context<Self>) {
        if let Some(preview) = self.voice_preview.take() {
            let _ = std::fs::remove_file(preview.path);
        }
        self.automod_notice = Some("已删除录音".into());
        cx.notify();
    }

    pub(crate) fn cancel_voice_upload(&mut self, cx: &mut Context<Self>) {
        if let Some(upload) = &self.voice_upload {
            upload
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
            self.automod_notice = Some("正在取消上传…".into());
            cx.notify();
        }
    }

    pub(crate) fn send_voice_preview(&mut self, cx: &mut Context<Self>) {
        let Some(preview) = self.voice_preview.take() else {
            return;
        };
        let VoiceDraft {
            path,
            duration_ms,
            waveform,
        } = preview;
        let Some(net) = self.net.clone() else {
            self.automod_notice = Some("离线模式无法发送语音消息".into());
            cx.notify();
            return;
        };
        enum VoiceTarget {
            Channel { key: String, channel_id: String },
            Group { group_id: String },
            Dm { friend: String, dm_id: String },
        }
        let target = if let Some(group_id) = self.active_group.clone() {
            VoiceTarget::Group { group_id }
        } else if self.view_mode == ViewMode::DirectMessage {
            let Some(friend) = self.active_dm.clone() else {
                self.automod_notice = Some("请先打开一个私信".into());
                cx.notify();
                return;
            };
            let Some(dm_id) = self.remote.dms.get(&friend).cloned() else {
                self.automod_notice = Some("私信会话不存在".into());
                cx.notify();
                return;
            };
            VoiceTarget::Dm { friend, dm_id }
        } else {
            let key = self.session_key();
            let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
                self.automod_notice = Some("当前频道不支持语音消息".into());
                cx.notify();
                return;
            };
            VoiceTarget::Channel { key, channel_id }
        };
        let nonce = next_nonce("v", self.current_messages().len());
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("voice-message.ogg")
            .to_string();
        let total = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
        let sent = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.voice_upload = Some(VoiceUploadState {
            sent: sent.clone(),
            total,
            cancel: cancel.clone(),
            done: done.clone(),
        });
        {
            let done_tick = done.clone();
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(200))
                        .await;
                    if done_tick.load(std::sync::atomic::Ordering::Relaxed) {
                        return;
                    }
                    let _ = this.update(cx, |app, cx| {
                        if app.voice_upload.is_some() {
                            cx.notify();
                        }
                    });
                }
            })
            .detach();
        }
        self.automod_notice = Some("正在上传语音消息…".into());
        cx.spawn(async move |this, cx| {
            let uploaded = net
                .upload_attachment_tracked(
                    path.clone(),
                    filename,
                    "audio/ogg".to_string(),
                    sent,
                    cancel.clone(),
                )
                .await;
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            let cancelled = cancel.load(std::sync::atomic::Ordering::Relaxed);
            match uploaded {
                Err(error) => {
                    let restore = path.exists();
                    let _ = this.update(cx, |app, cx| {
                        app.voice_upload = None;
                        if restore {
                            app.voice_preview = Some(VoiceDraft {
                                path: path.clone(),
                                duration_ms,
                                waveform: waveform.clone(),
                            });
                        }
                        app.automod_notice = Some(if cancelled {
                            "已取消上传，录音已保留".into()
                        } else {
                            format!("语音消息上传失败：{}", error.user_message())
                        });
                        cx.notify();
                    });
                }
                Ok(file_id) => {
                    let outcome = match target {
                        VoiceTarget::Channel { key, channel_id } => net
                            .execute_as::<crate::net::dto::MessageDto>(
                                api::send_voice_channel(
                                    &channel_id,
                                    &file_id,
                                    duration_ms,
                                    &waveform,
                                    &nonce,
                                ),
                                true,
                            )
                            .await
                            .map(|dto| {
                                let mut message = crate::net::hydrate::message_from(&dto);
                                message.author = "你";
                                (0, key, message)
                            }),
                        VoiceTarget::Group { group_id } => net
                            .execute_as::<crate::net::dto::GroupMessageDto>(
                                api::send_voice_group(
                                    &group_id,
                                    &file_id,
                                    duration_ms,
                                    &waveform,
                                    &nonce,
                                ),
                                true,
                            )
                            .await
                            .map(|dto| {
                                let mut message =
                                    crate::net::hydrate::group_message_from(&dto);
                                message.author = "你";
                                (1, group_id, message)
                            }),
                        VoiceTarget::Dm { friend, dm_id } => net
                            .execute_as::<crate::net::dto::DmMessageDto>(
                                api::send_voice_dm(
                                    &dm_id,
                                    &file_id,
                                    duration_ms,
                                    &waveform,
                                    &nonce,
                                ),
                                true,
                            )
                            .await
                            .map(|dto| {
                                let mut message = crate::net::hydrate::dm_message_from(&dto);
                                message.author = "你";
                                (2, friend, message)
                            }),
                    };
                    let _ = this.update(cx, |app, cx| {
                        app.voice_upload = None;
                        match outcome {
                            Ok((kind, key, message)) => {
                                let _ = std::fs::remove_file(&path);
                                if kind == 0 {
                                    app.upsert_message(&key, message);
                                } else if kind == 1 {
                                    let list = app.group_messages.entry(key).or_default();
                                    merge_message(list, message);
                                } else {
                                    let list = app.dm_messages.entry(key).or_default();
                                    merge_message(list, message);
                                }
                                app.automod_notice = Some("语音消息已发送".into());
                            }
                            Err(error) => {
                                if path.exists() {
                                    app.voice_preview = Some(VoiceDraft {
                                        path: path.clone(),
                                        duration_ms,
                                        waveform: waveform.clone(),
                                    });
                                }
                                app.automod_notice = Some(format!(
                                    "语音消息发送失败：{}",
                                    error.user_message()
                                ));
                            }
                        }
                        cx.notify();
                    });
                }
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn send_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.composer.read(cx).value().trim().to_string();
        // 服务器频道里的 `/command` 由命令执行器处理，不走普通消息
        if self.view_mode == ViewMode::Server
            && text.starts_with('/')
            && self.run_slash_command(&text, window, cx)
        {
            return;
        }
        // 允许「只发附件不写字」，与 Discord 行为一致。
        if (text.is_empty() && self.attachment_drafts.is_empty())
            || self.view_mode == ViewMode::Friends
        {
            return;
        }

        // 自动审核：仅服务器频道生效。拦截则保留草稿、提示并中止发送。
        if self.view_mode == ViewMode::Server && !text.is_empty() {
            if let Some((action, rule, keyword)) = self.automod_check(&text) {
                match action {
                    AutoModAction::Block => {
                        self.automod_notice =
                            Some(format!("消息被「{rule}」拦截（命中关键词：{keyword}）"));
                        cx.notify();
                        return;
                    }
                    AutoModAction::Warn => {
                        self.automod_notice =
                            Some(format!("提醒：「{rule}」命中关键词 {keyword}，消息仍会发送"));
                    }
                }
            }
        }

        let slowmode_key = self.session_key();
        if let Some(until) = self.slowmode_until.get(&slowmode_key) {
            let remaining = until
                .saturating_duration_since(std::time::Instant::now())
                .as_secs()
                + 1;
            if remaining > 0 {
                self.automod_notice = Some(format!("慢速模式：还需等待 {remaining} 秒"));
                cx.notify();
                return;
            }
        }

        self.composer
            .update(cx, |input, cx| input.set_value("", window, cx));
        // 已发送的文本不再算草稿，清掉侧栏可能的草稿标记。
        let sent_session = self.current_session.clone();
        self.drafts.remove(&sent_session);
        let mut message = Message::new("你", "刚刚", text.clone(), palette::accent());
        let attachments = std::mem::take(&mut self.attachment_drafts);
        message.attachments = attachments.clone();
        message.attachment = attachments.first().cloned();
        // 把回复引用写进新消息，再清空草稿状态。
        let reply_target = self.reply_to.take();
        let reply_id = reply_target
            .as_ref()
            .and_then(|reply| reply.message_id.clone());
        if let Some(reply) = reply_target {
            message.reply_to = Some(reply);
        }

        let key = self.session_key();
        let slowmode_seconds = self.remote.slowmode_channels.get(&key).copied().unwrap_or(0);
        if slowmode_seconds > 0 {
            self.slowmode_until.insert(
                key.clone(),
                std::time::Instant::now() + std::time::Duration::from_secs(slowmode_seconds),
            );
            let slowmode_key = key.clone();
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(slowmode_seconds))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.slowmode_until.remove(&slowmode_key);
                    cx.notify();
                });
            })
            .detach();
        }
        let channel_id = self.remote.channels.get(&key).cloned();
        let pending = std::mem::take(&mut self.pending_uploads);
        let online_send =
            self.is_online() && channel_id.is_some() && (!text.is_empty() || !pending.is_empty());
        let nonce = if online_send {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_millis())
                .unwrap_or_default();
            Some(format!("c-{stamp}-{}", self.messages.get(&key).map_or(0, Vec::len)))
        } else {
            None
        };
        if let Some(nonce) = nonce.clone() {
            message.client_nonce = Some(nonce);
            message.delivery = DeliveryStatus::Sending;
        }
        if let Some(messages) = self.current_messages_mut() {
            messages.push(message);
        }
        if let (true, Some(channel_id), Some(nonce), Some(net)) = (
            online_send,
            channel_id,
            nonce,
            self.net.clone(),
        ) {
            let key_for_send = key.clone();
            let reply_for_send = reply_id.clone();
            let tracks = if pending.is_empty() {
                Vec::new()
            } else {
                self.failed_uploads.insert(nonce.clone(), pending.clone());
                let jobs = upload_jobs_for(&pending);
                let tracks = upload_tracks(&jobs);
                self.upload_jobs = jobs;
                self.start_upload_ticker(cx);
                tracks
            };
            cx.spawn(async move |this, cx| {
                // 有本地文件时先逐个上传拿 file_id，再带全部附件发消息；任一失败整体回滚。
                let result = if pending.is_empty() {
                    net.execute(
                        api::send_message(
                            &channel_id,
                            &text,
                            reply_for_send.as_deref(),
                            Some(&nonce),
                        ),
                        true,
                    )
                    .await
                } else {
                    match upload_all(&net, &pending, &tracks).await {
                        Ok(file_ids) => {
                            net.execute(
                                api::send_message_with_attachments(
                                    &channel_id,
                                    &text,
                                    reply_for_send.as_deref(),
                                    Some(&nonce),
                                    &file_ids,
                                ),
                                true,
                            )
                            .await
                        }
                        Err(error) => Err(error),
                    }
                };
                let _ = this.update(cx, |app, cx| {
                    app.upload_jobs.clear();
                    app.upload_ticker = false;
                    app.finish_send(&key_for_send, &nonce, result);
                    cx.notify();
                });
            })
            .detach();
        } else if self.is_online()
            && self.view_mode == ViewMode::DirectMessage
            && let Some(group_id) = self.active_group.clone()
            && (!text.is_empty() || !pending.is_empty())
            && let Some(net) = self.net.clone()
        {
            let nonce = next_nonce(
                "g",
                self.group_messages.get(&group_id).map_or(0, Vec::len),
            );
            if let Some(message) = self
                .group_messages
                .get_mut(&group_id)
                .and_then(|messages| messages.last_mut())
            {
                message.client_nonce = Some(nonce.clone());
                message.delivery = DeliveryStatus::Sending;
            }
            let tracks = if pending.is_empty() {
                Vec::new()
            } else {
                let jobs = upload_jobs_for(&pending);
                let tracks = upload_tracks(&jobs);
                self.upload_jobs = jobs;
                self.start_upload_ticker(cx);
                tracks
            };
            let group_for_send = group_id.clone();
            let reply_for_group = reply_id.clone();
            cx.spawn(async move |this, cx| {
                let result = if pending.is_empty() {
                    net.execute(
                        api::send_group_message(
                            &group_id,
                            &text,
                            &nonce,
                            &[],
                            reply_for_group.as_deref(),
                        ),
                        true,
                    )
                    .await
                } else {
                    match upload_all(&net, &pending, &tracks).await {
                        Ok(file_ids) => {
                            net.execute(
                                api::send_group_message(
                                    &group_id,
                                    &text,
                                    &nonce,
                                    &file_ids,
                                    reply_for_group.as_deref(),
                                ),
                                true,
                            )
                            .await
                        }
                        Err(error) => Err(error),
                    }
                };
                let _ = this.update(cx, |app, cx| {
                    app.upload_jobs.clear();
                    app.upload_ticker = false;
                    app.finish_group_send(&group_for_send, &nonce, result);
                    cx.notify();
                });
            })
            .detach();
        } else if self.is_online()
            && self.view_mode == ViewMode::DirectMessage
            && (!text.is_empty() || !pending.is_empty())
            && let Some(friend) = self.active_dm.clone()
            && let Some(dm_id) = self.remote.dms.get(&friend).cloned()
            && let Some(net) = self.net.clone()
        {
            let nonce = format!(
                "d-{}-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_millis())
                    .unwrap_or_default(),
                self.dm_messages.get(&friend).map_or(0, Vec::len)
            );
            if let Some(message) = self
                .dm_messages
                .get_mut(&friend)
                .and_then(|messages| messages.last_mut())
            {
                message.client_nonce = Some(nonce.clone());
                message.delivery = DeliveryStatus::Sending;
            }
            let tracks = if pending.is_empty() {
                Vec::new()
            } else {
                self.failed_uploads.insert(nonce.clone(), pending.clone());
                let jobs = upload_jobs_for(&pending);
                let tracks = upload_tracks(&jobs);
                self.upload_jobs = jobs;
                self.start_upload_ticker(cx);
                tracks
            };
            let friend_for_send = friend.clone();
            let reply_for_dm = reply_id.clone();
            cx.spawn(async move |this, cx| {
                let result = if pending.is_empty() {
                    net.execute(
                        api::send_dm_message_with_reply(
                            &dm_id,
                            &text,
                            reply_for_dm.as_deref(),
                            Some(&nonce),
                        ),
                        true,
                    )
                    .await
                } else {
                    match upload_all(&net, &pending, &tracks).await {
                        Ok(file_ids) => {
                            net.execute(
                                api::send_dm_message_full(
                                    &dm_id,
                                    &text,
                                    reply_for_dm.as_deref(),
                                    Some(&nonce),
                                    &file_ids,
                                ),
                                true,
                            )
                            .await
                        }
                        Err(error) => Err(error),
                    }
                };
                let _ = this.update(cx, |app, cx| {
                    app.upload_jobs.clear();
                    app.upload_ticker = false;
                    app.finish_dm_send(&friend_for_send, &nonce, result);
                    cx.notify();
                });
            })
            .detach();
        }
        self.mention_prefix = None;
        self.mention_candidates.clear();
        self.show_attachment_picker = false;
        self.clear_search(window, cx);
        self.chat_list.scroll_to_end();
        cx.notify();
    }

    /// 附件选择弹层显隐：打开时收起表情层与其他浮层，避免叠层。
    // ------------------------------- 贴纸弹层 -------------------------------

    /// 打开/关闭贴纸弹层；传包名则先切到该包（礼物按钮直达「礼物」包）。
    pub(crate) fn toggle_sticker_picker(
        &mut self,
        pack: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        let same = self.show_sticker_picker && pack.is_none_or(|name| name == self.sticker_pack);
        if same {
            self.show_sticker_picker = false;
            self.show_gif_picker = false;
        } else {
            self.show_sticker_picker = true;
            self.show_gif_picker = false;
            if let Some(name) = pack {
                self.sticker_pack = name;
            }
            self.emoji_picker_open = false;
            self.emoji_target = None;
            self.show_attachment_picker = false;
            self.show_status_menu = false;
            self.channel_menu = None;
            self.category_menu = None;
            self.member_menu = None;
            self.show_server_menu = false;
            self.profile_target = None;
            self.close_message_menu();
            self.show_pins = false;
            self.show_inbox = false;
        }
        cx.notify();
    }

    /// 关闭贴纸弹层（同时收起 GIF 弹层）。
    pub(crate) fn close_sticker_picker(&mut self) {
        self.show_sticker_picker = false;
        self.show_gif_picker = false;
    }

    /// 切换贴纸包。
    pub(crate) fn set_sticker_pack(&mut self, pack: &'static str, cx: &mut Context<Self>) {
        self.sticker_pack = pack;
        cx.notify();
    }

    // ------------------------------- GIF 弹层 -------------------------------

    /// 打开 / 关闭 GIF 搜索弹层；打开时收起其他浮层，避免叠层。
    pub(crate) fn toggle_gif_picker(&mut self, cx: &mut Context<Self>) {
        self.show_gif_picker = !self.show_gif_picker;
        if self.show_gif_picker {
            self.show_sticker_picker = false;
            self.emoji_picker_open = false;
            self.emoji_target = None;
            self.show_attachment_picker = false;
            self.show_status_menu = false;
            self.channel_menu = None;
            self.category_menu = None;
            self.member_menu = None;
            self.show_server_menu = false;
            self.profile_target = None;
            self.close_message_menu();
            self.show_pins = false;
            self.show_inbox = false;
        }
        cx.notify();
    }

    /// 关闭 GIF 弹层（保留搜索词，下次打开可继续用）。
    pub(crate) fn close_gif_picker(&mut self) {
        self.show_gif_picker = false;
    }

    /// 切换 GIF 分类：清空搜索词，回到该分类的完整列表。
    pub(crate) fn set_gif_category(
        &mut self,
        category: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.gif_category = category;
        self.gif_query.clear();
        self.gif_search
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    /// 当前可见 GIF：有搜索词时跨分类匹配标题 / 标签 / 分类，否则按当前分类过滤。
    pub(crate) fn visible_gifs(&self) -> Vec<Gif> {
        let query = self.gif_query.trim().to_lowercase();
        self.gifs
            .iter()
            .cloned()
            .filter(|gif| {
                if query.is_empty() {
                    gif.category == self.gif_category
                } else {
                    gif.title.to_lowercase().contains(&query)
                        || gif.tags.to_lowercase().contains(&query)
                        || gif.category.to_lowercase().contains(&query)
                }
            })
            .collect()
    }

    /// 搜索框 Enter：发送第一个匹配结果。
    pub(crate) fn send_first_gif(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(gif) = self.visible_gifs().first().cloned() {
            self.send_gif(gif, window, cx);
        }
    }

    /// 点击 GIF 即发送：在线走接口落库，离线生成本地演示消息。
    pub(crate) fn send_gif(
        &mut self,
        gif: Gif,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view_mode == ViewMode::Friends {
            return;
        }
        self.show_gif_picker = false;
        self.gif_query.clear();
        self.gif_search
            .update(cx, |input, cx| input.set_value("", window, cx));
        let key = self.session_key();
        let channel_id = self.remote.channels.get(&key).cloned();
        let dm = self.active_dm.clone();
        let dm_id = dm
            .as_ref()
            .and_then(|friend| self.remote.dms.get(friend))
            .cloned();
        let online = self.is_online()
            && self.view_mode == ViewMode::Server
            && channel_id.is_some()
            && !gif.id.is_empty();
        let online_dm = self.is_online()
            && self.view_mode == ViewMode::DirectMessage
            && dm_id.is_some()
            && !gif.id.is_empty();
        let nonce = (online || online_dm)
            .then(|| next_nonce("g", self.messages.get(&key).map_or(0, Vec::len)));
        let mut message = Message::new("你", "刚刚", "", palette::accent()).gif(gif.clone());
        if let Some(nonce) = nonce.clone() {
            message.client_nonce = Some(nonce);
            message.delivery = DeliveryStatus::Sending;
        }
        if let Some(reply) = self.reply_to.take() {
            message = message.replying_to(reply.author, reply.excerpt);
        }
        if let Some(messages) = self.current_messages_mut() {
            messages.push(message);
        }
        if let (Some(channel_id), Some(nonce), Some(net)) = (channel_id.clone(), nonce.clone(), self.net.clone()) {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::send_gif_message(&channel_id, &gif.id, &nonce), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.finish_send(&key, &nonce, result);
                    cx.notify();
                });
            })
            .detach();
        } else if let (Some(dm_id), Some(friend), Some(nonce), Some(net)) =
            (dm_id, dm, nonce, self.net.clone())
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::send_dm_gif_message(&dm_id, &gif.id, &nonce), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.finish_dm_send(&friend, &nonce, result);
                    cx.notify();
                });
            })
            .detach();
        }
        self.mention_prefix = None;
        self.mention_candidates.clear();
        self.chat_list.scroll_to_end();
        self.composer.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// 点击贴纸即发送：在线走接口落库，离线生成本地演示消息。
    pub(crate) fn send_sticker(
        &mut self,
        sticker: Sticker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view_mode == ViewMode::Friends {
            return;
        }
        self.show_sticker_picker = false;
        self.show_gif_picker = false;
        let key = self.session_key();
        let channel_id = self.remote.channels.get(&key).cloned();
        let dm = self.active_dm.clone();
        let dm_id = dm
            .as_ref()
            .and_then(|friend| self.remote.dms.get(friend))
            .cloned();
        let online = self.is_online()
            && self.view_mode == ViewMode::Server
            && channel_id.is_some()
            && !sticker.id.is_empty();
        let online_dm = self.is_online()
            && self.view_mode == ViewMode::DirectMessage
            && dm_id.is_some()
            && !sticker.id.is_empty();
        let nonce = (online || online_dm)
            .then(|| next_nonce("s", self.messages.get(&key).map_or(0, Vec::len)));
        let mut message = Message::new("你", "刚刚", "", palette::accent()).sticker(sticker.clone());
        if let Some(nonce) = nonce.clone() {
            message.client_nonce = Some(nonce);
            message.delivery = DeliveryStatus::Sending;
        }
        if let Some(reply) = self.reply_to.take() {
            message = message.replying_to(reply.author, reply.excerpt);
        }
        if let Some(messages) = self.current_messages_mut() {
            messages.push(message);
        }
        if let (Some(channel_id), Some(nonce), Some(net)) =
            (channel_id.clone(), nonce.clone(), self.net.clone())
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::send_sticker_message(&channel_id, &sticker.id, &nonce),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.finish_send(&key, &nonce, result);
                    cx.notify();
                });
            })
            .detach();
        } else if let (Some(dm_id), Some(friend), Some(nonce), Some(net)) =
            (dm_id, dm, nonce, self.net.clone())
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::send_dm_sticker_message(&dm_id, &sticker.id, &nonce),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.finish_dm_send(&friend, &nonce, result);
                    cx.notify();
                });
            })
            .detach();
        }
        self.mention_prefix = None;
        self.mention_candidates.clear();
        self.chat_list.scroll_to_end();
        self.composer.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    pub(crate) fn toggle_attachment_picker(&mut self, cx: &mut Context<Self>) {
        self.show_attachment_picker = !self.show_attachment_picker;
        if self.show_attachment_picker {
            self.emoji_picker_open = false;
            self.emoji_target = None;
            self.show_sticker_picker = false;
            self.show_gif_picker = false;
            self.show_status_menu = false;
            self.channel_menu = None;
            self.category_menu = None;
            self.show_server_menu = false;
            self.profile_target = None;
            self.close_message_menu();
            self.show_pins = false;
            self.show_inbox = false;
        }
        cx.notify();
    }

    /// 打开系统文件选择器，登记待上传文件并展示附件条。
    pub(crate) fn pick_local_attachment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.upload_error = None;
        if self.net.is_none() {
            self.upload_error = Some("离线演示模式无法上传文件，请先登录".into());
            cx.notify();
            return;
        }
        let Some(paths) = rfd::FileDialog::new().pick_files() else {
            return;
        };
        let mut added = 0;
        for path in paths {
            if self.attachment_drafts.len() >= 10 {
                self.upload_error = Some("一次最多选择 10 个附件".into());
                break;
            }
            let Some(metadata) = std::fs::metadata(&path).ok() else {
                continue;
            };
            let filename = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("file")
                .to_string();
            let mime = mime_for_path(&path).to_string();
            let size_label = crate::data::persist::leak(human_size(metadata.len()));
            let attachment = if mime.starts_with("image/") {
                Attachment::image(filename.clone(), size_label)
            } else {
                Attachment::file(filename.clone(), size_label)
            };
            self.attachment_drafts.push(attachment);
            self.pending_uploads.push(PendingUpload {
                path,
                filename,
                mime,
                size: metadata.len(),
            });
            added += 1;
        }
        if added == 0 {
            self.upload_error = Some("无法读取所选文件".into());
            cx.notify();
            return;
        }
        self.show_attachment_picker = false;
        self.composer.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// 选中一个模拟文件作为待发送附件：关闭弹层并聚焦输入框。
    pub(crate) fn pick_attachment(
        &mut self,
        attachment: Attachment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self
            .attachment_drafts
            .iter()
            .any(|current| current.name == attachment.name)
        {
            self.attachment_drafts.push(attachment);
        }
        self.show_attachment_picker = false;
        self.composer.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// 上传期间定时重绘，让进度条与原子计数保持同步。
    fn start_upload_ticker(&mut self, cx: &mut Context<Self>) {
        if self.upload_ticker {
            return;
        }
        self.upload_ticker = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let mut stop = false;
                let _ = this.update(cx, |app, cx| {
                    if app.upload_jobs.is_empty() {
                        app.upload_ticker = false;
                        stop = true;
                    }
                    cx.notify();
                });
                if stop {
                    break;
                }
            }
        })
        .detach();
    }

    /// 取消待发送附件。
    pub(crate) fn clear_attachment(&mut self, cx: &mut Context<Self>) {
        self.attachment_drafts.clear();
        self.pending_uploads.clear();
        self.upload_error = None;
        cx.notify();
    }

    /// 打开附件预览弹层；同时收起其他浮层，避免叠层。
    pub(crate) fn open_attachment_preview(
        &mut self,
        attachment: Attachment,
        cx: &mut Context<Self>,
    ) {
        self.attachment_preview = Some(attachment);
        self.attachment_notice = None;
        self.show_forward = false;
        self.show_pins = false;
        self.show_inbox = false;
        self.profile_target = None;
        self.show_status_menu = false;
        self.show_server_menu = false;
        self.close_message_menu();
        cx.notify();
    }

    /// 关闭附件预览弹层。
    pub(crate) fn close_attachment_preview(&mut self, cx: &mut Context<Self>) {
        self.attachment_preview = None;
        cx.notify();
    }

    /// 演示「下载」：把文件名复制到剪贴板，弹层关闭。
    /// 下载附件并保存到用户选择的位置；大文件在后台线程读取。
    pub(crate) fn save_attachment_to_disk(&mut self, cx: &mut Context<Self>) {
        let Some(attachment) = self.attachment_preview.clone() else {
            return;
        };
        if attachment.url.is_empty() {
            self.attachment_notice = Some("该附件没有可下载的地址".into());
            cx.notify();
            return;
        }
        let url = attachment.url.clone();
        let filename = attachment.name.clone();
        cx.spawn(async move |this, cx| {
            let fetch_url = url.clone();
            let bytes = cx
                .background_executor()
                .spawn(async move {
                    use std::io::Read;
                    let response = ureq::get(&fetch_url).call().ok()?;
                    let mut data = Vec::new();
                    response.into_reader().read_to_end(&mut data).ok()?;
                    Some(data)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                let Some(bytes) = bytes else {
                    app.attachment_notice = Some("下载失败，请稍后重试".into());
                    cx.notify();
                    return;
                };
                let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&filename)
                    .save_file()
                else {
                    return;
                };
                app.attachment_notice = Some(match std::fs::write(&path, bytes) {
                    Ok(_) => format!("已保存到 {}", path.display()),
                    Err(error) => format!("写入失败：{error}"),
                });
                cx.notify();
            });
        })
        .detach();
        self.attachment_notice = Some("正在下载…".into());
        cx.notify();
    }

    /// 下载语音消息到本地；默认文件名由消息 ID 与 URL 扩展名决定。
    pub(crate) fn download_voice_message(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((message_id, voice)) = self
            .current_messages()
            .get(index)
            .and_then(|message| message.voice.clone().map(|voice| (message.id.clone(), voice)))
        else {
            return;
        };
        if voice.url.is_empty() {
            self.voice_download_notice = Some("该语音没有可下载的地址".into());
            cx.notify();
            return;
        }
        if let Some(previous) = self.voice_download.take() {
            previous
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let url = voice.url.clone();
        let filename = crate::voice::download_filename(&message_id, &url);
        let sent = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let total = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.voice_download = Some(VoiceDownloadState {
            sent: sent.clone(),
            total: total.clone(),
            cancel: cancel.clone(),
        });
        self.voice_download_notice = Some("正在下载语音…".into());
        self.spawn_voice_download_ticker(cx);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let fetch_url = url.clone();
            let sent_for_read = sent.clone();
            let total_for_read = total.clone();
            let cancel_for_read = cancel.clone();
            let bytes = cx
                .background_executor()
                .spawn(async move {
                    use std::io::Read;
                    let Ok(response) = ureq::get(&fetch_url).call() else {
                        return None;
                    };
                    if let Some(length) = response
                        .header("Content-Length")
                        .and_then(|value| value.parse::<u64>().ok())
                    {
                        total_for_read.store(length, std::sync::atomic::Ordering::Relaxed);
                    }
                    let mut reader = response.into_reader();
                    let mut data = Vec::new();
                    let mut buffer = [0u8; 65_536];
                    loop {
                        if cancel_for_read.load(std::sync::atomic::Ordering::Relaxed) {
                            return None;
                        }
                        match reader.read(&mut buffer) {
                            Ok(0) => break,
                            Ok(read) => {
                                data.extend_from_slice(&buffer[..read]);
                                sent_for_read
                                    .fetch_add(read as u64, std::sync::atomic::Ordering::Relaxed);
                            }
                            Err(_) => return None,
                        }
                    }
                    Some(data)
                })
                .await;
            let cancelled = cancel.load(std::sync::atomic::Ordering::Relaxed);
            let _ = this.update(cx, |app, cx| {
                app.voice_download = None;
                if cancelled {
                    app.voice_download_notice = Some("已取消语音下载".into());
                    cx.notify();
                    return;
                }
                let Some(bytes) = bytes else {
                    app.voice_download_notice = Some("语音下载失败，请稍后重试".into());
                    cx.notify();
                    return;
                };
                let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&filename)
                    .save_file()
                else {
                    app.voice_download_notice = None;
                    cx.notify();
                    return;
                };
                app.voice_download_notice = Some(match std::fs::write(&path, bytes) {
                    Ok(_) => format!("语音已保存到 {}", path.display()),
                    Err(error) => format!("语音写入失败：{error}"),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn spawn_voice_download_ticker(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let keep = this
                    .update(cx, |app, cx| {
                        let Some(state) = app.voice_download.as_ref() else {
                            return false;
                        };
                        let sent = state.sent.load(std::sync::atomic::Ordering::Relaxed);
                        let total = state.total.load(std::sync::atomic::Ordering::Relaxed);
                        let cancelling = state.cancel.load(std::sync::atomic::Ordering::Relaxed);
                        app.voice_download_notice = Some(if cancelling {
                            "正在取消语音下载…".into()
                        } else if total > 0 {
                            format!("正在下载语音… {:.0}%", sent as f64 * 100.0 / total as f64)
                        } else {
                            format!("正在下载语音… {} KB", sent / 1024)
                        });
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep {
                    return;
                }
            }
        })
        .detach();
    }

    pub(crate) fn cancel_voice_download(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.voice_download.as_ref() else {
            return;
        };
        state
            .cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.voice_download_notice = Some("正在取消语音下载…".into());
        cx.notify();
    }

    /// 关闭语音下载提示条。
    pub(crate) fn dismiss_voice_download_notice(&mut self, cx: &mut Context<Self>) {
        self.voice_download_notice = None;
        cx.notify();
    }

    /// 导出当前会话聊天记录；在线走后端完整导出，离线导出已加载消息。
    pub(crate) fn export_chat_history(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.view_mode, ViewMode::Server | ViewMode::DirectMessage) {
            self.export_notice = Some("当前页面没有可导出的会话".into());
            cx.notify();
            return;
        }
        let kind;
        let name;
        let mut request = None;
        if self.is_group() {
            kind = "group";
            let group_id = self.active_group.clone();
            name = group_id
                .as_ref()
                .and_then(|id| self.group_dms.iter().find(|group| &group.id == id))
                .map(|group| {
                    if group.name.is_empty() {
                        "群组私信".to_string()
                    } else {
                        group.name.clone()
                    }
                })
                .unwrap_or_else(|| "群组私信".to_string());
            if self.is_online() {
                request = group_id
                    .as_deref()
                    .map(|id| crate::net::api::export_group_messages(id));
            }
        } else if self.is_dm() {
            kind = "dm";
            name = self
                .active_dm
                .clone()
                .unwrap_or_else(|| "私信".to_string());
            let dm_id = self
                .active_dm
                .as_ref()
                .and_then(|friend| self.remote.dms.get(friend).cloned());
            if self.is_online() {
                request = dm_id
                    .as_deref()
                    .map(crate::net::api::export_dm_messages);
            }
        } else {
            kind = "channel";
            name = self.active_channel.clone();
            let key = format!("{}/{}", self.active_server_ref().name, self.active_channel);
            let channel_id = self.remote.channels.get(&key).cloned();
            if self.is_online() {
                request = channel_id
                    .as_deref()
                    .map(crate::net::api::export_channel_messages);
            }
        }

        if self.is_online() && request.is_none() {
            self.export_notice = Some("当前会话尚未同步，暂时无法导出".into());
            cx.notify();
            return;
        }

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let filename = crate::data::export::default_filename(kind, &name, stamp);
        let Some(path) = rfd::FileDialog::new().set_file_name(&filename).save_file() else {
            return;
        };

        if let Some(request) = request
            && let Some(net) = self.net.clone()
        {
            self.export_notice = Some("正在导出聊天记录…".into());
            cx.spawn(async move |this, cx| {
                let result = net.execute(request, true).await;
                let _ = this.update(cx, |app, cx| {
                    app.export_notice = Some(match result {
                        Ok(value) => {
                            let text = serde_json::to_string_pretty(&value)
                                .unwrap_or_else(|_| value.to_string());
                            match std::fs::write(&path, text) {
                                Ok(_) => format!("聊天记录已导出到 {}", path.display()),
                                Err(error) => format!("导出写入失败：{error}"),
                            }
                        }
                        Err(error) => format!("导出失败：{}", error.user_message()),
                    });
                    cx.notify();
                });
            })
            .detach();
            cx.notify();
            return;
        }

        let snapshot = crate::data::export::local_snapshot(
            kind,
            &name,
            stamp,
            &self.current_messages(),
        );
        let text = serde_json::to_string_pretty(&snapshot).unwrap_or_else(|_| snapshot.to_string());
        self.export_notice = Some(match std::fs::write(&path, text) {
            Ok(_) => format!("本地聊天记录已导出到 {}", path.display()),
            Err(error) => format!("导出写入失败：{error}"),
        });
        cx.notify();
    }

    /// 关闭导出提示条。
    pub(crate) fn dismiss_export_notice(&mut self, cx: &mut Context<Self>) {
        self.export_notice = None;
        cx.notify();
    }

    /// 复制附件的公开访问地址（本地演示附件为空时回退文件名）。
    pub(crate) fn copy_attachment_link(&mut self, cx: &mut Context<Self>) {
        if let Some(attachment) = &self.attachment_preview {
            let value = if attachment.url.is_empty() {
                attachment.name.clone()
            } else {
                attachment.url.clone()
            };
            cx.write_to_clipboard(ClipboardItem::new_string(value));
        }
        self.attachment_preview = None;
        cx.notify();
    }

    pub(crate) fn copy_attachment_name(&mut self, cx: &mut Context<Self>) {
        if let Some(attachment) = &self.attachment_preview {
            cx.write_to_clipboard(ClipboardItem::new_string(attachment.name.clone()));
        }
        self.attachment_preview = None;
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 快捷键与快速切换器
    // -----------------------------------------------------------------------

    pub(crate) fn handle_key_up(&mut self, event: &KeyUpEvent, cx: &mut Context<Self>) {
        if event.keystroke.key.as_str() == "v" && self.ptt_active {
            self.ptt_active = false;
            if let Some(handle) = &self.voice_handle {
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetMic(false));
            }
            cx.notify();
        }
    }

    /// 所有键盘快捷键的唯一入口，由顶层 Render 注册的全局 key 监听器调用。
    pub(crate) fn handle_shortcut(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;

        if self.push_to_talk
            && key == "v"
            && !modifiers.control
            && !modifiers.platform
            && !modifiers.alt
            && self.root_focus.is_focused(window)
            && self.voice_channel.is_some()
            && !self.ptt_active
        {
            self.ptt_active = true;
            if let Some(handle) = &self.voice_handle {
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetMic(true));
            }
            cx.notify();
            return;
        }

        if key == "," && (modifiers.control || modifiers.platform) {
            if self.show_settings {
                self.close_settings();
            } else {
                self.open_settings(window, cx);
            }
            cx.notify();
            return;
        }

        if key == "/" && (modifiers.control || modifiers.platform) {
            self.open_help_center(window, cx);
            cx.notify();
            return;
        }

        if key == "k" && (modifiers.control || modifiers.platform) {
            if self.show_quick_switcher {
                self.close_quick_switcher();
            } else {
                self.open_quick_switcher(window, cx);
            }
            cx.notify();
            return;
        }

        if !self.show_quick_switcher && modifiers.alt && (key == "down" || key == "up") {
            let direction = if key == "down" { 1 } else { -1 };
            self.jump_mention(direction, cx);
            return;
        }

        if self.root_focus.is_focused(window)
            && !self.show_settings
            && !self.show_server_settings
            && !self.show_search_center
            && let Some(target) = self.voice_keyboard_target.clone()
            && let Some((url, duration_ms, position_ms)) = self
                .voice_playback
                .as_ref()
                .filter(|state| state.key == target)
                .map(|state| (state.url.clone(), state.duration_ms, state.current_position_ms()))
        {
            match key {
                "space" => {
                    self.toggle_voice_playback(target, url, duration_ms, cx);
                    return;
                }
                "left" | "right" => {
                    let delta = if key == "left" { -5_000 } else { 5_000 };
                    let next = (i64::from(position_ms) + delta)
                        .clamp(0, i64::from(duration_ms)) as u32;
                    let fraction = next as f32 / duration_ms.max(1) as f32;
                    self.seek_voice_playback(&target, fraction, cx);
                    return;
                }
                "home" => {
                    self.seek_voice_playback(&target, 0.0, cx);
                    return;
                }
                "end" => {
                    self.seek_voice_playback(&target, 1.0, cx);
                    return;
                }
                _ => {}
            }
        }

        if key == "escape" {
            self.close_top_overlay(window, cx);
            return;
        }

        if self.show_quick_switcher {
            match key {
                "down" => self.move_quick_selection(1, cx),
                "up" => self.move_quick_selection(-1, cx),
                _ => {}
            }
        }
    }

    /// 打开快速切换器：清空搜索、收起所有浮层与整屏页，聚焦搜索框。
    pub(crate) fn open_quick_switcher(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_quick_switcher = true;
        self.quick_query.clear();
        self.quick_selected = 0;
        self.quick_search.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        self.show_forward = false;
        self.attachment_preview = None;
        self.show_pins = false;
        self.show_inbox = false;
        self.show_settings = false;
        self.show_server_settings = false;
        self.show_search_center = false;
        self.show_help_center = false;
        self.show_sticker_picker = false;
        self.show_gif_picker = false;
        self.show_attachment_picker = false;
        self.emoji_picker_open = false;
        self.show_status_menu = false;
        self.show_server_menu = false;
        self.show_create_server = false;
        self.show_create_channel = false;
        self.show_invite = false;
        self.show_edit_topic = false;
        self.show_rename_category = false;
        self.show_create_category = false;
        self.show_voice_room = false;
        self.channel_menu = None;
        self.category_menu = None;
        self.member_menu = None;
        self.profile_target = None;
        self.close_message_menu();
        self.cancel_edit();
        cx.notify();
    }

    /// 关闭快速切换器。
    pub(crate) fn close_quick_switcher(&mut self) {
        self.show_quick_switcher = false;
        self.quick_query.clear();
        self.quick_selected = 0;
    }

    /// 快速切换器候选：与转发弹层共用目标集合，按自己的搜索词过滤。
    pub(crate) fn quick_targets(&self) -> Vec<ForwardTarget> {
        let query = self.quick_query.trim().to_lowercase();
        self.forward_targets()
            .into_iter()
            .filter(|target| {
                query.is_empty()
                    || target.channel.to_lowercase().contains(&query)
                    || target.server.to_lowercase().contains(&query)
            })
            .collect()
    }

    /// 上下键移动高亮项，首尾循环。
    pub(crate) fn move_quick_selection(&mut self, delta: i32, cx: &mut Context<Self>) {
        let len = self.quick_targets().len();
        self.quick_selected = if len == 0 {
            0
        } else {
            (self.quick_selected as i32 + delta).rem_euclid(len as i32) as usize
        };
        cx.notify();
    }

    /// 点击某个候选行：先设为高亮项，再走与回车相同的跳转逻辑。
    pub(crate) fn activate_quick_at(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.quick_selected = index;
        self.activate_quick_selection(window, cx);
    }

    /// 回车跳转到高亮目标：私信走 open_dm，频道直接写 active_* 后重置会话。
    pub(crate) fn activate_quick_selection(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = self.quick_targets().get(self.quick_selected).cloned();
        self.close_quick_switcher();
        let Some(target) = target else {
            cx.notify();
            return;
        };
        if target.is_dm {
            self.open_dm(target.channel, window, cx);
            return;
        }
        if let Some(index) = self
            .servers
            .iter()
            .position(|server| server.name == target.server)
        {
            self.view_mode = ViewMode::Server;
            self.active_server = index;
            self.active_channel = target.channel;
            self.reset_session(window, cx);
        } else {
            cx.notify();
        }
    }

    /// Esc：按「最上层优先」顺序关闭当前浮层 / 整屏页，不误伤底层状态。
    fn close_top_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.welcome_target.is_some() {
            // 欢迎屏幕是顶层模态，Esc 先关它（等价于「稍后再说」）。
            self.close_welcome(cx);
        } else if self.show_member_nick {
            self.close_member_nick(cx);
        } else if self.show_create_group || self.show_rename_group {
            self.close_group_dialog(cx);
        } else if self.friend_group_picker.is_some() {
            self.friend_group_picker = None;
        } else if self.friend_group_menu.is_some() {
            self.friend_group_menu = None;
        } else if self.editing_message.is_some() {
            self.cancel_edit();
        } else if self.show_quick_switcher {
            self.close_quick_switcher();
        } else if self.show_help_center {
            // 帮助中心先在详情 → 列表退一层，再整体关闭。
            if self.help_article.is_some() {
                self.close_help_article(cx);
            } else {
                self.close_help_center(cx);
            }
        } else if self.attachment_preview.is_some() {
            self.attachment_preview = None;
        } else if self.show_forward {
            self.close_forward();
        } else if self.show_search_center {
            self.show_search_center = false;
        } else if self.show_thread {
            self.close_thread(); self.close_read_receipts(); self.close_edit_history();
        } else if self.show_server_settings {
            self.close_server_settings(cx);
        } else if self.show_settings {
            self.close_settings();
        } else if self.show_server_menu {
            self.close_server_menu();
        } else if self.show_invite {
            self.show_invite = false;
        } else if self.show_create_server {
            self.show_create_server = false;
        } else if self.show_create_channel {
            self.show_create_channel = false;
        } else if self.show_forum_composer {
            self.close_forum_composer(window, cx);
        } else if self.forum_open.is_some() {
            self.close_forum_post(cx);
        } else if self.show_edit_topic {
            self.close_topic_editor();
        } else if self.show_rename_category || self.show_create_category {
            self.show_rename_category = false;
            self.show_create_category = false;
        } else if self.channel_menu.is_some() {
            self.channel_menu = None;
        } else if self.category_menu.is_some() {
            self.category_menu = None;
        } else if self.member_menu.is_some() {
            self.member_menu = None;
        } else if self.menu_message.is_some() {
            self.close_message_menu();
        } else if self.edit_history.is_some() {
            self.close_edit_history();
        } else if self.read_receipts.is_some() {
            self.close_read_receipts();
        } else if self.show_pins {
            self.show_pins = false;
        } else if self.show_bookmarks {
            self.show_bookmarks = false;
        } else if self.show_events {
            self.close_events(cx);
        } else if self.show_message_requests {
            self.close_message_requests(cx);
        } else if self.show_inbox {
            self.show_inbox = false;
        } else if self.show_status_menu {
            self.show_status_menu = false;
        } else if self.show_poll_composer {
            self.close_poll_composer(window, cx);
        } else if self.show_gif_picker {
            self.close_gif_picker();
        } else if self.show_sticker_picker {
            self.close_sticker_picker();
        } else if self.emoji_picker_open {
            self.emoji_picker_open = false;
            self.emoji_target = None;
        } else if self.show_attachment_picker {
            self.show_attachment_picker = false;
        } else if self.profile_target.is_some() {
            self.profile_target = None;
        } else if self.show_voice_room {
            self.show_voice_room = false;
        } else if self.view_mode == ViewMode::Discover {
            self.close_discover(window, cx);
            return;
        }
        cx.notify();
    }

    /// 切换表情回应（点击已有回应）。
    pub(crate) fn toggle_reaction(
        &mut self,
        index: usize,
        reaction_index: usize,
        cx: &mut Context<Self>,
    ) {
        let mut request = None;
        if let Some(messages) = self.current_messages_mut() {
            if let Some(message) = messages.get_mut(index) {
                if let Some(reaction) = message.reactions.get_mut(reaction_index) {
                    reaction.mine = !reaction.mine;
                    reaction.count = if reaction.mine {
                        reaction.count + 1
                    } else {
                        reaction.count.saturating_sub(1)
                    };
                    if !message.id.is_empty() {
                        request = Some((message.id.clone(), reaction.emoji, reaction.mine));
                    }
                }
            }
        }
        self.flush_reaction_request(request, cx);
        cx.notify();
    }

    /// 一键回应（Bot / Webhook 消息的快捷表情）：没有则新增，已有则切换我的状态。
    pub(crate) fn quick_react(
        &mut self,
        index: usize,
        emoji: &'static str,
        cx: &mut Context<Self>,
    ) {
        let mut request = None;
        if let Some(messages) = self.current_messages_mut()
            && let Some(message) = messages.get_mut(index)
        {
            let mut mine = true;
            if let Some(reaction) = message.reactions.iter_mut().find(|item| item.emoji == emoji) {
                reaction.mine = !reaction.mine;
                reaction.count = if reaction.mine {
                    reaction.count + 1
                } else {
                    reaction.count.saturating_sub(1)
                };
                mine = reaction.mine;
                if reaction.count == 0 {
                    message.reactions.retain(|item| item.emoji != emoji);
                }
            } else {
                message.reactions.push(Reaction {
                    emoji,
                    count: 1,
                    mine: true,
                });
            }
            if !message.id.is_empty() {
                request = Some((message.id.clone(), emoji, mine));
            }
        }
        self.flush_reaction_request(request, cx);
        cx.notify();
    }

    /// 把回应的增删请求异步发到服务端；失败时提示。
    fn flush_reaction_request(
        &self,
        request: Option<(String, &'static str, bool)>,
        cx: &mut Context<Self>,
    ) {
        if let (Some((message_id, emoji, mine)), Some(net)) =
            (request, self.net.clone())
        {
            let group_id = self.active_group.clone();
            cx.spawn(async move |this, cx| {
                let call = match (&group_id, mine) {
                    (Some(group_id), true) => {
                        api::add_group_reaction(group_id, &message_id, emoji)
                    }
                    (Some(group_id), false) => {
                        api::remove_group_reaction(group_id, &message_id, emoji)
                    }
                    (None, true) => api::add_reaction(&message_id, emoji),
                    (None, false) => api::remove_reaction(&message_id, emoji),
                };
                if let Err(error) = net.execute(call, true).await {
                    let _ = this.update(cx, |app, cx| {
                        app.automod_notice = Some(format!("回应失败：{}", error.user_message()));
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    /// 打开/关闭表情选择器。target 为 Some 时作用于指定消息，否则作用于输入框。
    pub(crate) fn toggle_emoji_picker(&mut self, target: Option<usize>) {
        if self.emoji_picker_open && self.emoji_target == target {
            self.emoji_picker_open = false;
            self.emoji_target = None;
        } else {
            self.emoji_picker_open = true;
            self.emoji_target = target;
            self.show_attachment_picker = false;
            self.show_sticker_picker = false;
            self.show_gif_picker = false;
        }
    }

    /// 关闭表情选择器。
    pub(crate) fn close_emoji_picker(&mut self) {
        self.emoji_picker_open = false;
        self.emoji_target = None;
    }

    /// 选中表情：加到目标消息或插入输入框草稿。
    pub(crate) fn pick_emoji(
        &mut self,
        emoji: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self.emoji_target {
            if let Some(messages) = self.current_messages_mut() {
                if let Some(message) = messages.get_mut(index) {
                    if let Some(reaction) = message.reactions.iter_mut().find(|r| r.emoji == emoji) {
                        if !reaction.mine {
                            reaction.mine = true;
                            reaction.count += 1;
                        }
                    } else {
                        message.reactions.push(Reaction {
                            emoji,
                            count: 1,
                            mine: true,
                        });
                    }
                }
            }
        } else {
            let current = self.composer.read(cx).value().to_string();
            let next = format!("{current}{emoji}");
            self.composer
                .update(cx, |input, cx| input.set_value(&next, window, cx));
        }
        self.close_emoji_picker();
        cx.notify();
    }

    /// 插入服务器自定义表情（`:name:`）到输入框。
    pub(crate) fn insert_custom_emoji(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self.composer.read(cx).value().to_string();
        let next = format!("{current}:{name}:");
        self.composer
            .update(cx, |input, cx| input.set_value(&next, window, cx));
        self.close_emoji_picker();
        cx.notify();
    }

    /// 输入 `:前缀` 时提示当前服务器的自定义表情。
    fn refresh_emoji_autocomplete(&mut self, cx: &mut Context<Self>) {
        let value = self.composer.read(cx).value().to_string();
        let tail = value.rsplit(char::is_whitespace).next().unwrap_or("");
        let Some(prefix) = tail
            .strip_prefix(':')
            .filter(|rest| !rest.is_empty() && !rest.contains(':') && rest.len() <= 32)
        else {
            self.emoji_prefix = None;
            self.emoji_candidates.clear();
            cx.notify();
            return;
        };
        let lower = prefix.to_lowercase();
        let names: Vec<String> = self
            .active_server_emojis()
            .iter()
            .filter(|emoji| emoji.name.starts_with(&lower))
            .take(8)
            .map(|emoji| emoji.name.clone())
            .collect();
        self.emoji_prefix = Some(lower);
        self.emoji_candidates = names;
        cx.notify();
    }

    /// 用选中的自定义表情替换当前 `:前缀`。
    pub(crate) fn apply_emoji_autocomplete(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = self.composer.read(cx).value().to_string();
        let start = value
            .rfind(char::is_whitespace)
            .map(|index| index + 1)
            .unwrap_or(0);
        let next = format!("{}:{}: ", &value[..start], name);
        self.composer
            .update(cx, |input, cx| input.set_value(&next, window, cx));
        self.emoji_prefix = None;
        self.emoji_candidates.clear();
        self.composer.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// 输入框变化时更新斜杠命令候选。
    pub(crate) fn refresh_command_query(&mut self, cx: &mut Context<Self>) {
        let text = self.composer.read(cx).value();
        let query = text.strip_prefix('/').filter(|rest| !rest.contains(char::is_whitespace));
        self.command_query = query.map(str::to_string);
        if self.command_query.is_some() && self.view_mode == ViewMode::Server {
            self.ensure_commands(cx);
        }
        cx.notify();
    }

    /// 拉取当前服务器的命令列表（含内置 help/shrug）；已缓存则跳过。
    pub(crate) fn ensure_commands(&mut self, cx: &mut Context<Self>) {
        if self.view_mode != ViewMode::Server {
            return;
        }
        let server = self.active_server_name();
        if self.commands_by_server.contains_key(&server) {
            return;
        }
        let (Some(server_id), Some(net)) = (self.remote.servers.get(&server).cloned(), self.net.clone()) else {
            return;
        };
        let range_days = self.command_usage_range.days();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::SlashCommandDto>>(
                    api::server_commands(&server_id, range_days),
                    true,
                )
                .await;
            if let Ok(rows) = result {
                let _ = this.update(cx, |app, cx| {
                    app.commands_by_server.insert(server, rows);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// 当前输入前缀匹配到的命令（最多 6 条）。
    pub(crate) fn command_suggestions(&self) -> Vec<crate::net::dto::SlashCommandDto> {
        let Some(query) = &self.command_query else {
            return Vec::new();
        };
        let server = self.active_server_name();
        self.commands_by_server
            .get(&server)
            .map(|rows| {
                rows.iter()
                    .filter(|row| row.name.starts_with(query.as_str()))
                    .take(6)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 点击候选：补全为 `/name `。
    pub(crate) fn apply_command_suggestion(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.composer
            .update(cx, |input, cx| input.set_value(format!("/{name} "), window, cx));
        self.command_query = None;
        self.mention_prefix = None;
        self.mention_candidates.clear();
        self.composer.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// 解析 `/name args`；非命令返回 None。
    fn parse_slash_command(text: &str) -> Option<(String, String)> {
        let rest = text.strip_prefix('/')?;
        let (name, args) = match rest.split_once(char::is_whitespace) {
            Some((name, args)) => (name, args.trim()),
            None => (rest, ""),
        };
        if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-') {
            return None;
        }
        Some((name.to_string(), args.to_string()))
    }

    /// 执行斜杠命令：客户端只负责发送与展示结果。
    fn run_slash_command(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((name, args)) = Self::parse_slash_command(text) else {
            return false;
        };
        if self.view_mode != ViewMode::Server {
            return false;
        }
        let server = self.active_server_name();
        let known = self
            .commands_by_server
            .get(&server)
            .is_some_and(|rows| rows.iter().any(|row| row.name == name));
        // 缓存未加载时仍允许内置命令，其余按普通消息发送
        if !known && !matches!(name.as_str(), "help" | "shrug") {
            return false;
        }
        let Some(channel_id) = self.remote.channels.get(&self.session_key()).cloned() else {
            return false;
        };
        let Some(net) = self.net.clone() else {
            return false;
        };
        self.composer
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        self.command_query = None;
        self.mention_prefix = None;
        self.mention_candidates.clear();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::CommandResultDto>(
                    api::run_command(&channel_id, &name, &args),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(outcome) => {
                        if outcome.message_id.is_some() {
                            app.automod_notice = Some(format!("/{name} 已执行"));
                        } else {
                            let summary = outcome.response.replace('\n', "  ·  ");
                            app.automod_notice = Some(format!("/{name}：{summary}"));
                        }
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("/{name} 执行失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        true
    }

    /// 设置/取消对某条消息的回复：摘要取该消息正文前 60 字（贴纸/附件退化为文案）。
    pub(crate) fn toggle_reply_at(&mut self, index: usize, cx: &mut Context<Self>) {
        let target = self.current_messages().get(index).map(|m| {
            let excerpt = if !m.text.trim().is_empty() {
                let text = m.text.trim();
                let short: String = text.chars().take(60).collect();
                if text.chars().count() > 60 { format!("{short}…") } else { short }
            } else if m.sticker.is_some() {
                "[贴纸]".to_string()
            } else if m.attachment.is_some() {
                "[附件]".to_string()
            } else {
                "[空消息]".to_string()
            };
            ReplyRef {
                author: m.author,
                excerpt,
                message_id: Some(m.id.clone()),
            }
        });
        let is_same = target.as_ref().is_some_and(|t| {
            self.reply_to.as_ref().is_some_and(|cur| {
                cur.message_id == t.message_id && cur.author == t.author && cur.excerpt == t.excerpt
            })
        });
        self.reply_to = if is_same { None } else { target };
        cx.notify();
    }

    /// 取消回复（输入条「取消」按钮）。
    pub(crate) fn cancel_reply(&mut self) {
        self.reply_to = None;
    }

    /// 若有待定位的搜索结果，且当前会话已加载到该消息，则滚动并高亮。
    fn try_reveal_pending(&mut self, cx: &mut Context<Self>) {
        let Some((key, message_id)) = self.pending_jump.clone() else {
            return;
        };
        if key != self.session_key() {
            self.pending_jump = None;
            return;
        }
        if let Some(index) = self
            .current_messages()
            .iter()
            .position(|message| message.id == message_id)
        {
            self.reveal_message(index);
            self.pending_jump = None;
            self.automod_notice = Some("已定位到搜索结果".into());
            return;
        }
        // 还没加载到：继续向前翻页
        if self.has_more_messages() && !self.loading_older {
            self.load_older_messages(cx);
        }
    }

    /// 滚动到指定消息并高亮。滚动容器的 item 下标要算上顶栏提示与未读分隔线。
    fn reveal_message(&mut self, index: usize) {
        let item = self.scroll_index_for_message(index);
        self.pending_chat_reveal.replace(Some(item));
        self.reply_highlight = Some(index);
    }

    /// 点击消息里的回复引用：按摘要反查原消息，滚动过去并高亮。
    pub(crate) fn jump_to_reply(&mut self, excerpt: &str, cx: &mut Context<Self>) {
        let target = self.current_messages().iter().position(|m| {
            let text = m.text.trim();
            text.starts_with(excerpt.trim_end_matches('…'))
        });
        if let Some(index) = target {
            self.reveal_message(index);
        }
        cx.notify();
    }

    /// 当前会话中包含 @我 / @everyone / @here 的消息下标。
    fn mention_indices(&self) -> Vec<usize> {
        let messages = self.current_messages();
        let texts: Vec<&str> = messages
            .iter()
            .map(|message| message.text.as_str())
            .collect();
        mention_positions(&texts, &self.me.username, &self.me.display_name)
    }

    /// 当前会话的提及消息条数，用于标题栏角标。
    pub(crate) fn mention_count(&self) -> usize {
        self.mention_indices().len()
    }

    /// Alt+↓/↑：循环跳到下一条 / 上一条提及并高亮。
    pub(crate) fn jump_mention(&mut self, direction: isize, cx: &mut Context<Self>) {
        let positions = self.mention_indices();
        if positions.is_empty() {
            self.automod_notice = Some("当前会话没有 @你、@everyone 或 @here 的消息".into());
            cx.notify();
            return;
        }
        let len = positions.len();
        let messages = self.current_messages();
        let current = self
            .mention_cursor
            .as_ref()
            .and_then(|id| messages.iter().position(|message| &message.id == id))
            .and_then(|message_index| {
                positions
                    .iter()
                    .position(|&index| index == message_index)
            });
        let next = match current {
            Some(position) => {
                (position as isize + direction).rem_euclid(len as isize) as usize
            }
            None if direction >= 0 => 0,
            None => len - 1,
        };
        let index = positions[next];
        self.mention_cursor = messages
            .get(index)
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty());
        self.reveal_message(index);
        let author = messages
            .get(index)
            .map(|message| message.author)
            .unwrap_or("消息");
        self.automod_notice = Some(format!("提及 {}/{} · {}", next + 1, len, author));
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 资料卡与消息操作
    // -----------------------------------------------------------------------

    /// 打开某个用户的资料卡；重复点击同一人则关闭。
    pub(crate) fn toggle_profile(&mut self, name: &'static str) {
        if self.profile_target == Some(name) {
            self.profile_target = None;
        } else {
            self.profile_target = Some(name);
            self.close_message_menu();
            self.show_pins = false;
        }
    }

    pub(crate) fn close_profile(&mut self) {
        self.profile_target = None;
    }

    /// 打开/关闭某条消息的操作菜单。
    pub(crate) fn toggle_message_menu(&mut self, index: usize) {
        // 省略号入口：菜单挂在消息行内，不跟随光标。
        if self.menu_message == Some(index) && self.menu_message_point.is_none() {
            self.close_message_menu();
        } else {
            self.menu_message = Some(index);
            self.menu_message_point = None;
            self.show_pins = false;
        }
    }

    /// 右键消息：在光标处展开操作菜单（根级浮层），同时收起其他浮层。
    pub(crate) fn open_message_menu_at(
        &mut self,
        index: usize,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        self.menu_message = Some(index);
        self.menu_message_point = Some((x, y));
        self.show_pins = false;
        self.profile_target = None;
        self.member_menu = None;
        self.channel_menu = None;
        self.category_menu = None;
        self.show_server_menu = false;
        self.show_inbox = false;
        self.show_status_menu = false;
        self.show_attachment_picker = false;
        self.close_sticker_picker();
        self.emoji_picker_open = false;
        self.emoji_target = None;
        cx.notify();
    }

    /// 统一关闭消息菜单：行内菜单与光标浮层一起收掉。
    pub(crate) fn close_message_menu(&mut self) {
        self.menu_message = None;
        self.menu_message_point = None;
    }

    /// 置顶/取消置顶当前会话的第 index 条消息。
    pub(crate) fn toggle_pin(&mut self, index: usize, cx: &mut Context<Self>) {
        let mut request = None;
        if let Some(message) = self.current_messages_mut().and_then(|m| m.get_mut(index)) {
            message.pinned = !message.pinned;
            if !message.id.is_empty() {
                request = Some((message.id.clone(), message.pinned));
            }
        }
        if let (Some((id, pinned)), Some(net)) = (request, self.net.clone()) {
            cx.spawn(async move |this, cx| {
                if let Err(error) = net.execute(api::pin_message(&id, pinned), true).await {
                    let _ = this.update(cx, |app, cx| {
                        app.automod_notice = Some(format!("置顶失败：{}", error.user_message()));
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        self.close_message_menu();
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 定时消息
    // -----------------------------------------------------------------------

    /// 当前聊天会话的定时消息作用域：kind + target_id。
    fn active_chat_scope(&self) -> Option<(&'static str, String)> {
        if self.is_group() {
            return self.active_group.clone().map(|id| ("group", id));
        }
        if self.is_dm() {
            return self
                .active_dm
                .as_ref()
                .and_then(|friend| self.remote.dms.get(friend).cloned())
                .map(|id| ("dm", id));
        }
        let key = format!("{}/{}", self.active_server_ref().name, self.active_channel);
        self.remote
            .channels
            .get(&key)
            .cloned()
            .map(|id| ("channel", id))
    }

    /// 打开定时消息弹层并加载待发送列表。
    pub(crate) fn open_schedule_dialog(&mut self, cx: &mut Context<Self>) {
        self.show_schedule = true;
        self.schedule_notice = None;
        self.schedule_pending.clear();
        self.schedule_loading = false;
        self.show_attachment_picker = false;
        self.show_sticker_picker = false;
        self.show_gif_picker = false;
        self.show_poll_composer = false;
        self.emoji_picker_open = false;
        self.emoji_target = None;
        self.show_status_menu = false;
        self.show_server_menu = false;
        self.close_message_menu();
        if self.is_online() {
            self.load_scheduled_messages(cx);
        } else {
            self.schedule_notice = Some("离线状态无法定时发送".into());
        }
        cx.notify();
    }

    pub(crate) fn close_schedule_dialog(&mut self, cx: &mut Context<Self>) {
        self.show_schedule = false;
        self.schedule_loading = false;
        cx.notify();
    }

    /// 加载当前会话的待发送定时消息。
    pub(crate) fn load_scheduled_messages(&mut self, cx: &mut Context<Self>) {
        let Some((kind, target_id)) = self.active_chat_scope() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            self.schedule_notice = Some("离线状态无法加载定时消息".into());
            cx.notify();
            return;
        };
        self.schedule_loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::ScheduledListDto>(
                    api::scheduled_messages(kind, &target_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.schedule_loading = false;
                match result {
                    Ok(list) => app.schedule_pending = list.items,
                    Err(error) => {
                        app.schedule_notice =
                            Some(format!("加载定时消息失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 解析自定义分钟数并创建定时消息。
    pub(crate) fn schedule_custom_message(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.composer.read(cx).value().trim().is_empty()
            && self.pending_uploads.is_empty()
        {
            self.schedule_notice = Some("请先输入要定时的消息内容".into());
            cx.notify();
            return;
        }
        let raw = self.schedule_custom_input.read(cx).value().trim().to_string();
        let Some(minutes) = crate::data::schedule::parse_custom_minutes(&raw) else {
            self.schedule_notice = Some("请输入 1–43200 分钟".into());
            cx.notify();
            return;
        };
        self.schedule_custom_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.schedule_current_message(minutes, window, cx);
    }

    /// 按预设分钟数创建定时消息；成功后清空输入并刷新列表。
    pub(crate) fn schedule_current_message(
        &mut self,
        minutes: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_online() {
            self.schedule_notice = Some("离线状态无法定时发送".into());
            cx.notify();
            return;
        }
        let Some((kind, target_id)) = self.active_chat_scope() else {
            self.schedule_notice = Some("当前会话尚未同步，暂时无法定时发送".into());
            cx.notify();
            return;
        };
        let text = self.composer.read(cx).value().trim().to_string();
        let pending = self.pending_uploads.clone();
        if text.is_empty() && pending.is_empty() {
            self.schedule_notice = Some("请先输入要定时的消息内容".into());
            cx.notify();
            return;
        }
        let has_attachments = !pending.is_empty();
        let Some(net) = self.net.clone() else {
            return;
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let send_at = crate::data::schedule::preset_time(now, minutes);
        let label = crate::data::schedule::relative_label(send_at, now as i64);
        self.composer
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.schedule_backup = Some(text.clone());
        self.schedule_loading = true;
        self.schedule_notice = Some(if has_attachments {
            "正在上传附件并创建定时消息…".into()
        } else {
            "正在创建定时消息…".into()
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let mut attachment_ids = Vec::new();
            for item in pending {
                match net
                    .upload_attachment(item.path, item.filename, item.mime)
                    .await
                {
                    Ok(id) => attachment_ids.push(id),
                    Err(error) => {
                        let _ = this.update(cx, |app, cx| {
                            app.schedule_loading = false;
                            app.schedule_notice =
                                Some(format!("附件上传失败：{}", error.user_message()));
                            cx.notify();
                        });
                        return;
                    }
                }
            }
            let result = net
                .execute(
                    api::create_scheduled_message(
                        kind,
                        &target_id,
                        &text,
                        &attachment_ids,
                        send_at,
                    ),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.schedule_loading = false;
                match result {
                    Ok(_) => {
                        app.schedule_backup = None;
                        app.pending_uploads.clear();
                        app.attachment_drafts.clear();
                        app.schedule_notice = Some(format!("已安排在 {label} 发送"));
                        app.load_scheduled_messages(cx);
                    }
                    Err(error) => {
                        app.schedule_notice =
                            Some(format!("创建定时消息失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 取消一条待发送定时消息。
    pub(crate) fn cancel_scheduled_message(
        &mut self,
        message_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::cancel_scheduled_message(&message_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.schedule_notice = Some(match result {
                    Ok(_) => "已取消定时消息".into(),
                    Err(error) => format!("取消失败：{}", error.user_message()),
                });
                app.load_scheduled_messages(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 创建失败时恢复已清空的输入内容。
    pub(crate) fn restore_schedule_backup(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(text) = self.schedule_backup.take() else {
            return;
        };
        self.composer
            .update(cx, |input, cx| input.set_value(&text, window, cx));
        self.schedule_notice = Some("已恢复输入内容".into());
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 消息投票
    // -----------------------------------------------------------------------

    /// 打开/关闭投票创建弹层；打开时互斥收起其他输入浮层。
    pub(crate) fn toggle_poll_composer(&mut self, cx: &mut Context<Self>) {
        let opening = !self.show_poll_composer;
        self.show_poll_composer = opening;
        if opening {
            self.show_schedule = false;
            self.show_attachment_picker = false;
            self.show_sticker_picker = false;
            self.show_gif_picker = false;
            self.emoji_picker_open = false;
            self.emoji_target = None;
            self.show_status_menu = false;
            self.show_server_menu = false;
            self.close_message_menu();
        }
        cx.notify();
    }

    /// 关闭投票创建弹层并清空草稿（切会话 / 发送成功后调用）。
    pub(crate) fn close_poll_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_poll_composer = false;
        self.poll_options_draft.clear();
        self.poll_multiple = false;
        self.poll_question_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.poll_option_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// 把选项输入框的内容加入草稿（去空白、去重、最多 8 项）。
    pub(crate) fn add_poll_option(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.poll_option_edit.read(cx).value().trim().to_string();
        if value.is_empty()
            || self.poll_options_draft.len() >= 8
            || self.poll_options_draft.iter().any(|item| item == &value)
        {
            return;
        }
        self.poll_options_draft.push(value);
        self.poll_option_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    /// 删除草稿中指定下标的选项。
    pub(crate) fn remove_poll_option(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.poll_options_draft.len() {
            self.poll_options_draft.remove(index);
            cx.notify();
        }
    }

    /// 切换"多选"草稿开关。
    pub(crate) fn toggle_poll_multiple(&mut self, cx: &mut Context<Self>) {
        self.poll_multiple = !self.poll_multiple;
        cx.notify();
    }

    /// 用当前草稿发起投票：至少 1 个选项时把投票挂到一条新消息并发送。
    /// 问题为空时回退到"投票"作为标题；单选/多选取自草稿开关。
    pub(crate) fn send_poll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.poll_options_draft.len() < 2 {
            return;
        }
        let question = {
            let raw = self.poll_question_edit.read(cx).value().trim().to_string();
            if raw.is_empty() {
                "投票".to_string()
            } else {
                raw
            }
        };
        let labels: Vec<&str> = self
            .poll_options_draft
            .iter()
            .map(|option| option.as_str())
            .collect();
        let poll = Poll::new(question.clone(), &labels, self.poll_multiple);
        let mut message = Message::new("你", "刚刚", String::new(), palette::accent()).poll(poll);
        if let Some(reply) = self.reply_to.take() {
            message = message.replying_to(reply.author, reply.excerpt);
        }
        let sent_session = self.current_session.clone();
        self.drafts.remove(&sent_session);
        let nonce = next_nonce("p", self.messages.get(&sent_session).map_or(0, Vec::len));
        message.client_nonce = Some(nonce.clone());
        if let Some(messages) = self.current_messages_mut() {
            messages.push(message);
        }
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (
                self.remote.channels.get(&self.active_key()).cloned(),
                self.net.clone(),
            )
        {
            let labels_owned = self.poll_options_draft.clone();
            let multi = self.poll_multiple;
            let question_for_poll = question.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::create_poll(
                            &channel_id,
                            &question_for_poll,
                            &labels_owned,
                            multi,
                            &nonce,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    match result {
                        Ok(value) => {
                            if let Ok(dto) = serde_json::from_value::<MessageDto>(value)
                                && let Some(list) = app.messages.get_mut(&sent_session)
                                && let Some(index) = list
                                    .iter()
                                    .position(|message| {
                                        message.client_nonce.as_deref() == Some(nonce.as_str())
                                    })
                                    .or_else(|| {
                                        list.iter().rposition(|message| {
                                            message.id.is_empty() && message.poll.is_some()
                                        })
                                    })
                            {
                                let mut converted = hydrate::message_from(&dto);
                                if dto.author.id == app.remote.me_id {
                                    converted.author = "你";
                                }
                                list[index] = converted;
                            }
                            cx.notify();
                        }
                        Err(error) => {
                            app.automod_notice = Some(format!("发起投票失败：{}", error.user_message()));
                            cx.notify();
                        }
                    }
                });
            })
            .detach();
        }
        self.log_audit(AuditKind::Server, "发起了投票", question);
        self.close_poll_composer(window, cx);
        self.clear_search(window, cx);
        self.chat_list.scroll_to_end();
        cx.notify();
    }

    /// 给当前会话第 index 条消息的投票投一票 / 取消自己的票。
    /// 单选会先移除"你"在其它选项上的票；已投的选项再点即取消。
    pub(crate) fn vote_poll(
        &mut self,
        index: usize,
        option_index: usize,
        cx: &mut Context<Self>,
    ) {
        let me = "你";
        let mut changed = false;
        let mut question = String::new();
        let mut remote_vote = None;
        if self.is_online()
            && let Some(net) = self.net.clone()
            && let Some(Some(poll)) = self
                .current_messages()
                .get(index)
                .map(|message| message.poll.as_ref())
        {
            if let Some(option) = poll.options.get(option_index) {
                let already = option.voters.iter().any(|name| name == me);
                if !poll.closed {
                    remote_vote = Some((
                        net,
                        poll.id.clone(),
                        option.id.clone(),
                        already,
                        poll.multiple,
                    ));
                }
            }
        }
        if let Some(Some(poll)) = self
            .current_messages_mut()
            .and_then(|messages| messages.get_mut(index))
            .map(|message| message.poll.as_mut())
        {
            if !poll.closed && option_index < poll.options.len() {
                question = poll.question.clone();
                let already = poll.options[option_index]
                    .voters
                    .iter()
                    .any(|name| name == me);
                if !poll.multiple {
                    for option in poll.options.iter_mut() {
                        option.voters.retain(|name| name != me);
                    }
                }
                if already {
                    poll.options[option_index].voters.retain(|name| name != me);
                } else {
                    poll.options[option_index].voters.push(me.to_string());
                }
                changed = true;
            }
        }
        if let Some((net, poll_id, option_id, already, multiple)) = remote_vote {
            let call = if already && !multiple {
                api::vote_poll(&poll_id, &option_id)
            } else {
                api::vote_poll(&poll_id, &option_id)
            };
            cx.spawn(async move |this, cx| {
                let result = net.execute(call, true).await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("投票失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        if changed {
            self.log_audit(
                AuditKind::Server,
                "参与了投票",
                format!("{question} · 选项 {}", option_index + 1),
            );
            cx.notify();
        }
    }

    /// 结束当前会话第 index 条消息的投票（仅自己发起的投票可结束）。
    pub(crate) fn close_poll(&mut self, index: usize, cx: &mut Context<Self>) {
        let mut question = String::new();
        let mut changed = false;
        let mut remote_close = None;
        if self.is_online()
            && let (Some(net), Some(poll_id)) = (
                self.net.clone(),
                self.current_messages()
                    .get(index)
                    .and_then(|message| message.poll.as_ref())
                    .map(|poll| poll.id.clone())
                    .filter(|id| !id.is_empty()),
            )
        {
            remote_close = Some((net, poll_id));
        }
        if let Some(message) = self.current_messages_mut().and_then(|m| m.get_mut(index))
            && let Some(poll) = message.poll.as_mut()
            && !poll.closed
            && message.author == "你"
        {
            question = poll.question.clone();
            poll.closed = true;
            changed = true;
        }
        if let Some((net, poll_id)) = remote_close {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::close_poll(&poll_id), true).await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("结束投票失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        if changed {
            self.log_audit(AuditKind::Server, "结束了投票", question);
            cx.notify();
        }
    }

    // -----------------------------------------------------------------------
    // 服务器日程 / 活动
    // -----------------------------------------------------------------------

    /// 当前服务器名（日程按此归属隔离）。
    pub(crate) fn active_server_name(&self) -> String {
        self.servers
            .get(self.active_server)
            .map(|server| server.name.clone())
            .unwrap_or_default()
    }

    /// 当前服务器的活动，按开始时间升序（越近越靠前）。
    pub(crate) fn server_events(&self) -> Vec<ServerEvent> {
        let server = self.active_server_name();
        let mut list: Vec<ServerEvent> = self
            .events
            .iter()
            .filter(|event| event.server == server)
            .cloned()
            .collect();
        list.sort_by_key(|event| (event.starts_in_minutes, event.title.clone()));
        list
    }

    /// 按状态筛选后的活动。
    pub(crate) fn visible_events(&self) -> Vec<ServerEvent> {
        let all = self.server_events();
        if self.event_filter == EventFilter::All {
            return all;
        }
        all.into_iter()
            .filter(|event| {
                let live = event.status() == crate::data::ServerEventStatus::Live;
                let ended = event.status() == crate::data::ServerEventStatus::Ended;
                match self.event_filter {
                    EventFilter::Upcoming => !live && !ended,
                    EventFilter::Live => live,
                    EventFilter::Ended => ended,
                    EventFilter::All => true,
                }
            })
            .collect()
    }

    /// 打开/关闭日程面板（与 pins/inbox 互斥），关闭时收起创建表单。
    pub(crate) fn toggle_events(&mut self, cx: &mut Context<Self>) {
        self.show_events = !self.show_events;
        if self.show_events {
            self.show_pins = false;
            self.show_inbox = false;
            self.show_message_requests = false;
            self.show_bookmarks = false;
            self.event_notice = None;
        } else {
            self.show_event_create = false;
        }
        cx.notify();
    }

    pub(crate) fn close_events(&mut self, cx: &mut Context<Self>) {
        self.show_events = false;
        self.show_event_create = false;
        self.event_notice = None;
        cx.notify();
    }

    pub(crate) fn set_event_filter(&mut self, filter: EventFilter, cx: &mut Context<Self>) {
        self.event_filter = filter;
        cx.notify();
    }

    pub(crate) fn select_event(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected_event = Some(id);
        self.event_notice = None;
        cx.notify();
    }

    /// 展开/收起创建活动表单，展开时清空上次草稿。
    pub(crate) fn toggle_event_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let opening = !self.show_event_create;
        self.show_event_create = opening;
        if opening {
            self.event_notice = None;
            self.event_channel = "一般".into();
            self.event_category = EventCategory::Community;
            self.event_starts_in = 60;
            self.event_duration = 60;
            self.event_title_edit
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.event_desc_edit
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    pub(crate) fn set_event_category(
        &mut self,
        category: EventCategory,
        cx: &mut Context<Self>,
    ) {
        self.event_category = category;
        cx.notify();
    }

    pub(crate) fn set_event_channel(&mut self, channel: String, cx: &mut Context<Self>) {
        self.event_channel = channel;
        cx.notify();
    }

    /// 调整开始偏移（步进 15 分钟，范围 -240 ~ +10080 即一周）。
    pub(crate) fn adjust_event_start(&mut self, delta: i32, cx: &mut Context<Self>) {
        self.event_starts_in = (self.event_starts_in + delta).clamp(-240, 10080);
        cx.notify();
    }

    /// 调整时长（步进 15 分钟，范围 15 ~ 480）。
    pub(crate) fn adjust_event_duration(&mut self, delta: i32, cx: &mut Context<Self>) {
        self.event_duration = (self.event_duration as i32 + delta)
            .clamp(15, 480) as u32;
        cx.notify();
    }

    /// 用草稿创建活动：标题非空即可，归属当前服务器，发起人"你"。
    pub(crate) fn create_event(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.event_title_edit.read(cx).value().trim().to_string();
        if title.is_empty() {
            self.event_notice = Some("请先填写活动标题".into());
            cx.notify();
            return;
        }
        let description = self.event_desc_edit.read(cx).value().trim().to_string();
        let server = self.active_server_name();
        if self.is_online()
            && let (Some(server_id), Some(net)) = (
                self.remote.servers.get(&server).cloned(),
                self.net.clone(),
            )
        {
            let category = event_category_key(self.event_category);
            let channel_id = self
                .remote
                .channels
                .get(&format!("{server}/{}", self.event_channel))
                .cloned();
            let starts_at = iso_utc_after_minutes(self.event_starts_in as i64);
            let duration = self.event_duration;
            let description_for_event = description.clone();
            let title_for_event = title.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::create_event(
                            &server_id,
                            &title_for_event,
                            &description_for_event,
                            category,
                            channel_id.as_deref(),
                            &starts_at,
                            duration,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.event_notice = Some(format!("活动「{title_for_event}」已创建"));
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.event_notice = Some(format!("创建活动失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            self.show_event_create = false;
            self.event_title_edit
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.event_desc_edit
                .update(cx, |input, cx| input.set_value("", window, cx));
            return;
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0);
        let id = format!("evt-{}-{stamp}", server);
        let mut event = ServerEvent::new(
            id.clone(),
            server,
            title.clone(),
            self.event_channel.clone(),
            "你",
            self.event_starts_in,
            self.event_duration,
            self.event_category,
        );
        event.description = description;
        event.attendees.push("你".into());
        self.events.push(event);
        self.log_audit(AuditKind::Server, "创建了活动", title.clone());
        self.selected_event = Some(id);
        self.event_filter = EventFilter::All;
        self.show_event_create = false;
        self.event_title_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.event_desc_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.event_notice = Some(format!("活动「{title}」已创建，你已自动报名"));
        cx.notify();
    }

    /// 删除指定 id 的活动（不限归属，按 id 精确匹配）。
    pub(crate) fn delete_event(&mut self, id: String, cx: &mut Context<Self>) {
        if self.is_online()
            && !id.starts_with("evt-")
            && let Some(net) = self.net.clone()
        {
            let event_id = id.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::delete_event(&event_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.event_notice = Some("活动已删除".into());
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.event_notice = Some(format!("删除活动失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let before = self.events.len();
        self.events.retain(|event| event.id != id);
        if self.events.len() == before {
            return;
        }
        if self.selected_event.as_deref() == Some(id.as_str()) {
            self.selected_event = None;
        }
        self.log_audit(AuditKind::Server, "删除了活动", id);
        self.event_notice = Some("活动已删除".into());
        cx.notify();
    }

    /// 报名 / 取消报名指定活动（仅本人操作本地名单）。
    pub(crate) fn toggle_attendance(&mut self, id: String, cx: &mut Context<Self>) {
        if self.is_online()
            && !id.starts_with("evt-")
            && let Some(net) = self.net.clone()
        {
            let going = self
                .events
                .iter()
                .find(|event| event.id == id)
                .map(|event| !event.is_attending("你"))
                .unwrap_or(true);
            let event_id = id.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::rsvp_event(&event_id, going), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.event_notice = Some(format!("报名失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let mut title = String::new();
        let mut joined = false;
        if let Some(event) = self.events.iter_mut().find(|event| event.id == id) {
            title = event.title.clone();
            if event.is_attending("你") {
                event.attendees.retain(|name| name != "你");
            } else {
                event.attendees.push("你".into());
                joined = true;
            }
        }
        if !title.is_empty() {
            self.log_audit(
                AuditKind::Server,
                if joined { "报名了活动" } else { "取消了活动报名" },
                title.clone(),
            );
            self.event_notice = Some(if joined {
                format!("已报名「{title}」")
            } else {
                format!("已取消报名「{title}」")
            });
            cx.notify();
        }
    }

    pub(crate) fn dismiss_event_notice(&mut self, cx: &mut Context<Self>) {
        self.event_notice = None;
        cx.notify();
    }

    // ---------------------------- 消息请求 ----------------------------

    /// 待处理请求数（侧栏角标用）。
    pub(crate) fn pending_request_count(&self) -> usize {
        self.message_requests.iter().filter(|r| r.is_pending()).count()
    }

    /// 某个筛选下的请求数（chip 计数用）。
    pub(crate) fn request_count_for(&self, filter: MessageRequestFilter) -> usize {
        self.message_requests
            .iter()
            .filter(|r| r.visible && state_matches_filter(r.state, filter))
            .count()
    }

    /// 当前筛选下可见的请求（按收到时间升序，越早越靠前）。
    pub(crate) fn visible_message_requests(&self) -> Vec<&MessageRequest> {
        let mut items: Vec<&MessageRequest> = self
            .message_requests
            .iter()
            .filter(|r| r.visible && state_matches_filter(r.state, self.message_request_filter))
            .collect();
        items.sort_by_key(|r| r.minutes_ago);
        items
    }

    /// 打开/关闭消息请求面板（与 pins/inbox/events 互斥）。
    pub(crate) fn toggle_message_requests(&mut self, cx: &mut Context<Self>) {
        self.show_message_requests = !self.show_message_requests;
        if self.show_message_requests {
            self.show_pins = false;
            self.show_inbox = false;
            self.show_events = false;
            self.show_bookmarks = false;
            self.message_request_notice = None;
        }
        cx.notify();
    }

    pub(crate) fn close_message_requests(&mut self, cx: &mut Context<Self>) {
        self.show_message_requests = false;
        self.message_request_notice = None;
        cx.notify();
    }

    pub(crate) fn set_message_request_filter(
        &mut self,
        filter: MessageRequestFilter,
        cx: &mut Context<Self>,
    ) {
        self.message_request_filter = filter;
        cx.notify();
    }

    /// 接受请求：标记已接受，真正建立私信会话并切入（复用 start_dm）。
    pub(crate) fn accept_message_request(
        &mut self,
        sender: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_online()
            && let Some(request_id) = self
                .message_requests
                .iter()
                .find(|request| request.sender == sender && request.visible)
                .map(|request| request.id.clone())
                .filter(|id| !id.is_empty())
            && let Some(net) = self.net.clone()
        {
            let notify_sender = sender.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::accept_message_request(&request_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.message_request_notice = Some(format!("已接受 {notify_sender} 的私信请求"));
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.message_request_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        // 先把请求里的字段取成 owned，释放可变借用后再调用其它 &mut self 方法。
        let (color, preview) = {
            let Some(request) = self
                .message_requests
                .iter_mut()
                .find(|r| r.sender == sender && r.visible)
            else {
                return;
            };
            request.state = MessageRequestState::Accepted;
            (request.color, request.preview.clone())
        };
        self.log_audit(AuditKind::Member, "接受了私信请求", sender.clone());
        self.message_request_notice = Some(format!("已接受 {sender} 的私信请求"));
        // 把请求里的预览与颜色带入新会话（若会话不存在）。
        if !self.dm_conversations.iter().any(|c| c.friend == sender) {
            let friend: &'static str = Box::leak(sender.clone().into_boxed_str());
            self.dm_conversations.push(DmConversation {
                friend,
                color,
                online: false,
                unread: 0,
                preview: Box::leak(preview.into_boxed_str()),
            });
            self.dm_messages.entry(sender.clone()).or_default();
        }
        let friend: &'static str = Box::leak(sender.clone().into_boxed_str());
        self.show_message_requests = false;
        self.open_dm(friend.to_string(), window, cx);
    }

    /// 忽略请求：标记已忽略，不再计入待处理角标。
    pub(crate) fn ignore_message_request(&mut self, sender: String, cx: &mut Context<Self>) {
        if self.is_online()
            && let Some(request_id) = self
                .message_requests
                .iter()
                .find(|request| request.sender == sender && request.visible)
                .map(|request| request.id.clone())
                .filter(|id| !id.is_empty())
            && let Some(net) = self.net.clone()
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::ignore_message_request(&request_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.message_request_notice = Some("已忽略消息请求".into());
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.message_request_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        {
            let Some(request) = self
                .message_requests
                .iter_mut()
                .find(|r| r.sender == sender && r.visible)
            else {
                return;
            };
            request.state = MessageRequestState::Ignored;
        }
        self.log_audit(AuditKind::Member, "忽略了私信请求", sender.clone());
        self.message_request_notice = Some(format!("已忽略 {sender} 的私信请求"));
        cx.notify();
    }

    /// 删除请求：标记不可见（不物理删除，保留审计一致性）。
    pub(crate) fn delete_message_request(&mut self, sender: String, cx: &mut Context<Self>) {
        if self.is_online()
            && let Some(request_id) = self
                .message_requests
                .iter()
                .find(|request| request.sender == sender && request.visible)
                .map(|request| request.id.clone())
                .filter(|id| !id.is_empty())
            && let Some(net) = self.net.clone()
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::delete_message_request(&request_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.message_request_notice = Some("请求已删除".into());
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.message_request_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        {
            let Some(request) = self
                .message_requests
                .iter_mut()
                .find(|r| r.sender == sender && r.visible)
            else {
                return;
            };
            request.visible = false;
        }
        self.log_audit(AuditKind::Member, "删除了私信请求", sender.clone());
        self.message_request_notice = Some("请求已删除".into());
        cx.notify();
    }

    pub(crate) fn dismiss_message_request_notice(&mut self, cx: &mut Context<Self>) {
        self.message_request_notice = None;
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // Stage 频道

    pub(crate) fn refresh_stage(&mut self, cx: &mut Context<Self>) {
        if !self.is_stage_view() {
            self.stage_data = None;
            return;
        }
        let key = self.session_key();
        let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::StageResponseDto>(
                    api::stage(&channel_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(data) = result {
                    let role = data
                        .stage
                        .as_ref()
                        .and_then(|stage| {
                            stage
                                .members
                                .iter()
                                .find(|member| member.id == app.remote.me_id)
                                .map(|member| member.role.clone())
                        });
                    if role != app.stage_my_role {
                        app.stage_my_role = role.clone();
                        match role.as_deref() {
                            Some("speaker") => {
                                app.mic_on = true;
                                if let Some(handle) = &app.voice_handle {
                                    let _ = handle.commands.send_blocking(
                                        crate::voice::VoiceCommand::SetMic(true),
                                    );
                                }
                                app.stage_notice = Some("你已被允许发言".into());
                            }
                            Some(_) | None => {
                                app.mic_on = false;
                                if let Some(handle) = &app.voice_handle {
                                    let _ = handle.commands.send_blocking(
                                        crate::voice::VoiceCommand::SetMic(false),
                                    );
                                }
                            }
                        }
                    }
                    app.stage_data = data.stage;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn start_stage(&mut self, cx: &mut Context<Self>) {
        let key = self.session_key();
        let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let topic = format!("{} 的 Stage", self.active_channel);
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::start_stage(&channel_id, &topic), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.stage_notice = Some("Stage 已开始".into());
                        app.stage_my_role = Some("speaker".into());
                        app.mic_on = true;
                        if let Some(handle) = &app.voice_handle {
                            let _ = handle
                                .commands
                                .send_blocking(crate::voice::VoiceCommand::SetMic(true));
                        }
                        app.refresh_stage(cx);
                    }
                    Err(error) => {
                        app.stage_notice = Some(format!("开始失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn join_stage(&mut self, cx: &mut Context<Self>) {
        let Some(stage) = self.stage_data.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        if self.voice_channel.as_ref().map(|(_, name)| name) != Some(&self.active_channel) {
            self.toggle_voice(self.active_server, self.active_channel.clone(), cx);
        }
        self.mic_on = false;
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetMic(false));
        }
        let stage_id = stage.id;
        cx.spawn(async move |this, cx| {
            let _ = net.execute(api::join_stage(&stage_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.refresh_stage(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn request_stage_speak(&mut self, cx: &mut Context<Self>) {
        let Some(stage) = self.stage_data.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = net.execute(api::request_stage_speak(&stage.id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.stage_notice = Some("已申请发言，等待主持人".into());
                app.refresh_stage(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn promote_stage_member(
        &mut self,
        user_id: String,
        role: &'static str,
        cx: &mut Context<Self>,
    ) {
        let Some(stage) = self.stage_data.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = net
                .execute(api::promote_stage_speaker(&stage.id, &user_id, role), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.refresh_stage(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn leave_stage(&mut self, cx: &mut Context<Self>) {
        let Some(stage) = self.stage_data.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = net.execute(api::leave_stage(&stage.id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.stage_my_role = None;
                app.refresh_stage(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn end_stage(&mut self, cx: &mut Context<Self>) {
        let Some(stage) = self.stage_data.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = net.execute(api::end_stage(&stage.id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.stage_data = None;
                app.stage_my_role = None;
                app.mic_on = false;
                if app.voice_channel.as_ref().map(|(_, name)| name)
                    == Some(&app.active_channel)
                {
                    app.toggle_voice(app.active_server, app.active_channel.clone(), cx);
                }
                app.stage_notice = Some("Stage 已结束".into());
                cx.notify();
            });
        })
        .detach();
    }

    // 论坛频道
    // -----------------------------------------------------------------------

    /// 当前是否停留在论坛频道（服务器视图 + 当前频道为 Forum）。
    pub(crate) fn is_stage_view(&self) -> bool {
        self.view_mode == ViewMode::Server
            && self.channel_kind(&self.active_channel) == Some(ChannelKind::Stage)
    }

    pub(crate) fn is_forum_view(&self) -> bool {
        if self.view_mode != ViewMode::Server {
            return false;
        }
        self.channel_kind(&self.active_channel) == Some(ChannelKind::Forum)
    }

    /// 当前论坛帖子的归属键：(服务器名, 频道名)。
    fn forum_key(&self) -> (String, String) {
        (self.active_server_name(), self.active_channel.clone())
    }

    /// 当前频道下、按搜索词与排序过滤后的帖子（置顶恒定在前）。
    pub(crate) fn forum_visible_posts(&self) -> Vec<ForumPost> {
        let (server, channel) = self.forum_key();
        let query = self.forum_query.to_lowercase();
        let mut posts: Vec<ForumPost> = self
            .forum_posts
            .iter()
            .filter(|post| post.server == server && post.channel == channel && post.matches(&query))
            .cloned()
            .collect();
        // 未回应筛选：只保留零回帖的帖子。
        if self.forum_sort == ForumSort::Unanswered {
            posts.retain(|post| post.reply_count() == 0);
        }
        posts.sort_by(|a, b| {
            // 置顶优先，其次按排序方式。
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| match self.forum_sort {
                    ForumSort::Recent => a.last_activity().cmp(&b.last_activity()),
                    ForumSort::Popular => b.reply_count().cmp(&a.reply_count()),
                    ForumSort::Unanswered => a.minutes_ago.cmp(&b.minutes_ago),
                })
        });
        posts
    }

    /// 当前打开的帖子详情（按 id 精确查找）。
    pub(crate) fn forum_open_post(&self) -> Option<ForumPost> {
        let id = self.forum_open.as_deref()?;
        self.forum_posts.iter().find(|post| post.id == id).cloned()
    }

    pub(crate) fn set_forum_sort(&mut self, sort: ForumSort, cx: &mut Context<Self>) {
        self.forum_sort = sort;
        cx.notify();
    }

    pub(crate) fn open_forum_post(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.forum_open = Some(id.clone());
        self.forum_notice = None;
        self.forum_reply_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        if self.is_online()
            && let Some(net) = self.net.clone()
        {
            let post_id = id.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute_as::<crate::net::dto::ForumPostDetailDto>(api::forum_post(&post_id), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Ok(detail) = result {
                        if let Some(post) =
                            app.forum_posts.iter_mut().find(|post| post.id == post_id)
                        {
                            post.replies = detail
                                .replies
                                .iter()
                                .map(|reply| ForumReply::new(
                                    reply.author.name.clone(),
                                    reply.author.color,
                                    reply.body.clone(),
                                    0,
                                ))
                                .collect();
                            post.reply_count_override = None;
                        }
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn close_forum_post(&mut self, cx: &mut Context<Self>) {
        self.forum_open = None;
        self.forum_notice = None;
        cx.notify();
    }

    pub(crate) fn toggle_forum_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_forum_view() {
            return;
        }
        let opening = !self.show_forum_composer;
        self.show_forum_composer = opening;
        self.forum_title_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.forum_body_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.forum_tag_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.forum_tags_draft.clear();
        self.forum_notice = None;
        cx.notify();
    }

    pub(crate) fn close_forum_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_forum_composer = false;
        self.forum_title_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.forum_body_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.forum_tag_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.forum_tags_draft.clear();
        cx.notify();
    }

    /// 发帖弹层里回车添加标签（去重，最多 5 个）。
    pub(crate) fn add_forum_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tag = self.forum_tag_edit.read(cx).value().trim().to_string();
        if tag.is_empty() {
            return;
        }
        if !self.forum_tags_draft.iter().any(|item| item == &tag) {
            if self.forum_tags_draft.len() >= 5 {
                self.forum_notice = Some("最多添加 5 个标签".into());
            } else {
                self.forum_tags_draft.push(tag);
            }
        }
        self.forum_tag_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    pub(crate) fn remove_forum_tag(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.forum_tags_draft.len() {
            self.forum_tags_draft.remove(index);
            cx.notify();
        }
    }

    /// 发帖：标题必填，写入当前服务器/频道，成功后自动打开详情。
    pub(crate) fn create_forum_post(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_forum_view() {
            return;
        }
        let title = self.forum_title_edit.read(cx).value().trim().to_string();
        if title.is_empty() {
            self.forum_notice = Some("请先填写帖子标题".into());
            cx.notify();
            return;
        }
        let body = self.forum_body_edit.read(cx).value().trim().to_string();
        let (server, channel) = self.forum_key();
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (
                self.remote
                    .channels
                    .get(&format!("{server}/{channel}"))
                    .cloned(),
                self.net.clone(),
            )
        {
            let tags = self.forum_tags_draft.clone();
            let title_for_post = title.clone();
            self.close_forum_composer(window, cx);
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::create_forum_post(&channel_id, &title_for_post, &body, &tags), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(value) => {
                        if let Some(post_id) = value.get("id").and_then(|id| id.as_str()) {
                            app.pending_forum_post = Some(post_id.to_string());
                        }
                        app.forum_notice = Some(format!("帖子「{title_for_post}」已发布"));
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.forum_notice = Some(format!("发帖失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0);
        let id = format!("forum-{}-{stamp}", self.active_server);
        let mut post = ForumPost::new(
            id.clone(),
            server,
            channel,
            title.clone(),
            self.me.display_name.clone(),
            self.me.color,
            body,
            0,
        );
        post.tags = self.forum_tags_draft.clone();
        self.forum_posts.push(post);
        self.log_audit(AuditKind::Channel, "发布了论坛帖子", title.clone());
        self.close_forum_composer(window, cx);
        self.forum_open = Some(id);
        self.forum_notice = Some(format!("帖子「{title}」已发布"));
        cx.notify();
    }

    /// 回帖：锁定的帖子不可回复。
    pub(crate) fn send_forum_reply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.forum_open.clone() else {
            return;
        };
        let body = self.forum_reply_edit.read(cx).value().trim().to_string();
        if body.is_empty() {
            return;
        }
        let online_reply = self
            .is_online()
            .then(|| {
                self.net
                    .clone()
                    .map(|net| (net, id.clone(), body.clone()))
            })
            .flatten();
        let Some(post) = self.forum_posts.iter_mut().find(|post| post.id == id) else {
            return;
        };
        if post.locked {
            self.forum_notice = Some("帖子已锁定，无法回复".into());
            cx.notify();
            return;
        }
        post.replies.push(ForumReply::new(
            self.me.display_name.clone(),
            self.me.color,
            body,
            0,
        ));
        if let Some((net, post_id, reply_body)) = online_reply {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::create_forum_reply(&post_id, &reply_body), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.forum_notice = Some(format!("回帖失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        self.forum_reply_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.forum_notice = Some("回复已发布".into());
        cx.notify();
    }

    pub(crate) fn toggle_forum_pin(&mut self, id: String, cx: &mut Context<Self>) {
        let mut pinned = false;
        let mut title = String::new();
        if let Some(post) = self.forum_posts.iter_mut().find(|post| post.id == id) {
            post.pinned = !post.pinned;
            pinned = post.pinned;
            title = post.title.clone();
        }
        if !title.is_empty() {
            if self.is_online()
                && let Some(net) = self.net.clone()
            {
                let post_id = id.clone();
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute(api::patch_forum_post(&post_id, Some(pinned), None), true)
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Err(error) = result {
                            app.forum_notice = Some(format!("置顶失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            self.log_audit(
                AuditKind::Channel,
                if pinned { "置顶了论坛帖子" } else { "取消置顶论坛帖子" },
                title.clone(),
            );
            self.forum_notice = Some(if pinned {
                format!("已置顶「{title}」")
            } else {
                format!("已取消置顶「{title}」")
            });
            cx.notify();
        }
    }

    pub(crate) fn toggle_forum_lock(&mut self, id: String, cx: &mut Context<Self>) {
        let mut locked = false;
        let mut title = String::new();
        if let Some(post) = self.forum_posts.iter_mut().find(|post| post.id == id) {
            post.locked = !post.locked;
            locked = post.locked;
            title = post.title.clone();
        }
        if !title.is_empty() {
            if self.is_online()
                && let Some(net) = self.net.clone()
            {
                let post_id = id.clone();
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute(api::patch_forum_post(&post_id, None, Some(locked)), true)
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Err(error) = result {
                            app.forum_notice = Some(format!("锁定失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            self.log_audit(
                AuditKind::Channel,
                if locked { "锁定了论坛帖子" } else { "解锁了论坛帖子" },
                title.clone(),
            );
            self.forum_notice = Some(if locked {
                format!("已锁定「{title}」，不再接受回复")
            } else {
                format!("已解锁「{title}」")
            });
            cx.notify();
        }
    }

    pub(crate) fn dismiss_forum_notice(&mut self, cx: &mut Context<Self>) {
        self.forum_notice = None;
        cx.notify();
    }

    pub(crate) fn clear_forum_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.forum_query.clear();
        self.forum_search
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// 删除服务器时清掉其名下所有帖子。
    pub(crate) fn remove_forum_posts_of_server(&mut self, server: &str) {
        self.forum_posts.retain(|post| post.server != server);
    }

    /// 服务器/频道改名时迁移论坛帖子的归属。
    pub(crate) fn rename_forum_server(&mut self, old: &str, new: &str) {
        for post in self.forum_posts.iter_mut() {
            if post.server == old {
                post.server = new.to_string();
            }
        }
    }

    // -----------------------------------------------------------------------
    // 消息书签
    // -----------------------------------------------------------------------

    /// 当前会话的定位三元组：(是否私信, 服务器名, 频道 / 好友名)。
    fn session_scope(&self) -> (bool, String, String) {
        if self.is_dm() {
            (true, String::new(), self.active_dm.clone().unwrap_or_default())
        } else {
            (
                false,
                self.servers[self.active_server].name.clone(),
                self.active_channel.clone(),
            )
        }
    }

    /// 当前会话里的某条消息是否已收藏。
    pub(crate) fn is_bookmarked(&self, index: usize) -> bool {
        let Some(message) = self.current_messages().get(index).cloned() else {
            return false;
        };
        let body = bookmark_body(&message);
        let (is_dm, server, channel) = self.session_scope();
        self.bookmarks
            .iter()
            .any(|b| b.in_session(is_dm, &server, &channel) && b.text == body)
    }

    /// 收藏 / 取消收藏当前会话里的某条消息（消息菜单入口）。
    pub(crate) fn toggle_bookmark(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(message) = self.current_messages().get(index).cloned() else {
            return;
        };
        let body = bookmark_body(&message);
        let (is_dm, server, channel) = self.session_scope();
        let existing = if !message.id.is_empty() {
            self.bookmarks
                .iter()
                .position(|b| b.message_id == message.id)
        } else {
            self.bookmarks
                .iter()
                .position(|b| b.in_session(is_dm, &server, &channel) && b.text == body)
        };
        if let Some(pos) = existing {
            let removed_id = self.bookmarks[pos].message_id.clone();
            if self.is_online()
                && !removed_id.is_empty()
                && let Some(net) = self.net.clone()
            {
                cx.spawn(async move |this, cx| {
                    let result = net.execute(api::remove_bookmark(&removed_id), true).await;
                    let _ = this.update(cx, |app, cx| {
                        if let Err(error) = result {
                            app.bookmark_notice = Some(format!("移除书签失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            self.bookmarks.remove(pos);
            self.bookmark_notice = Some("已从书签移除".into());
        } else {
            self.bookmarks.insert(
                0,
                Bookmark::new(
                    is_dm,
                    server,
                    channel,
                    message.author,
                    message.color.into(),
                    body,
                    message.time,
                    0,
                ),
            );
            if let Some(first) = self.bookmarks.first_mut() {
                first.message_id = message.id.clone();
                first.target_kind = if is_dm { "dm".into() } else { "channel".into() };
            }
            if self.is_online()
                && !message.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                let message_id = message.id.clone();
                let kind = if is_dm { "dm" } else { "channel" }.to_string();
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute(api::save_bookmark(&message_id, &kind), true)
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Err(error) = result {
                            app.bookmark_notice = Some(format!("保存书签失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            self.bookmark_notice = Some("已保存到书签".into());
        }
        self.close_message_menu();
        cx.notify();
    }

    /// 打开 / 关闭书签面板（与置顶、收件箱、日程、消息请求互斥）。
    pub(crate) fn toggle_bookmarks(&mut self, cx: &mut Context<Self>) {
        self.show_bookmarks = !self.show_bookmarks;
        if self.show_bookmarks {
            self.show_pins = false;
            self.show_inbox = false;
            self.show_events = false;
            self.show_message_requests = false;
            self.close_thread();
            self.close_read_receipts();
            self.close_edit_history();
            self.bookmark_notice = None;
        }
        self.profile_target = None;
        self.close_message_menu();
        cx.notify();
    }

    /// 面板列表：按关键词过滤，保持「最近保存在前」的顺序。
    pub(crate) fn visible_bookmarks(&self) -> Vec<Bookmark> {
        let query = self.bookmark_query.to_lowercase();
        self.bookmarks
            .iter()
            .filter(|b| b.matches(&query))
            .cloned()
            .collect()
    }

    /// 按身份移除一条书签。
    pub(crate) fn remove_bookmark(&mut self, target: &Bookmark, cx: &mut Context<Self>) {
        let before = self.bookmarks.len();
        self.bookmarks.retain(|b| !b.same_as(target));
        if self.bookmarks.len() != before {
            self.bookmark_notice = Some("已从书签移除".into());
        }
        cx.notify();
    }

    /// 跳回书签来源：切会话 → 按正文反查原消息 → 滚动并高亮。
    pub(crate) fn jump_to_bookmark(
        &mut self,
        target: &Bookmark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if target.is_dm {
            if !self.friends.iter().any(|f| f.name == target.channel) {
                self.bookmark_notice = Some("原私信会话已不存在".into());
                cx.notify();
                return;
            }
            self.open_dm(target.channel.clone(), window, cx);
        } else {
            let Some(server_index) = self.servers.iter().position(|s| s.name == target.server)
            else {
                self.bookmark_notice = Some("原服务器已不存在".into());
                cx.notify();
                return;
            };
            self.view_mode = ViewMode::Server;
            self.active_server = server_index;
            self.active_channel = target.channel.clone();
            self.reset_session(window, cx);
        }

        // reset_session 会关掉面板，跳转后重新打开，方便连续翻书签。
        self.show_bookmarks = true;
        // 切会话后 reset_session 会清掉高亮并滚到底部，所以定位必须放在之后。
        let position = if !target.message_id.is_empty() {
            self.current_messages()
                .iter()
                .position(|m| m.id == target.message_id)
        } else {
            self.current_messages()
                .iter()
                .position(|m| m.text == target.text)
        };
        match position
        {
            Some(index) => {
                self.reveal_message(index);
                self.bookmark_notice = Some(format!("已定位到 {}", target.location_label()));
            }
            None => {
                if !target.message_id.is_empty() && self.has_more_messages() {
                    self.bookmark_notice = Some("正在加载更早的消息，稍后再点一次书签".into());
                    self.load_older_messages(cx);
                    return;
                }
                // 贴纸 / GIF / 附件消息没有正文，本来就无法按文本反查。
                let placeholder = target.text.starts_with('[') && target.text.ends_with(']');
                self.bookmark_notice = Some(if placeholder {
                    "贴纸 / 附件消息没有正文，只能查看书签副本".into()
                } else {
                    "原消息已删除，仅保留书签副本".into()
                });
            }
        }
        cx.notify();
    }

    pub(crate) fn dismiss_bookmark_notice(&mut self, cx: &mut Context<Self>) {
        self.bookmark_notice = None;
        cx.notify();
    }

    pub(crate) fn clear_bookmark_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.bookmark_query.clear();
        self.bookmark_search
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// 离开服务器时清掉它名下的书签（私信书签保留）。
    pub(crate) fn remove_bookmarks_of_server(&mut self, server: &str) {
        self.bookmarks.retain(|b| b.is_dm || b.server != server);
    }

    /// 服务器改名时迁移书签归属。
    pub(crate) fn rename_bookmarks_server(&mut self, old: &str, new: &str) {
        for bookmark in self.bookmarks.iter_mut() {
            if !bookmark.is_dm && bookmark.server == old {
                bookmark.server = new.to_string();
            }
        }
    }

    // -----------------------------------------------------------------------
    // 服务器欢迎屏幕
    // -----------------------------------------------------------------------

    /// 某服务器下的文字频道名（顺序即侧栏顺序）。
    fn text_channels_of(&self, server: &str) -> Vec<String> {
        self.servers
            .iter()
            .find(|s| s.name == server)
            .map(|s| {
                s.categories
                    .iter()
                    .flat_map(|category| category.channels.iter())
                    .filter(|channel| channel.kind == ChannelKind::Text)
                    .map(|channel| channel.name.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 取某服务器的欢迎屏幕：优先用配置过的文案，没有就按简介 + 文字频道合成。
    pub(crate) fn welcome_screen_for(&self, server: &str) -> Option<ServerWelcome> {
        let info = self.servers.iter().find(|s| s.name == server)?;
        let channels = self.text_channels_of(server);
        let mut welcome = self
            .welcome_screens
            .iter()
            .find(|welcome| welcome.server == server)
            .cloned()
            .unwrap_or_else(|| {
                let defaults: Vec<&str> = channels.iter().take(3).map(String::as_str).collect();
                ServerWelcome::new(
                    info.name.clone(),
                    format!("欢迎来到{}", info.name),
                    if info.description.trim().is_empty() {
                        "先看看下面的频道，找到感兴趣的话题就开始聊吧。".to_string()
                    } else {
                        info.description.clone()
                    },
                )
                .rules(vec![
                    WelcomeRule::new("友善交流", "尊重不同观点，不人身攻击、不刷屏。"),
                    WelcomeRule::new("按频道发帖", "尽量把内容发到对应频道，方便别人找到。"),
                ])
                .recommended(&defaults)
            });
        // 推荐频道可能已被删除，渲染前按现存频道裁剪一次。
        welcome.retain_recommended(&channels);
        Some(welcome)
    }

    /// 打开某服务器的欢迎屏幕；推荐频道默认全选、规则默认未同意。
    pub(crate) fn open_welcome(&mut self, server: String, cx: &mut Context<Self>) {
        let Some(welcome) = self.welcome_screen_for(&server) else {
            return;
        };
        self.welcome_selected = welcome.recommended.clone();
        self.welcome_rule_agreed = false;
        self.welcome_target = Some(server);

        // 欢迎页是顶层模态，先把其它浮层收起来，避免叠着显示。
        self.show_settings = false;
        self.show_server_settings = false;
        self.show_search_center = false;
        self.show_help_center = false;
        self.show_server_menu = false;
        self.show_status_menu = false;
        self.show_invite = false;
        self.show_create_server = false;
        self.show_create_channel = false;
        self.show_voice_room = false;
        self.channel_menu = None;
        self.category_menu = None;
        self.member_menu = None;
        self.profile_target = None;
        self.close_message_menu();
        self.close_thread();
        self.close_read_receipts();
        self.close_edit_history();
        self.show_pins = false;
        self.show_bookmarks = false;
        self.show_inbox = false;
        self.show_events = false;
        self.show_message_requests = false;
        cx.notify();
    }

    /// 服务器菜单入口：看当前服务器的欢迎屏幕。
    pub(crate) fn open_active_welcome(&mut self, cx: &mut Context<Self>) {
        let server = self.servers[self.active_server].name.clone();
        self.open_welcome(server, cx);
    }

    pub(crate) fn close_welcome(&mut self, cx: &mut Context<Self>) {
        self.welcome_target = None;
        self.welcome_rule_agreed = false;
        self.welcome_selected.clear();
        cx.notify();
    }

    /// 勾选 / 取消「我已阅读并同意以上规则」。
    pub(crate) fn toggle_welcome_rule(&mut self, cx: &mut Context<Self>) {
        self.welcome_rule_agreed = !self.welcome_rule_agreed;
        cx.notify();
    }

    /// 多选推荐频道。
    pub(crate) fn toggle_welcome_channel(&mut self, name: String, cx: &mut Context<Self>) {
        if let Some(pos) = self.welcome_selected.iter().position(|channel| channel == &name) {
            self.welcome_selected.remove(pos);
        } else {
            self.welcome_selected.push(name);
        }
        cx.notify();
    }

    /// 当前欢迎页是否允许「开始聊天」：需要同意规则且还没勾时不允许。
    pub(crate) fn welcome_can_confirm(&self) -> bool {
        let Some(server) = &self.welcome_target else {
            return false;
        };
        match self.welcome_screen_for(server) {
            Some(welcome) => !welcome.require_rules || self.welcome_rule_agreed,
            None => false,
        }
    }

    /// 完成欢迎流程：记住已同意、按勾选的推荐频道进入，然后关闭。
    pub(crate) fn confirm_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.welcome_can_confirm() {
            return;
        }
        let Some(server) = self.welcome_target.clone() else {
            return;
        };
        if self.is_online()
            && let (Some(server_id), Some(net)) = (
                self.remote.servers.get(&server).cloned(),
                self.net.clone(),
            )
        {
            let channels: Vec<String> = self
                .welcome_selected
                .iter()
                .filter_map(|name| self.remote.channels.get(&format!("{server}/{name}")).cloned())
                .collect();
            let server_for_welcome = server.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::accept_welcome(&server_id, true, &channels),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        if !app.welcome_joined.iter().any(|name| name == &server_for_welcome) {
                            app.welcome_joined.push(server_for_welcome.clone());
                        }
                        app.welcome_target = None;
                        app.welcome_rule_agreed = false;
                        app.welcome_selected.clear();
                        cx.notify();
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("同意规则失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        if !self.welcome_joined.iter().any(|name| name == &server) {
            self.welcome_joined.push(server.clone());
        }
        let channels = self.text_channels_of(&server);
        // 勾了推荐频道就进第一个（按侧栏顺序），没勾就留在当前频道。
        let target = channels
            .iter()
            .find(|channel| self.welcome_selected.contains(channel))
            .cloned();

        self.welcome_target = None;
        self.welcome_rule_agreed = false;
        self.welcome_selected.clear();
        if let Some(channel) = target {
            self.view_mode = ViewMode::Server;
            self.active_channel = channel;
            self.reset_session(window, cx);
        }
        cx.notify();
    }

    /// 某服务器是否已走完欢迎流程（同意过规则）。
    pub(crate) fn welcome_done_for(&self, server: &str) -> bool {
        self.welcome_joined.iter().any(|name| name == server)
    }

    /// 离开服务器时清掉它的欢迎配置与完成记录。
    pub(crate) fn remove_welcome_of_server(&mut self, server: &str) {
        self.welcome_screens.retain(|welcome| welcome.server != server);
        self.welcome_joined.retain(|name| name != server);
        if self.welcome_target.as_deref() == Some(server) {
            self.welcome_target = None;
            self.welcome_rule_agreed = false;
            self.welcome_selected.clear();
        }
    }

    /// 服务器改名时迁移欢迎配置与完成记录。
    pub(crate) fn rename_welcome_server(&mut self, old: &str, new: &str) {
        for welcome in self.welcome_screens.iter_mut() {
            if welcome.server == old {
                welcome.server = new.to_string();
            }
        }
        for name in self.welcome_joined.iter_mut() {
            if name == old {
                *name = new.to_string();
            }
        }
        if self.welcome_target.as_deref() == Some(old) {
            self.welcome_target = Some(new.to_string());
        }
    }

    // -----------------------------------------------------------------------
    // 服务器加成
    // -----------------------------------------------------------------------

    /// 某服务器的加成记录；没有记录时返回 0 次的空记录（新建服务器也会走这里）。
    pub(crate) fn boost_of(&self, server: &str) -> ServerBoost {
        self.boosts
            .iter()
            .find(|boost| boost.server == server)
            .cloned()
            .unwrap_or_else(|| ServerBoost::new(server))
    }

    /// 当前服务器的加成记录。
    pub(crate) fn active_boost(&self) -> ServerBoost {
        self.boost_of(&self.active_server_name())
    }

    /// 加成 / 撤销加成当前服务器（Demo 里只有「你」能真的操作）。
    pub(crate) fn toggle_boost(&mut self, cx: &mut Context<Self>) {
        let server = self.active_server_name();
        if server.is_empty() {
            return;
        }
        let boosted = self.active_boost().boosted_by("你");
        if self.is_online()
            && let (Some(server_id), Some(net)) = (
                self.remote.servers.get(&server).cloned(),
                self.net.clone(),
            )
        {
            let active = !boosted;
            let server_for_boost = server.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::toggle_boost(&server_id, active), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.boost_notice = Some(if active {
                            format!("已加成「{server_for_boost}」")
                        } else {
                            format!("已撤销对「{server_for_boost}」的加成")
                        });
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.boost_notice = Some(format!("加成失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }

        if boosted {
            if let Some(boost) = self.boosts.iter_mut().find(|boost| boost.server == server) {
                boost.remove_by("你");
            }
            self.boost_notice = Some(format!("已撤销对「{server}」的加成"));
            self.log_audit(AuditKind::Server, "撤销加成", format!("「{server}」"));
        } else {
            let me = Booster::new("你", 0x5865f2, 0);
            match self.boosts.iter_mut().find(|boost| boost.server == server) {
                Some(boost) => boost.boosters.insert(0, me),
                None => self.boosts.push(ServerBoost::new(server.clone()).with(vec![me])),
            }
            let boost = self.boost_of(&server);
            self.boost_notice = Some(match boost.remaining() {
                Some(left) => format!(
                    "已加成「{server}」，距离等级 {} 还差 {left} 次",
                    boost.level() + 1
                ),
                None => format!("已加成「{server}」，服务器已经是最高等级"),
            });
            self.log_audit(AuditKind::Server, "服务器加成", format!("「{server}」"));
        }
        // 加成会抬高头像/表情等配额，提示条不自动消失，由用户关掉或切页时清理。
        cx.notify();
    }

    /// 从侧栏加成条或菜单直达「加成」设置页。
    pub(crate) fn open_boost_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_server_settings(window, cx);
        self.server_settings_section = ServerSettingsSection::Boost;
        self.boost_notice = None;
        cx.notify();
    }

    pub(crate) fn dismiss_boost_notice(&mut self, cx: &mut Context<Self>) {
        self.boost_notice = None;
        cx.notify();
    }

    /// 离开服务器时清掉它的加成记录。
    pub(crate) fn remove_boost_of_server(&mut self, server: &str) {
        self.boosts.retain(|boost| boost.server != server);
    }

    /// 服务器改名时迁移加成记录。
    pub(crate) fn rename_boost_server(&mut self, old: &str, new: &str) {
        for boost in self.boosts.iter_mut() {
            if boost.server == old {
                boost.server = new.to_string();
            }
        }
    }

    /// 删除服务器时清掉其名下所有活动。
    pub(crate) fn remove_events_of_server(&mut self, server: &str) {
        self.events.retain(|event| event.server != server);
    }

    /// 服务器改名时迁移活动归属。
    pub(crate) fn rename_events_server(&mut self, old: &str, new: &str) {
        for event in self.events.iter_mut() {
            if event.server == old {
                event.server = new.to_string();
            }
        }
    }

    /// 删除当前会话的第 index 条消息；同时迁移该会话里话题的根消息下标。
    pub(crate) fn delete_message(&mut self, index: usize, cx: &mut Context<Self>) {
        let key = self.session_key();
        let message_id = self
            .current_messages()
            .get(index)
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty());
        let removed = self
            .current_messages_mut()
            .is_some_and(|messages| index < messages.len());
        if removed {
            if let Some(messages) = self.current_messages_mut() {
                messages.remove(index);
            }
            if let Some(list) = self.threads.get_mut(&key) {
                list.retain(|thread| thread.root_index != index);
                for thread in list.iter_mut() {
                    if thread.root_index > index {
                        thread.root_index -= 1;
                    }
                }
            }
            match self.thread_root {
                Some(root) if root == index => self.close_thread(),
                Some(root) if root > index => self.thread_root = Some(root - 1),
                _ => {}
            }
            // 回执与编辑历史浮层记录的都是消息下标，删除后同样要迁移或关闭。
            if let Some((at, x, y)) = self.read_receipts {
                if at == index {
                    self.close_read_receipts();
                } else if at > index {
                    self.read_receipts = Some((at - 1, x, y));
                }
            }
            if let Some((at, x, y)) = self.edit_history {
                if at == index {
                    self.close_edit_history();
                } else if at > index {
                    self.edit_history = Some((at - 1, x, y));
                }
            }
        }
        self.close_message_menu();
        if let (Some(id), Some(net)) = (message_id, self.net.clone()) {
            let group_id = self.active_group.clone();
            cx.spawn(async move |this, cx| {
                let call = match &group_id {
                    Some(group_id) => api::delete_group_message(group_id, &id),
                    None => api::delete_message(&id),
                };
                if let Err(error) = net.execute(call, true).await {
                    let _ = this.update(cx, |app, cx| {
                        app.automod_notice = Some(format!("删除失败：{}", error.user_message()));
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        cx.notify();
    }

    /// 复制消息文本到系统剪贴板。
    pub(crate) fn copy_message(&self, index: usize, cx: &mut Context<Self>) {
        if let Some(text) = self
            .current_messages()
            .get(index)
            .map(|m| m.text.clone())
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 话题（Thread）
    // -----------------------------------------------------------------------

    /// 某条主消息上的话题回复数，没有话题时为 0。
    pub(crate) fn thread_count(&self, index: usize) -> usize {
        self.threads
            .get(&self.session_key())
            .and_then(|list| list.iter().find(|thread| thread.root_index == index))
            .map(|thread| thread.replies.len())
            .unwrap_or(0)
    }

    /// 当前打开话题的克隆数据（面板只读渲染用）。
    pub(crate) fn current_thread(&self) -> Option<ChatThread> {
        if !self.show_thread {
            return None;
        }
        let root = self.thread_root?;
        self.threads
            .get(&self.session_key())?
            .iter()
            .find(|thread| thread.root_index == root)
            .cloned()
    }

    /// 当前话题所依附的原消息（面板顶部展示上下文）。
    pub(crate) fn thread_root_message(&self) -> Option<Message> {
        self.thread_root
            .and_then(|index| self.current_messages().get(index).cloned())
    }

    /// 打开或查看某条消息的话题；同消息再次点击即关闭。已有话题不会重建。
    pub(crate) fn toggle_thread(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if index >= self.current_messages().len() {
            return;
        }
        if self.show_thread && self.thread_root == Some(index) {
            self.close_thread(); self.close_read_receipts(); self.close_edit_history();
            cx.notify();
            return;
        }

        let key = self.session_key();
        let title = self
            .current_messages()
            .get(index)
            .map(|message| {
                let text = message.text.trim();
                if text.is_empty() {
                    "新话题".to_string()
                } else {
                    let short: String = text.chars().take(16).collect();
                    if text.chars().count() > 16 {
                        format!("{short}…")
                    } else {
                        short
                    }
                }
            })
            .unwrap_or_else(|| "新话题".to_string());
        let message_id = self
            .current_messages()
            .get(index)
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty());
        let list = self.threads.entry(key).or_default();
        if !list.iter().any(|thread| thread.root_index == index) {
            list.push(ChatThread::new(index, title.clone(), Vec::new()));
        }

        if self.is_online()
            && let (Some(message_id), Some(net)) = (message_id, self.net.clone())
        {
            let thread_title = title.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::create_thread(&message_id, &thread_title), true)
                    .await;
                let _ = this.update(cx, |app, _cx| {
                    if let Ok(value) = result {
                        if let Some(thread_id) = value.get("id").and_then(|id| id.as_str())
                            && let Some(thread) = app
                                .threads
                                .values_mut()
                                .flat_map(|list| list.iter_mut())
                                .find(|thread| thread.id.is_empty() && thread.title == thread_title)
                        {
                            thread.id = thread_id.to_string();
                        }
                    }
                });
            })
            .detach();
        }

        self.show_thread = true;
        self.thread_root = Some(index);
        self.show_pins = false;
        self.show_inbox = false;
        self.show_bookmarks = false;
        self.profile_target = None;
        self.close_message_menu();
        self.thread_input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    /// 关闭话题面板（不清空已保存的话题内容）。
    pub(crate) fn close_thread(&mut self) {
        self.show_thread = false;
        self.thread_root = None;
    }

    // -----------------------------------------------------------------------
    // 已读回执详情
    // -----------------------------------------------------------------------

    /// 打开某条消息的已读详情；坐标来自消息状态行的鼠标按下事件。
    pub(crate) fn open_read_receipts(
        &mut self,
        index: usize,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        self.read_receipts = Some((index, x, y));
        self.close_message_menu();
        self.close_edit_history();
        self.profile_target = None;
        cx.notify();
    }

    /// 关闭已读详情浮层（不改消息数据）。
    pub(crate) fn close_read_receipts(&mut self) {
        self.read_receipts = None;
    }

    /// 打开消息提醒浮层：选择提醒时间并查看/取消该消息的待处理提醒。
    pub(crate) fn open_reminder(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(message) = self.current_messages().get(index).cloned() else {
            return;
        };
        if message.id.is_empty() {
            return;
        }
        let kind = if self.active_group.is_some() {
            "group"
        } else if self.view_mode == ViewMode::DirectMessage {
            "dm"
        } else {
            "channel"
        };
        let text = message.text.trim();
        let excerpt: String = text.chars().take(48).collect();
        let title = if excerpt.is_empty() {
            format!("{} 的消息", message.author)
        } else {
            format!("{}: {excerpt}", message.author)
        };
        let (x, y) = self.menu_message_point.unwrap_or((620., 360.));
        self.close_message_menu();
        self.close_edit_history();
        self.reminder_target = Some((kind.into(), message.id.clone(), title, x, y));
        self.reminder_items.clear();
        self.refresh_reminders(cx);
        cx.notify();
    }

    pub(crate) fn close_reminder(&mut self, cx: &mut Context<Self>) {
        self.reminder_target = None;
        self.reminder_items.clear();
        cx.notify();
    }

    fn refresh_reminders(&mut self, cx: &mut Context<Self>) {
        let Some((_, message_id, _, _, _)) = self.reminder_target.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::ReminderDto>>(
                    api::reminders(&message_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if app
                    .reminder_target
                    .as_ref()
                    .map(|(_, id, _, _, _)| id.as_str())
                    != Some(message_id.as_str())
                {
                    return;
                }
                if let Ok(rows) = result {
                    app.reminder_items = rows;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn create_reminder(&mut self, minutes: u32, cx: &mut Context<Self>) {
        let Some((kind, message_id, _, _, _)) = self.reminder_target.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            self.automod_notice = Some("离线状态无法设置提醒".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::create_reminder(&kind, &message_id, minutes), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => app.automod_notice = Some("已设置提醒".into()),
                    Err(error) => {
                        app.automod_notice = Some(format!("设置提醒失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
            let _ = this.update(cx, |app, cx| app.refresh_reminders(cx));
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn cancel_reminder(&mut self, reminder_id: String, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let _ = net.execute(api::cancel_reminder(&reminder_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.refresh_reminders(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 打开编辑历史浮层（光标锚点），与回执 / 消息菜单互斥。
    pub(crate) fn open_edit_history(
        &mut self,
        index: usize,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        if !self
            .current_messages()
            .get(index)
            .is_some_and(|message| message.is_edited())
        {
            return;
        }
        self.close_message_menu();
        self.close_read_receipts();
        self.edit_history = Some((index, x, y));
        if let Some(group_id) = self.active_group.clone()
            && let Some(message_id) = self
                .current_messages()
                .get(index)
                .map(|message| message.id.clone())
                .filter(|id| !id.is_empty())
            && let Some(net) = self.net.clone()
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute_as::<Vec<crate::net::dto::GroupMessageEditDto>>(
                        api::group_message_edits(&group_id, &message_id),
                        true,
                    )
                    .await;
                if let Ok(rows) = result {
                    let _ = this.update(cx, |app, cx| {
                        if let Some(list) = app.group_messages.get_mut(&group_id)
                            && let Some(message) =
                                list.iter_mut().find(|message| message.id == message_id)
                        {
                            message.edit_history = rows
                                .iter()
                                .rev()
                                .map(|row| EditRevision {
                                    text: row.content.clone(),
                                    time: crate::net::hydrate::short_time(&row.created_at),
                                })
                                .collect();
                            message.edited = true;
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        cx.notify();
    }

    /// 从消息菜单打开编辑历史：右键用光标位置，行内菜单用默认位置。
    pub(crate) fn open_edit_history_from_menu(&mut self, index: usize, cx: &mut Context<Self>) {
        let (x, y) = self.menu_message_point.unwrap_or((620., 360.));
        self.close_message_menu();
        self.open_edit_history(index, x, y, cx);
    }

    /// 关闭编辑历史浮层。
    pub(crate) fn close_edit_history(&mut self) {
        self.edit_history = None;
    }

    /// 当前编辑历史：返回消息下标与历史版本列表（旧 → 新）。
    pub(crate) fn edit_history_detail(&self) -> Option<(usize, Vec<EditRevision>)> {
        let (index, _, _) = self.edit_history?;
        let revisions = self.current_messages().get(index)?.edit_history.clone();
        Some((index, revisions))
    }

    /// 当前回执详情：返回消息下标与读者列表，读者为空时不展示浮层。
    pub(crate) fn read_receipts_detail(&self) -> Option<(usize, Vec<ReadReceipt>)> {
        let (index, _, _) = self.read_receipts?;
        let message = self.current_messages().get(index).cloned()?;
        if message.readers.is_empty() {
            return None;
        }
        Some((index, message.readers))
    }

    /// 在当前话题里发送一条回复（Enter 触发，纯前端内存数据）。
    pub(crate) fn send_thread_reply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.thread_input.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        let Some(root) = self.thread_root else {
            return;
        };
        let key = self.session_key();
        let remote_thread = self
            .threads
            .get(&key)
            .and_then(|list| list.iter().find(|thread| thread.root_index == root))
            .map(|thread| thread.id.clone())
            .filter(|id| !id.is_empty());
        let Some(thread) = self
            .threads
            .get_mut(&key)
            .and_then(|list| list.iter_mut().find(|thread| thread.root_index == root))
        else {
            return;
        };
        thread
            .replies
            .push(ThreadReply::new("你", "刚刚", text.clone(), palette::accent()));
        if let (Some(thread_id), Some(net)) = (remote_thread, self.net.clone())
            && self.is_online()
        {
            let reply_text = text.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::create_thread_reply(&thread_id, &reply_text), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("话题回复失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        self.thread_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 消息转发
    // -----------------------------------------------------------------------

    /// 打开转发弹层：记住源消息下标、清空搜索并聚焦搜索框。
    pub(crate) fn open_forward(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.current_messages().get(index).is_none() {
            return;
        }
        self.forward_source = Some(index);
        self.show_forward = true;
        self.forward_query.clear();
        self.forward_search.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        self.close_message_menu();
        self.show_pins = false;
        self.show_inbox = false;
        self.profile_target = None;
        self.emoji_picker_open = false;
        self.emoji_target = None;
        self.close_sticker_picker();
        self.show_attachment_picker = false;
        cx.notify();
    }

    /// 关闭转发弹层（Esc、遮罩、取消共用）。
    pub(crate) fn close_forward(&mut self) {
        self.show_forward = false;
        self.forward_source = None;
        self.forward_query.clear();
    }

    /// 转发弹层里展示的来源消息摘要：(作者, 摘要)。
    pub(crate) fn forward_summary(&self) -> Option<(&'static str, String)> {
        let index = self.forward_source?;
        let message = self.current_messages().get(index)?.clone();
        let excerpt = if !message.text.is_empty() {
            message.text.chars().take(80).collect::<String>()
        } else if let Some(sticker) = message.sticker {
            format!("[贴纸] {}", sticker.label)
        } else if let Some(gif) = message.gif {
            format!("[GIF] {}", gif.title)
        } else if let Some(attachment) = &message.attachment {
            format!("[附件] {}", attachment.name)
        } else {
            "（空消息）".to_string()
        };
        Some((message.author, excerpt))
    }

    /// 当前会话的展示标签：「#频道」或「@好友」，用于弹层副标题。
    pub(crate) fn current_origin_label(&self) -> String {
        if self.is_dm() {
            format!("@{}", self.active_dm.as_deref().unwrap_or(""))
        } else {
            format!("#{}", self.active_channel)
        }
    }

    /// 全部可转发目标：所有服务器的文字频道 + 现有私信会话。
    pub(crate) fn forward_targets(&self) -> Vec<ForwardTarget> {
        let mut targets = Vec::new();
        for server in &self.servers {
            for category in &server.categories {
                for channel in &category.channels {
                    if channel.kind == ChannelKind::Text {
                        targets.push(ForwardTarget::channel(
                            server.name.clone(),
                            channel.name.clone(),
                            server.color,
                        ));
                    }
                }
            }
        }
        for conversation in &self.dm_conversations {
            targets.push(ForwardTarget::dm(conversation.friend, conversation.color));
        }
        targets
    }

    /// 按搜索词过滤后的转发目标（匹配频道名/好友名与服务器名）。
    pub(crate) fn filtered_forward_targets(&self) -> Vec<ForwardTarget> {
        let query = self.forward_query.trim().to_lowercase();
        self.forward_targets()
            .into_iter()
            .filter(|target| {
                query.is_empty()
                    || target.channel.to_lowercase().contains(&query)
                    || target.server.to_lowercase().contains(&query)
            })
            .collect()
    }

    /// 把源消息转发到目标会话：保留作者/正文/附件/贴纸，附上来源标记。
    pub(crate) fn forward_message(&mut self, target: ForwardTarget, cx: &mut Context<Self>) {
        let Some(index) = self.forward_source else {
            return;
        };
        let Some(source) = self.current_messages().get(index).cloned() else {
            self.close_forward();
            return;
        };

        let label = target.label();
        let is_dm = target.is_dm;
        let target_id = if is_dm {
            self.remote.dms.get(&target.channel).cloned()
        } else {
            self.remote
                .channels
                .get(&format!("{}/{}", target.server, target.channel))
                .cloned()
        };

        // 在线：走服务端转发，由 Gateway 广播给目标会话（含双方私信）。
        if self.is_online() {
            let source_id = source.id.clone();
            if source_id.is_empty() {
                self.forward_notice = Some("消息尚未同步，暂不能转发".into());
                self.close_forward();
                cx.notify();
                return;
            }
            let Some(target_id) = target_id else {
                self.forward_notice = Some("目标会话尚未同步，暂不能转发".into());
                self.close_forward();
                cx.notify();
                return;
            };
            let Some(net) = self.net.clone() else {
                return;
            };
            self.forward_notice = Some(format!("正在转发到 {label}…"));
            self.close_forward();
            cx.spawn(async move |this, cx| {
                let request = if is_dm {
                    api::forward_message(&source_id, None, Some(&target_id))
                } else {
                    api::forward_message(&source_id, Some(&target_id), None)
                };
                let result = net.execute(request, true).await;
                let _ = this.update(cx, |app, cx| {
                    app.forward_notice = Some(match result {
                        Ok(_) => format!("已转发到 {label}"),
                        Err(error) => format!("转发失败：{}", error.user_message()),
                    });
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        // 离线/演示：保留本地插入。
        let origin = if self.is_dm() {
            ForwardOrigin::dm(self.active_dm.clone().unwrap_or_default())
        } else {
            ForwardOrigin::channel(
                self.active_server_ref().name.clone(),
                self.active_channel.clone(),
            )
        };
        let mut message =
            Message::new(source.author, "刚刚", source.text.clone(), palette::accent())
                .forwarded(origin);
        message.color = source.color;
        message.attachment = source.attachment.clone();
        message.voice = source.voice.clone();
        message.sticker = source.sticker;
        message.gif = source.gif;
        message.reply_to = source.reply_to;
        let same_session = match self.view_mode {
            ViewMode::DirectMessage => {
                is_dm && self.active_dm.as_deref() == Some(target.channel.as_str())
            }
            ViewMode::Server => {
                !is_dm
                    && self.active_server_ref().name == target.server
                    && self.active_channel == target.channel
            }
            ViewMode::Friends | ViewMode::Discover => false,
        };

        if is_dm {
            self.dm_messages
                .entry(target.channel.clone())
                .or_default()
                .push(message);
            if let Some(conversation) = self
                .dm_conversations
                .iter_mut()
                .find(|c| c.friend == target.channel)
            {
                conversation.preview = "转发了一条消息";
            }
        } else {
            let key = format!("{}/{}", target.server, target.channel);
            self.messages.entry(key).or_default().push(message);
        }

        self.forward_notice = Some(format!("已转发到 {label}"));
        self.close_forward();
        if same_session {
            self.chat_list.scroll_to_end();
        }
        cx.notify();
    }

    /// 点击转发消息的来源标签：跳回原频道/私信。
    pub(crate) fn jump_to_origin(
        &mut self,
        origin: ForwardOrigin,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.forward_notice = None;
        if origin.is_dm {
            self.open_dm(origin.channel, window, cx);
            return;
        }
        let index = origin
            .server
            .as_deref()
            .and_then(|name| self.servers.iter().position(|s| s.name == name));
        if let Some(index) = index {
            self.view_mode = ViewMode::Server;
            self.active_server = index;
            self.active_channel = origin.channel;
            self.reset_session(window, cx);
        }
    }

    /// 关闭转发成功提示条。
    pub(crate) fn dismiss_forward_notice(&mut self, cx: &mut Context<Self>) {
        self.forward_notice = None;
        cx.notify();
    }

    /// 打开/关闭置顶消息面板。
    pub(crate) fn toggle_pins(&mut self) {
        self.show_pins = !self.show_pins;
        if self.show_pins {
            self.show_inbox = false;
            self.show_events = false;
            self.show_message_requests = false;
            self.show_bookmarks = false;
            self.close_thread(); self.close_read_receipts(); self.close_edit_history();
        }
        self.profile_target = None;
        self.close_message_menu();
    }

    /// 当前会话中所有置顶消息。
    pub(crate) fn pinned_messages(&self) -> Vec<Message> {
        self.current_messages()
            .into_iter()
            .filter(|m| m.pinned)
            .collect()
    }

    /// 取消第 nth 个置顶消息（面板里展示的序号）。
    pub(crate) fn unpin_at(&mut self, nth: usize, cx: &mut Context<Self>) {
        if let Some(messages) = self.current_messages_mut() {
            let mut seen = 0;
            for message in messages.iter_mut() {
                if message.pinned {
                    if seen == nth {
                        message.pinned = false;
                        break;
                    }
                    seen += 1;
                }
            }
        }
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 在线状态
    // -----------------------------------------------------------------------

    /// 打开/关闭本人在线状态菜单。
    pub(crate) fn toggle_status_menu(&mut self) {
        self.show_status_menu = !self.show_status_menu;
    }

    /// 切换本人在线状态。
    pub(crate) fn set_my_status(&mut self, status: UserStatus) {
        self.my_status = status;
        self.show_status_menu = false;
    }

    // -----------------------------------------------------------------------
    // 消息编辑
    // -----------------------------------------------------------------------

    /// 进入编辑：把消息原文载入编辑器并聚焦。
    pub(crate) fn start_edit(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = self
            .current_messages()
            .get(index)
            .map(|m| m.text.clone())
            .unwrap_or_default();
        self.editor.update(cx, |input, cx| {
            input.set_value(&text, window, cx);
            input.focus(window, cx);
        });
        self.editing_message = Some(index);
        self.close_message_menu();
        cx.notify();
    }

    /// 保存编辑：用编辑器内容覆盖消息原文。
    pub(crate) fn commit_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let index = match self.editing_message {
            Some(index) => index,
            None => return,
        };
        let text = self.editor.read(cx).value().trim().to_string();
        let mut target_id = None;
        if !text.is_empty() {
            if let Some(message) = self.current_messages_mut().and_then(|m| m.get_mut(index)) {
                target_id = (!message.id.is_empty()).then(|| message.id.clone());
                if message.text != text {
                    // 编辑前先留存旧正文，供消息旁的「已编辑」历史浮层查看。
                    let previous = message.text.clone();
                    message.edit_history.push(EditRevision {
                        text: previous,
                        time: "刚刚",
                    });
                    message.edited = true;
                    message.text = text.clone();
                }
            }
        }
        if let (Some(id), Some(net)) = (target_id, self.net.clone()) {
            let body = text.clone();
            let group_id = self.active_group.clone();
            cx.spawn(async move |this, cx| {
                let call = match &group_id {
                    Some(group_id) => api::edit_group_message(group_id, &id, &body),
                    None => api::edit_message(&id, &body, None),
                };
                if let Err(error) = net.execute(call, true).await {
                    let _ = this.update(cx, |app, cx| {
                        app.automod_notice = Some(format!("编辑失败：{}", error.user_message()));
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        self.cancel_edit();
        self.clear_search(window, cx);
        cx.notify();
    }

    /// 取消编辑并清空编辑器。
    pub(crate) fn cancel_edit(&mut self) {
        self.editing_message = None;
    }

    /// 判断某条消息是否为本人发出（可编辑）。
    pub(crate) fn is_mine(&self, index: usize) -> bool {
        self.current_messages()
            .get(index)
            .map(|m| m.author == "你")
            .unwrap_or(false)
    }

    /// 删除入口：本人消息始终可删；群组内群主可删他人消息；频道沿用服务端权限判断。
    pub(crate) fn can_delete_message(&self, index: usize) -> bool {
        if self.is_mine(index) || !self.is_group() {
            return true;
        }
        let Some(group_id) = self.active_group.as_ref() else {
            return false;
        };
        self.group_dms
            .iter()
            .find(|group| &group.id == group_id)
            .is_some_and(|group| group.owner_id == self.remote.me_id)
    }

    // -----------------------------------------------------------------------
    // 好友页：标签、请求与屏蔽
    // -----------------------------------------------------------------------

    /// 切换好友页标签。
    pub(crate) fn set_friend_tab(&mut self, tab: FriendTab) {
        self.friend_tab = tab;
    }

    /// 收到的请求数量，用于标签角标。
    pub(crate) fn incoming_request_count(&self) -> usize {
        self.friend_requests.iter().filter(|r| r.incoming).count()
    }

    /// 发送好友请求：用户名#标签，校验格式与重复。
    pub(crate) fn send_friend_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.add_friend_input.read(cx).value().trim().to_string();
        if raw.is_empty() {
            return;
        }
        let Some((username, tag)) = raw.split_once('#') else {
            self.friend_notice = Some("请输入 用户名#标签，例如 Zoe#1234".into());
            cx.notify();
            return;
        };
        let username = username.trim().to_string();
        let tag = tag.trim().to_string();
        if username.is_empty() || tag.len() != 4 || !tag.chars().all(|ch| ch.is_ascii_digit()) {
            self.friend_notice = Some("标签必须是 4 位数字".into());
            cx.notify();
            return;
        }
        if self.friends.iter().any(|friend| friend.name == username)
            || self
                .friend_requests
                .iter()
                .any(|request| request.name == username || request.name == raw)
        {
            self.friend_notice = Some("已经是好友或已有待处理请求".into());
            cx.notify();
            return;
        }
        self.add_friend_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.friend_tab = FriendTab::Pending;
        self.friend_notice = None;

        let Some(net) = self.net.clone().filter(|_| self.is_online()) else {
            self.friend_requests.push(FriendRequest {
                id: String::new(),
                name: raw,
                color: palette::accent(),
                incoming: false,
            });
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::send_friend_request(&username, &tag, ""), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.friend_notice = Some(error.user_message());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// 接受收到的请求：从请求列表移除并加入好友。
    pub(crate) fn accept_request(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(request) = self.friend_requests.get(index).cloned() else {
            return;
        };
        if !request.incoming {
            return;
        }
        if self.is_online() && !request.id.is_empty() {
            let Some(net) = self.net.clone() else {
                return;
            };
            let request_id = request.id.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::accept_friend_request(&request_id), true).await;
                let _ = this.update(cx, |app, cx| {
                    match result {
                        Ok(_) => app.refresh_structure(cx),
                        Err(error) => {
                            app.friend_notice = Some(error.user_message());
                            cx.notify();
                        }
                    }
                });
            })
            .detach();
            return;
        }
        self.friend_requests.remove(index);
        let name: &'static str = Box::leak(request.name.into_boxed_str());
        self.friends.push(Friend {
            name,
            color: request.color,
            online: false,
            activity: "离线",
            group: String::new(),
        });
        cx.notify();
    }

    pub(crate) fn reject_request(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(request) = self.friend_requests.get(index).cloned() else {
            return;
        };
        if self.is_online() && !request.id.is_empty() {
            let Some(net) = self.net.clone() else {
                return;
            };
            let request_id = request.id.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::reject_friend_request(&request_id), true).await;
                let _ = this.update(cx, |app, cx| {
                    match result {
                        Ok(_) => app.refresh_structure(cx),
                        Err(error) => {
                            app.friend_notice = Some(error.user_message());
                            cx.notify();
                        }
                    }
                });
            })
            .detach();
            return;
        }
        self.friend_requests.remove(index);
        cx.notify();
    }

    /// 屏蔽好友：从好友列表移除并记入屏蔽名单。
    pub(crate) fn block_friend(&mut self, name: &'static str, cx: &mut Context<Self>) {
        if let Some(pos) = self.friends.iter().position(|f| f.name == name) {
            self.friends.remove(pos);
            if !self.blocked_users.iter().any(|n| n == name) {
                self.blocked_users.push(name.to_string());
            }
        }
        if self.is_online()
            && let (Some(user_id), Some(net)) = (
                self.remote
                    .friends
                    .get(name)
                    .or_else(|| self.remote.members.get(&format!("{}/{}", self.active_server_name(), name)))
                    .cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                if let Err(error) = net.execute(api::block_user(&user_id, ""), true).await {
                    let _ = this.update(cx, |app, cx| {
                        app.friend_notice = Some(error.user_message());
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    /// 取消屏蔽：从屏蔽名单移除。
    pub(crate) fn unblock_friend(&mut self, name: String, cx: &mut Context<Self>) {
        if let Some(pos) = self.blocked_users.iter().position(|n| n == &name) {
            self.blocked_users.remove(pos);
        }
        if self.is_online()
            && let (Some(user_id), Some(net)) =
                (self.remote.blocks.get(&name).cloned(), self.net.clone())
        {
            cx.spawn(async move |this, cx| {
                if let Err(error) = net.execute(api::unblock_user(&user_id), true).await {
                    let _ = this.update(cx, |app, cx| {
                        app.friend_notice = Some(error.user_message());
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    // ---------------------------- 好友分组 ----------------------------

    /// 分组显示顺序：自定义顺序在前，好友身上多出来的分组按首次出现补齐，空名（未分组）永远最后。
    /// 没有成员但仍在顺序表里的空分组也会返回，方便用户进去删掉它。
    pub(crate) fn friend_group_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .friend_groups
            .iter()
            .filter(|name| !name.is_empty())
            .cloned()
            .collect();
        for friend in &self.friends {
            if !friend.group.is_empty() && !names.iter().any(|name| name == &friend.group) {
                names.push(friend.group.clone());
            }
        }
        names.push(String::new());
        names
    }

    /// 好友当前所在的分组名；空字符串表示未分组。
    pub(crate) fn friend_group_of(&self, name: &str) -> String {
        self.friends
            .iter()
            .find(|friend| friend.name == name)
            .map(|friend| friend.group.clone())
            .unwrap_or_default()
    }

    /// 某个分组里的好友，保持 `friends` 里的原始顺序。
    pub(crate) fn friends_in_group(&self, group: &str) -> Vec<&Friend> {
        self.friends.iter().filter(|f| f.group == group).collect()
    }

    /// 分组标题右侧的「N 人在线」。
    pub(crate) fn group_online_count(&self, group: &str) -> usize {
        self.friends
            .iter()
            .filter(|f| f.group == group && f.online)
            .count()
    }

    pub(crate) fn is_group_collapsed(&self, group: &str) -> bool {
        self.collapsed_groups.iter().any(|name| name == group)
    }

    /// 折叠 / 展开分组（未分组也允许折叠）。
    pub(crate) fn toggle_group_collapsed(&mut self, group: String, cx: &mut Context<Self>) {
        if let Some(pos) = self.collapsed_groups.iter().position(|name| name == &group) {
            self.collapsed_groups.remove(pos);
        } else {
            self.collapsed_groups.push(group);
        }
        cx.notify();
    }

    /// 把好友身上出现、但顺序表里还没有的分组补进去，保证上下移动有稳定基准。
    fn normalize_groups(&mut self) {
        for name in self.friend_group_names() {
            if name.is_empty() {
                continue;
            }
            if !self.friend_groups.iter().any(|existing| existing == &name) {
                self.friend_groups.push(name);
            }
        }
    }

    /// 打开「新建分组」弹层。
    pub(crate) fn open_create_group(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.group_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.show_rename_group = false;
        self.rename_group_source.clear();
        self.show_create_group = true;
        self.friend_group_menu = None;
        self.friend_group_picker = None;
        cx.notify();
    }

    /// 新建分组：空名、「未分组」与重名都不生效。
    pub(crate) fn create_group(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.group_input.read(cx).value().trim().to_string();
        if name.is_empty() || name == "未分组" {
            return;
        }
        if self
            .friend_group_names()
            .iter()
            .any(|existing| existing == &name)
        {
            return;
        }
        self.group_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.show_create_group = false;
        if self.is_online() {
            if let Some(net) = self.net.clone() {
                let group_name = name.clone();
                cx.spawn(async move |this, cx| {
                    let result = net.execute(api::create_friend_group(&group_name), true).await;
                    let _ = this.update(cx, |app, cx| match result {
                        Ok(_) => app.refresh_structure(cx),
                        Err(error) => {
                            app.friend_notice = Some(error.user_message());
                            cx.notify();
                        }
                    });
                })
                .detach();
                cx.notify();
                return;
            }
        }
        self.friend_groups.push(name);
        cx.notify();
    }

    /// 打开重命名分组弹层，输入框预填当前分组名。
    pub(crate) fn open_group_rename(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.group_input.update(cx, |input, cx| {
            input.set_value(name.clone(), window, cx)
        });
        self.rename_group_source = name;
        self.show_create_group = false;
        self.show_rename_group = true;
        self.friend_group_menu = None;
        self.friend_group_picker = None;
        cx.notify();
    }

    /// 保存重命名：同步顺序表、成员身上的分组名与折叠状态。
    pub(crate) fn save_group_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.group_input.read(cx).value().trim().to_string();
        let source = std::mem::take(&mut self.rename_group_source);
        self.show_rename_group = false;
        self.group_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        if value.is_empty() || source.is_empty() || value == source || value == "未分组" {
            cx.notify();
            return;
        }
        if self
            .friend_group_names()
            .iter()
            .any(|existing| existing == &value)
        {
            cx.notify();
            return;
        }

        if self.is_online()
            && let (Some(group_id), Some(net)) = (
                self.remote.friend_groups.get(&source).cloned(),
                self.net.clone(),
            )
        {
            let new_name = value.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::rename_friend_group(&group_id, &new_name), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.friend_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            cx.notify();
            return;
        }
        if let Some(pos) = self.friend_groups.iter().position(|name| name == &source) {
            self.friend_groups[pos] = value.clone();
        }
        for friend in self.friends.iter_mut() {
            if friend.group == source {
                friend.group = value.clone();
            }
        }
        if let Some(pos) = self.collapsed_groups.iter().position(|name| name == &source) {
            self.collapsed_groups[pos] = value;
        }
        cx.notify();
    }

    /// 关闭分组弹层（新建与重命名共用）。
    pub(crate) fn close_group_dialog(&mut self, cx: &mut Context<Self>) {
        self.show_create_group = false;
        self.show_rename_group = false;
        self.rename_group_source.clear();
        cx.notify();
    }

    /// 删除分组：成员回到「未分组」，顺序表与折叠状态一并清掉。
    pub(crate) fn delete_group(&mut self, name: String, cx: &mut Context<Self>) {
        if name.is_empty() {
            return;
        }
        if self.is_online()
            && let (Some(group_id), Some(net)) = (
                self.remote.friend_groups.get(&name).cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::delete_friend_group(&group_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.friend_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            self.friend_group_menu = None;
            cx.notify();
            return;
        }
        self.friend_groups.retain(|existing| existing != &name);
        self.collapsed_groups.retain(|existing| existing != &name);
        for friend in self.friends.iter_mut() {
            if friend.group == name {
                friend.group.clear();
            }
        }
        self.friend_group_menu = None;
        cx.notify();
    }

    /// 分组上移 / 下移（delta = -1 / 1），到达边界时不动作。
    pub(crate) fn move_group(&mut self, name: String, delta: isize, cx: &mut Context<Self>) {
        self.normalize_groups();
        let Some(pos) = self.friend_groups.iter().position(|group| group == &name) else {
            return;
        };
        let target = pos as isize + delta;
        if target < 0 || target as usize >= self.friend_groups.len() {
            return;
        }
        self.friend_groups.swap(pos, target as usize);
        self.friend_group_menu = None;
        if self.is_online()
            && let Some(net) = self.net.clone()
        {
            let ids: Vec<String> = self
                .friend_groups
                .iter()
                .filter_map(|group| self.remote.friend_groups.get(group).cloned())
                .collect();
            if ids.len() == self.friend_groups.len() {
                cx.spawn(async move |this, cx| {
                    if let Err(error) = net.execute(api::order_friend_groups(&ids), true).await {
                        let _ = this.update(cx, |app, cx| {
                            app.friend_notice = Some(error.user_message());
                            app.refresh_structure(cx);
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
        }
        cx.notify();
    }

    /// 打开分组操作菜单（右键分组标题），同时收起其他浮层。
    pub(crate) fn open_group_menu(
        &mut self,
        name: String,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        self.friend_group_menu = Some(FriendGroupMenuState {
            name,
            anchor: MenuAnchor::Point(x, y),
        });
        self.friend_group_picker = None;
        self.profile_target = None;
        self.close_message_menu();
        self.channel_menu = None;
        self.category_menu = None;
        self.member_menu = None;
        self.show_pins = false;
        self.show_inbox = false;
        self.show_server_menu = false;
        self.show_status_menu = false;
        cx.notify();
    }

    /// 打开「移动到分组」菜单（好友行右侧文件夹按钮）。
    pub(crate) fn open_group_picker(
        &mut self,
        friend: String,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        self.friend_group_picker = Some(FriendGroupPickerState {
            friend,
            anchor: MenuAnchor::Point(x, y),
        });
        self.friend_group_menu = None;
        self.profile_target = None;
        self.close_message_menu();
        self.channel_menu = None;
        self.category_menu = None;
        self.member_menu = None;
        self.show_pins = false;
        self.show_inbox = false;
        self.show_server_menu = false;
        self.show_status_menu = false;
        cx.notify();
    }

    /// 把好友移动到指定分组；目标分组不在顺序表里时补到末尾。空名表示「未分组」。
    pub(crate) fn set_friend_group(
        &mut self,
        friend: String,
        group: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(pos) = self.friends.iter().position(|f| f.name == friend) {
            self.friends[pos].group = group.clone();
        }
        if !group.is_empty() && !self.friend_groups.iter().any(|name| name == &group) {
            self.friend_groups.push(group.clone());
        }
        if self.is_online()
            && let (Some(user_id), Some(net)) = (
                self.remote.friends.get(&friend).cloned(),
                self.net.clone(),
            )
        {
            let group_id = self.remote.friend_groups.get(&group).cloned();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::move_friend(&user_id, group_id.as_deref()), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.friend_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        self.friend_group_picker = None;
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 语音频道连接
    // -----------------------------------------------------------------------

    /// 加入/离开语音频道；在线时同步服务端房间与参与者，离线回退 Demo。
    pub(crate) fn toggle_voice(&mut self, server_index: usize, channel: String, cx: &mut Context<Self>) {
        let same = self
            .voice_channel
            .as_ref()
            .map(|(s, c)| *s == server_index && c == &channel)
            .unwrap_or(false);
        if same {
            self.leave_voice(cx);
            return;
        }

        self.dm_call = None;
        self.voice_participants = self.seed_voice_participants();
        let channel_id = self
            .servers
            .get(server_index)
            .map(|server| format!("{}/{}", server.name, channel))
            .and_then(|key| self.remote.channels.get(&key).cloned());
        self.voice_channel = Some((server_index, channel));
        self.voice_channel_id = channel_id.clone();
        self.voice_room = None;

        // 在线时加入真实语音房间：拿 token/room 并同步参与者投影。
        if let (true, Some(channel_id), Some(net)) = (self.is_online(), channel_id, self.net.clone()) {
            self.voice_joining = true;
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute_as::<crate::net::dto::VoiceJoinDto>(api::voice_join(&channel_id), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.voice_joining = false;
                    match result {
                        Ok(join) => {
                            app.voice_room = Some(join.room.clone());
                            app.start_voice_engine(&join.url, &join.token, cx);
                            app.voice_participants.clear();
                            for participant in &join.participants {
                                app.voice_participants.push(VoiceParticipant {
                                    user_id: participant.user_id.clone(),
                                    name: crate::data::persist::leak(participant.name.clone()),
                                    color: participant.color,
                                    muted: !participant.mic,
                                    camera: participant.camera,
                                    screen: participant.screen,
                                });
                            }
                            app.fetch_voice_permissions(cx);
                            app.refresh_soundboard(cx);
                        }
                        Err(error) => app.automod_notice = Some(format!("加入语音失败：{}", error.user_message())),
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn leave_voice(&mut self, cx: &mut Context<Self>) {
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (self.voice_channel_id.clone(), self.net.clone())
        {
            cx.spawn(async move |_, _| {
                let _ = net.execute(api::voice_leave(&channel_id), true).await;
            })
            .detach();
        }
        if let Some(handle) = self.voice_handle.take() {
            let _ = handle.commands.send_blocking(crate::voice::VoiceCommand::Disconnect);
        }
        self.voice_channel = None;
        self.voice_channel_id = None;
        self.voice_room = None;
        self.voice_camera_on = false;
        self.voice_screen_on = false;
        self.voice_can_moderate = false;
        self.screen_paused = false;
        self.screen_target_last = None;
        self.voice_participants.clear();
        self.voice_stats = None;
        self.voice_audio_processing = None;
        self.voice_cameras = None;
        self.voice_camera_actual = None;
        self.voice_camera_note = None;
        self.show_voice_room = false;
    }

    /// e2e/调试入口：
    /// - `DISCORD_DM_CALL_AUTO=call`：启动后自动向第一个私信会话发起语音呼叫；
    /// - `DISCORD_DM_CALL_AUTO=answer`：收到 CALL_RING 自动接听。
    fn maybe_auto_dm_call(&mut self, cx: &mut Context<Self>) {
        // 调试：按名字直接呼叫（可用于验证成员列表里的 username 解析）
        if let Ok(target) = std::env::var("DISCORD_DM_CALL_TO") {
            if !target.trim().is_empty() && self.dm_call.is_none() {
                self.start_dm_call(target, CallMode::Voice, cx);
            }
            return;
        }
        if std::env::var("DISCORD_DM_CALL_AUTO").ok().as_deref() != Some("call") {
            return;
        }
        if self.dm_call.is_some() || !self.is_online() {
            return;
        }
        let Some(friend) = self.dm_conversations.first().map(|c| c.friend.to_string()) else {
            return;
        };
        self.start_dm_call(friend, CallMode::Voice, cx);
    }

    /// e2e/调试入口：启动后按环境变量自动加入指定语音频道。
    fn maybe_autojoin_voice(&mut self, cx: &mut Context<Self>) {
        if self.voice_autojoin_done {
            return;
        }
        let Ok(channel_id) = std::env::var("DISCORD_VOICE_AUTOJOIN") else {
            return;
        };
        if channel_id.trim().is_empty() {
            return;
        }
        self.voice_autojoin_done = true;
        if let Ok(value) = std::env::var("DISCORD_VOICE_CAMERA_QUALITY")
            && let Some(quality) = crate::voice::CameraQuality::from_key(&value)
        {
            self.voice_camera_quality = quality;
        }
        let scope = format!("channel:{channel_id}");
        let Some(key) = self.session_key_for_scope(&scope) else {
            return;
        };
        let Some((server_name, channel_name)) = key.split_once('/') else {
            return;
        };
        let Some(server_index) = self
            .servers
            .iter()
            .position(|server| server.name == server_name)
        else {
            return;
        };
        self.toggle_voice(server_index, channel_name.to_string(), cx);
        if std::env::var("DISCORD_VOICE_CAMERA").ok().as_deref() == Some("1") {
            self.toggle_voice_camera(cx);
        }
        if std::env::var("DISCORD_VOICE_SCREEN").ok().as_deref() == Some("1") {
            self.force_full_screen_share(cx);
        }
    }

    /// 启动真实语音引擎（feature 未启用时返回，仅保留信令层）。
    fn start_voice_engine(&mut self, url: &str, token: &str, cx: &mut Context<Self>) {
        if !crate::voice::supported() {
            return;
        }
        let Some(handle) = crate::voice::start(url.to_string(), token.to_string()) else {
            return;
        };
        let events = handle.events.clone();
        #[cfg(feature = "voice-livekit")]
        let frames = handle.frames.clone();
        self.voice_handle = Some(handle);
        self.voice_stats = None;
        self.voice_audio_processing = None;

        // 引擎可能晚于开关创建：把已选中的音频处理/摄像头/屏幕状态补发一次
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetAudioProcessing(
                    crate::voice::AudioProcessing {
                        echo_cancellation: self.echo_cancellation,
                        noise_suppression: self.noise_suppression,
                        auto_gain_control: self.auto_gain_control,
                    },
                ));
            if let Some(device) = self.voice_camera_device.clone() {
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetCameraDevice(device));
            }
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetCameraQuality(
                    self.voice_camera_quality,
                ));
            if self.voice_camera_on {
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetCamera(true));
            }
            if self.voice_screen_on {
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetScreen(true));
            }
        }

        // 远端视频：BGRA → RenderImage，保留最近一帧（仅带引擎的构建）
        #[cfg(feature = "voice-livekit")]
        cx.spawn(async move |this, cx| {
            while let Ok(frame) = frames.recv().await {
                let _ = this.update(cx, |app, cx| {
                    app.apply_remote_video(frame, cx);
                    cx.notify();
                });
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            while let Ok(event) = events.recv().await {
                let close = matches!(
                    event,
                    crate::voice::VoiceEvent::Disconnected(_) | crate::voice::VoiceEvent::Failed(_)
                );
                let _ = this.update(cx, |app, cx| {
                    match &event {
                        crate::voice::VoiceEvent::Connected => {
                            app.voice_notice = Some("已连接语音".to_string());
                            app.refresh_voice_devices(cx);
                            app.refresh_voice_cameras(cx);
                            // e2e/调试：通话接通后自动开摄像头（DISCORD_DM_CALL_CAMERA=1）
                            if std::env::var("DISCORD_DM_CALL_CAMERA").ok().as_deref() == Some("1")
                                && app.dm_call.as_ref().is_some_and(|call| !call.camera_on)
                            {
                                if let Some(call) = app.dm_call.as_mut() {
                                    call.camera_on = true;
                                }
                                if let Some(handle) = &app.voice_handle {
                                    let _ = handle
                                        .commands
                                        .send_blocking(crate::voice::VoiceCommand::SetCamera(true));
                                }
                                app.sync_dm_call_state(cx);
                            }
                            if std::env::var("DISCORD_VOICE_SCREEN_FIRST")
                                .ok()
                                .as_deref()
                                == Some("1")
                            {
                                app.share_first_display(cx);
                            }
                            // e2e/调试：屏幕共享（DISCORD_DM_CALL_SCREEN=1）
                            if std::env::var("DISCORD_DM_CALL_SCREEN").ok().as_deref() == Some("1")
                                && app
                                    .dm_call
                                    .as_ref()
                                    .is_some_and(|call| !call.screen_sharing)
                            {
                                app.force_full_screen_share(cx);
                            }
                        }
                        crate::voice::VoiceEvent::Reconnecting => {
                            app.voice_notice = Some("语音重连中…".to_string());
                        }
                        crate::voice::VoiceEvent::Reconnected => {
                            app.voice_notice = Some("语音已恢复".to_string());
                            app.resync_voice(cx);
                        }
                        crate::voice::VoiceEvent::Soundboard { name, url } => {
                            app.voice_notice = Some(format!("{name} 播放了音效"));
                            crate::ui::sound::play_remote(url.clone());
                        }
                        crate::voice::VoiceEvent::ParticipantJoined(name) => {
                            app.voice_notice = Some(format!("{name} 加入了语音"));
                        }
                        crate::voice::VoiceEvent::ParticipantLeft(name) => {
                            app.voice_notice = Some(format!("{name} 离开了语音"));
                            app.active_speakers.retain(|speaker| speaker != name);
                            app.drop_video_frames(name);
                        }
                        crate::voice::VoiceEvent::MicUnavailable(reason) => {
                            app.voice_notice = Some(reason.clone());
                            app.voice_device_note = Some(reason.clone());
                        }
                        crate::voice::VoiceEvent::CameraUnavailable(reason) => {
                            app.voice_notice = Some(reason.clone());
                        }
                        crate::voice::VoiceEvent::CameraStarted { width, height } => {
                            app.voice_camera_actual = Some((*width, *height));
                        }
                        crate::voice::VoiceEvent::ScreenUnavailable(reason) => {
                            app.voice_notice = Some(reason.clone());
                        }
                        crate::voice::VoiceEvent::ActiveSpeakers(names) => {
                            if !names.is_empty() && names != &app.active_speakers {
                                eprintln!("[voice] active speakers={names:?}");
                            }
                            app.active_speakers = names.clone();
                        }
                        crate::voice::VoiceEvent::QualityChanged { low } => {
                            app.voice_notice = Some(if *low {
                                "网络较差，已降低画面质量".to_string()
                            } else {
                                "网络已恢复，画面质量已提升".to_string()
                            });
                        }
                        crate::voice::VoiceEvent::AudioProcessing(info) => {
                            app.voice_audio_processing = Some(*info);
                        }
                        crate::voice::VoiceEvent::Stats(stats) => {
                            app.voice_stats = Some(*stats);
                        }
                        crate::voice::VoiceEvent::Failed(reason) => {
                            app.voice_notice = Some(reason.clone());
                        }
                        crate::voice::VoiceEvent::Disconnected(reason) => {
                            app.voice_notice = Some(reason.clone());
                        }
                    }
                    if close {
                        app.voice_handle = None;
                        app.video_frames.clear();
                        app.video_focus = None;
                        app.active_speakers.clear();
                        app.remote_video_status = None;
                        app.voice_devices = None;
                        app.voice_input_device = None;
                        app.voice_output_device = None;
                        app.voice_device_note = None;
                        app.voice_cameras = None;
                        app.voice_camera_actual = None;
                        app.voice_camera_note = None;
                        app.voice_stats = None;
                        app.voice_audio_processing = None;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// 断线重连后同步语音状态：已有房间则拉取参与者，房间丢失则重新 join。
    fn resync_voice(&mut self, cx: &mut Context<Self>) {
        let Some(channel_id) = self.voice_channel_id.clone() else {
            return;
        };
        if !self.is_online() {
            return;
        }
        if self.voice_joining {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        if self.voice_room.is_some() {
            // 已在房间：拉取最新参与者投影
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute_as::<Vec<crate::net::dto::VoiceParticipantDto>>(
                        api::voice_participants(&channel_id),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Ok(rows) = result {
                        app.voice_participants.clear();
                        for participant in rows {
                            app.voice_participants.push(VoiceParticipant {
                                user_id: participant.user_id,
                                name: crate::data::persist::leak(participant.name),
                                color: participant.color,
                                muted: !participant.mic,
                                camera: participant.camera,
                                screen: participant.screen,
                            });
                        }
                        app.fetch_voice_permissions(cx);
                        cx.notify();
                    }
                });
            })
            .detach();
        } else {
            // 离线加入或 join 失败：重连后补一次
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute_as::<crate::net::dto::VoiceJoinDto>(api::voice_join(&channel_id), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Ok(join) = result {
                        app.voice_room = Some(join.room);
                        app.voice_participants.clear();
                        for participant in &join.participants {
                            app.voice_participants.push(VoiceParticipant {
                                user_id: participant.user_id.clone(),
                                name: crate::data::persist::leak(participant.name.clone()),
                                color: participant.color,
                                muted: !participant.mic,
                                camera: participant.camera,
                                screen: participant.screen,
                            });
                        }
                        app.fetch_voice_permissions(cx);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    /// 从在线成员里抽三位作为语音房间的其他参与者。
    fn seed_voice_participants(&self) -> Vec<VoiceParticipant> {
        self.members
            .iter()
            .filter(|member| member.online && base_name(member.name) != "你")
            .take(3)
            .map(|member| VoiceParticipant {
                user_id: String::new(),
                name: base_name(member.name),
                color: member.color,
                muted: false,
                camera: false,
                screen: false,
            })
            .collect()
    }

    /// 拉取当前服务器音板。
    pub(crate) fn refresh_soundboard(&mut self, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::SoundboardSoundDto>>(
                    api::soundboard(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = result {
                    app.soundboard_sounds = rows;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn toggle_soundboard(&mut self, cx: &mut Context<Self>) {
        self.soundboard_open = !self.soundboard_open;
        if self.soundboard_open {
            self.refresh_soundboard(cx);
        }
        cx.notify();
    }

    /// 播放音板：本地立即播放，同时通过 LiveKit 数据通道广播给房间。
    pub(crate) fn play_soundboard(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(sound) = self.soundboard_sounds.get(index).cloned() else {
            return;
        };
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::PlaySoundboard {
                    name: sound.name.clone(),
                    url: sound.url.clone(),
                });
        }
        crate::ui::sound::play_remote(sound.url.clone());
        self.voice_notice = Some(format!("播放音效：{}", sound.name));
        cx.notify();
    }

    /// 选择音频并上传为服务器音板音效（名称取文件名）。
    pub(crate) fn upload_soundboard(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("音频", &["mp3", "wav", "m4a", "ogg", "aac"])
            .pick_file()
        else {
            return;
        };
        let name: String = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("sound")
            .chars()
            .take(32)
            .collect();
        if name.trim().is_empty() {
            self.soundboard_notice = Some("文件名不能为空".into());
            cx.notify();
            return;
        }
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            self.soundboard_notice = Some("离线模式无法上传音效".into());
            cx.notify();
            return;
        };
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("sound.mp3")
            .to_string();
        let mime = mime_for_path(&path).to_string();
        self.soundboard_notice = Some("正在上传音效…".into());
        cx.spawn(async move |this, cx| {
            let result = net.upload_attachment(path, filename, mime).await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(file_id) => {
                    let Some(net) = app.net.clone() else {
                        return;
                    };
                    let request = api::create_sound(&server_id, &name, &file_id);
                    cx.spawn(async move |this, cx| {
                        let created = net.execute(request, true).await;
                        let _ = this.update(cx, |app, cx| {
                            app.soundboard_notice = Some(match created {
                                Ok(_) => "音效已上传".into(),
                                Err(error) => {
                                    format!("上传失败：{}", error.user_message())
                                }
                            });
                            app.refresh_soundboard(cx);
                            cx.notify();
                        });
                    })
                    .detach();
                }
                Err(error) => {
                    app.soundboard_notice = Some(format!("上传失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn delete_soundboard(&mut self, sound_id: String, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::delete_sound(&server_id, &sound_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.soundboard_notice = Some(match result {
                    Ok(_) => "音效已删除".into(),
                    Err(error) => format!("删除失败：{}", error.user_message()),
                });
                app.refresh_soundboard(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 语音房间面板显隐：仅连接语音时可用。
    pub(crate) fn toggle_voice_room(&mut self, cx: &mut Context<Self>) {
        if self.voice_channel.is_none() {
            return;
        }
        self.show_voice_room = !self.show_voice_room;
        cx.notify();
    }

    /// 关闭语音房间面板。
    pub(crate) fn close_voice_room(&mut self, cx: &mut Context<Self>) {
        self.show_voice_room = false;
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 私信语音 / 视频通话
    // -----------------------------------------------------------------------

    /// 发起私信通话；与服务器语音频道互斥（同一时间只能在一个通话里）。
    pub(crate) fn start_dm_call(&mut self, friend: String, mode: CallMode, cx: &mut Context<Self>) {
        let base = friend.trim();
        if base.is_empty() {
            return;
        }
        let base = base.to_string();
        let (color, online) = self
            .friends
            .iter()
            .find(|f| f.name == base)
            .map(|f| (f.color, f.online))
            .or_else(|| {
                self.members
                    .iter()
                    .find(|m| base_name(m.name) == base)
                    .map(|m| (m.color, m.online))
            })
            .unwrap_or((palette::accent(), false));

        self.leave_voice(cx);
        self.dm_call = Some(DmCall {
            friend: base.clone(),
            color,
            online,
            mode,
            connected: false,
            incoming: false,
            mic_on: self.mic_on,
            camera_on: mode == CallMode::Video,
            screen_sharing: false,
            call_id: None,
        });
        self.close_profile();
        self.close_quick_switcher();
        self.show_inbox = false;
        self.show_pins = false;
        self.close_message_menu();
        let existing_dm = self.remote.dms.get(&base).cloned();
        let target_user = self.remote.people.get(&base).cloned();
        if !self.is_online() {
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            cx.notify();
            return;
        };
        let kind = match mode {
            CallMode::Voice => "voice",
            CallMode::Video => "video",
        };
        let friend_for_call = base.clone();

        match (existing_dm, target_user) {
            (Some(dm_id), _) => self.dispatch_dm_call(net, dm_id, kind, friend_for_call, cx),
            (None, Some(user_id)) => {
                // 还没有私信：先建会话（同服/好友可直接建，否则落消息请求）
                cx.spawn(async move |this, cx| {
                    let opened = net
                        .execute(api::open_dm(&user_id, None), true)
                        .await;
                    let _ = this.update(cx, |app, cx| match opened {
                        Ok(value) => {
                            let Some(dm_id) = value
                                .get("dm")
                                .and_then(|dm| dm.get("id"))
                                .and_then(|id| id.as_str())
                                .map(str::to_string)
                            else {
                                app.dm_call = None;
                                app.automod_notice =
                                    Some("对方尚未接受私信请求，无法呼叫".into());
                                cx.notify();
                                return;
                            };
                            app.remote.dms.insert(friend_for_call.clone(), dm_id.clone());
                            if let Some(net) = app.net.clone() {
                                app.dispatch_dm_call(net, dm_id, kind, friend_for_call, cx);
                            }
                        }
                        Err(error) => {
                            app.dm_call = None;
                            app.automod_notice =
                                Some(format!("创建私信失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            (None, None) => {
                self.dm_call = None;
                self.automod_notice = Some(format!("找不到 {base} 的私信会话，请先发一条消息"));
            }
        }
        cx.notify();
    }

    /// 向已有私信发起呼叫，并处理返回的 token/url。
    fn dispatch_dm_call(
        &mut self,
        net: std::sync::Arc<crate::net::NetClient>,
        dm_id: String,
        kind: &'static str,
        friend_for_call: String,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::start_dm_call(&dm_id, kind), true).await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(value) => {
                    if let Some(call_id) = value.get("id").and_then(|id| id.as_str())
                        && let Some(call) = app.dm_call.as_mut()
                        && call.friend == friend_for_call
                    {
                        call.call_id = Some(call_id.to_string());
                        let url = value.get("url").and_then(|v| v.as_str()).unwrap_or("");
                        let token = value.get("token").and_then(|v| v.as_str()).unwrap_or("");
                        if !url.is_empty() && !token.is_empty() {
                            app.start_voice_engine(url, token, cx);
                        }
                    }
                }
                Err(error) => {
                    app.dm_call = None;
                    app.automod_notice = Some(format!("呼叫失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Demo：把「正在呼叫」推进为「已接通」。
    pub(crate) fn connect_dm_call(&mut self, cx: &mut Context<Self>) {
        let Some(friend) = self.dm_call.as_ref().map(|call| call.friend.clone()) else {
            return;
        };
        if self.is_online()
            && let (Some(dm_id), Some(net)) = (
                self.remote.dms.get(&friend).cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::accept_dm_call(&dm_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(value) => {
                        app.call_ring = None;
                        if let Some(call) = app.dm_call.as_mut() {
                            call.connected = true;
                        }
                        let url = value.get("url").and_then(|v| v.as_str()).unwrap_or("");
                        let token = value.get("token").and_then(|v| v.as_str()).unwrap_or("");
                        if !url.is_empty() && !token.is_empty() {
                            app.start_voice_engine(url, token, cx);
                        }
                        cx.notify();
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("接听失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        if let Some(call) = self.dm_call.as_mut() {
            call.connected = true;
        }
        cx.notify();
    }

    /// 当前频道已读：清本地角标并上报服务端（其它设备通过 CHANNEL_READ 同步）。
    pub(crate) fn mark_current_channel_read(&mut self, cx: &mut Context<Self>) {
        let key = self.session_key();
        let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
            return;
        };
        let Some(last) = self
            .messages
            .get(&key)
            .and_then(|list| list.last())
            .map(|message| message.id.clone())
        else {
            return;
        };
        self.mark_current_read();
        if !self.is_online() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |_, _| {
            let _ = net
                .execute(api::mark_channel_read(&channel_id, &last), true)
                .await;
        })
        .detach();
    }

    /// 当前私信已读：清角标并上报。
    pub(crate) fn mark_current_dm_read(&mut self, cx: &mut Context<Self>) {
        let Some(friend) = self.active_dm.clone() else {
            return;
        };
        let Some(dm_id) = self.remote.dms.get(&friend).cloned() else {
            return;
        };
        let last = self
            .dm_messages
            .get(&friend)
            .and_then(|list| list.last())
            .map(|message| message.id.clone());
        self.mark_current_read();
        if !self.is_online() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |_, _| {
            let _ = net
                .execute(api::mark_dm_read(&dm_id, last.as_deref()), true)
                .await;
        })
        .detach();
    }

    fn clear_channel_unread(&mut self, key: &str) {
        let Some((server, channel)) = key.split_once('/') else {
            return;
        };
        if let Some(server) = self.servers.iter_mut().find(|item| item.name == server)
            && let Some(channel) = server
                .categories
                .iter_mut()
                .flat_map(|category| category.channels.iter_mut())
                .find(|item| item.name == channel)
        {
            channel.unread = 0;
        }
    }

    /// 增加频道未读：当前频道但用户正翻看历史时，新消息不计为已读。
    fn bump_channel_unread(&mut self, key: &str) {
        let Some((server, channel)) = key.split_once('/') else {
            return;
        };
        if let Some(server) = self.servers.iter_mut().find(|item| item.name == server)
            && let Some(channel) = server
                .categories
                .iter_mut()
                .flat_map(|category| category.channels.iter_mut())
                .find(|item| item.name == channel)
        {
            channel.unread += 1;
        }
    }

    /// 增加私信未读：没有出现在侧栏的活跃会话也需要角标。
    fn bump_dm_unread(&mut self, friend: &str) {
        if let Some(conversation) = self
            .dm_conversations
            .iter_mut()
            .find(|conversation| conversation.friend == friend)
        {
            conversation.unread += 1;
        }
    }

    /// 追加一条通话记录（最新在前）。
    fn record_call(&mut self, outcome: &str) {
        let Some(call) = &self.dm_call else {
            return;
        };
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default();
        self.call_history.insert(
            0,
            crate::data::CallRecord {
                friend: call.friend.clone(),
                color: call.color,
                video: call.mode == CallMode::Video,
                incoming: call.incoming,
                outcome: outcome.to_string(),
                at,
            },
        );
        self.call_history.truncate(30);
    }

    pub(crate) fn toggle_call_history(&mut self, cx: &mut Context<Self>) {
        self.show_call_history = !self.show_call_history;
        if self.show_call_history {
            self.show_inbox = false;
            self.show_pins = false;
            self.show_events = false;
            self.show_message_requests = false;
            self.show_bookmarks = false;
            self.show_search_center = false;
        }
        cx.notify();
    }

    pub(crate) fn clear_call_history(&mut self, cx: &mut Context<Self>) {
        self.call_history.clear();
        cx.notify();
    }

    /// 拒接来电：调服务端拒绝并关闭面板。
    pub(crate) fn decline_dm_call(&mut self, cx: &mut Context<Self>) {
        self.call_ring = None;
        self.record_call("declined");
        let friend = self.dm_call.as_ref().map(|call| call.friend.clone());
        self.dm_call = None;
        self.screen_paused = false;
        self.screen_target_last = None;
        if self.is_online()
            && let (Some(friend), Some(net)) = (friend, self.net.clone())
            && let Some(dm_id) = self.remote.dms.get(&friend).cloned()
        {
            cx.spawn(async move |_, _| {
                let _ = net.execute(api::decline_dm_call(&dm_id), true).await;
            })
            .detach();
        }
        cx.notify();
    }

    /// 挂断私信通话（面板由 `dm_call.is_some()` 决定是否渲染）。
    pub(crate) fn end_dm_call(&mut self, cx: &mut Context<Self>) {
        self.call_ring = None;
        let outcome = self
            .dm_call
            .as_ref()
            .map(|call| if call.connected { "connected" } else { "cancelled" })
            .unwrap_or("cancelled");
        self.record_call(outcome);
        let friend = self.dm_call.as_ref().map(|call| call.friend.clone());
        if let Some(handle) = self.voice_handle.take() {
            let _ = handle.commands.send_blocking(crate::voice::VoiceCommand::Disconnect);
        }
        self.dm_call = None;
        if self.is_online()
            && let (Some(friend), Some(net)) = (friend, self.net.clone())
            && let Some(dm_id) = self.remote.dms.get(&friend).cloned()
        {
            cx.spawn(async move |_this, _cx| {
                let _ = net.execute(api::hangup_dm_call(&dm_id), true).await;
            })
            .detach();
        }
        cx.notify();
    }

    /// 通话内麦克风开关，与底部用户栏的 `mic_on` 互不覆盖。
    pub(crate) fn toggle_dm_call_mic(&mut self, cx: &mut Context<Self>) {
        if let Some(call) = self.dm_call.as_mut() {
            call.mic_on = !call.mic_on;
            let mic_on = call.mic_on;
            if let Some(handle) = &self.voice_handle {
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetMic(mic_on));
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetAudioProcessing(
                        crate::voice::AudioProcessing {
                            echo_cancellation: self.echo_cancellation,
                            noise_suppression: self.noise_suppression,
                            auto_gain_control: self.auto_gain_control,
                        },
                    ));
            }
        }
        self.sync_dm_call_state(cx);
        cx.notify();
    }

    /// 把私信通话的麦克风/摄像头/共享状态写回服务端（房间名 dm:{call_id}）。
    fn sync_dm_call_state(&mut self, cx: &mut Context<Self>) {
        let (Some(call_id), Some(call), Some(net)) = (
            self.dm_call.as_ref().and_then(|call| call.call_id.clone()),
            self.dm_call.as_ref(),
            self.net.clone(),
        ) else {
            return;
        };
        if !self.is_online() {
            return;
        }
        let mic = call.mic_on;
        let camera = call.camera_on;
        let screen = call.screen_sharing;
        let room = format!("dm:{call_id}");
        cx.spawn(async move |_, _| {
            let _ = net
                .execute(api::voice_set_state(&room, mic, camera, screen), true)
                .await;
        })
        .detach();
    }

    /// 通话内摄像头开关；关摄像头时同时停止屏幕分享，避免两个画面同时开着。
    pub(crate) fn toggle_dm_call_camera(&mut self, cx: &mut Context<Self>) {
        let camera_on = if let Some(call) = self.dm_call.as_mut() {
            call.camera_on = !call.camera_on;
            call.camera_on
        } else {
            false
        };
        if !camera_on {
            let shares_screen = self.screen_paused
                || self
                    .dm_call
                    .as_ref()
                    .is_some_and(|call| call.screen_sharing);
            if shares_screen {
                self.stop_screen_share(cx);
            }
            self.video_frames
                .remove(&("你".to_string(), "camera".to_string()));
            self.voice_camera_actual = None;
            if self.video_focus.as_ref() == Some(&("你".to_string(), "camera".to_string())) {
                self.video_focus = None;
            }
        }
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetCamera(camera_on));
        }
        self.sync_dm_call_state(cx);
        cx.notify();
    }

    /// 通话内屏幕分享开关；开分享时自动开摄像头，让预览区有画面。
    pub(crate) fn toggle_dm_call_screen(&mut self, cx: &mut Context<Self>) {
        self.request_screen_share(cx);
    }

    /// 群通话内摄像头开关；关闭摄像头时一并停止仍在进行的屏幕共享。
    pub(crate) fn toggle_group_call_camera(&mut self, cx: &mut Context<Self>) {
        self.voice_camera_on = !self.voice_camera_on;
        if !self.voice_camera_on {
            if self.voice_screen_on {
                self.stop_screen_share(cx);
            }
            self.video_frames
                .remove(&("你".to_string(), "camera".to_string()));
            self.voice_camera_actual = None;
        }
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetCamera(self.voice_camera_on));
        }
        self.sync_group_call_state(cx);
        cx.notify();
    }

    /// 暂停/恢复屏幕共享：暂停时保留目标，恢复无需重新选择；支持群通话、频道语音与私信通话。
    pub(crate) fn toggle_screen_pause(&mut self, cx: &mut Context<Self>) {
        let in_dm = self.dm_call.is_some();
        if self.screen_paused {
            if let Some(handle) = &self.voice_handle {
                let command = match &self.screen_target_last {
                    Some(target) => crate::voice::VoiceCommand::SetScreenTarget(target.clone()),
                    None => crate::voice::VoiceCommand::SetScreen(true),
                };
                let _ = handle.commands.send_blocking(command);
            }
            self.screen_paused = false;
            if in_dm {
                if let Some(call) = self.dm_call.as_mut() {
                    call.screen_sharing = true;
                }
                self.sync_dm_call_state(cx);
            } else {
                self.voice_screen_on = true;
                self.sync_voice_state(cx);
                self.sync_group_call_state(cx);
            }
            cx.notify();
            return;
        }
        let sharing = if in_dm {
            self.dm_call
                .as_ref()
                .is_some_and(|call| call.screen_sharing)
        } else {
            self.voice_screen_on
        };
        if !sharing {
            return;
        }
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetScreen(false));
        }
        self.screen_paused = true;
        if in_dm {
            if let Some(call) = self.dm_call.as_mut() {
                call.screen_sharing = false;
            }
            self.sync_dm_call_state(cx);
        } else {
            self.sync_voice_state(cx);
            self.sync_group_call_state(cx);
        }
        self.video_frames
            .remove(&("你".to_string(), "screen".to_string()));
        if self.video_focus.as_ref() == Some(&("你".to_string(), "screen".to_string())) {
            self.video_focus = None;
        }
        cx.notify();
    }

    pub(crate) fn set_group_call_page(&mut self, page: usize, cx: &mut Context<Self>) {
        self.group_call_page = page;
        cx.notify();
    }

    pub(crate) fn set_group_call_muted(
        &mut self,
        user_id: String,
        muted: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::mute_group_participant(&group_id, &user_id, muted), true)
                .await;
            if let Err(error) = result {
                let _ = this.update(cx, |app, cx| {
                    app.automod_notice = Some(format!("静音失败：{}", error.user_message()));
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn remove_group_call_participant(
        &mut self,
        user_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::remove_group_participant(&group_id, &user_id), true)
                .await;
            if let Err(error) = result {
                let _ = this.update(cx, |app, cx| {
                    app.automod_notice = Some(format!("移出失败：{}", error.user_message()));
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    /// 群通话内屏幕分享。
    pub(crate) fn toggle_group_call_screen(&mut self, cx: &mut Context<Self>) {
        self.request_screen_share(cx);
    }

    /// 把某位参与者移出语音房间：调用服务端治理接口，事件回写参与者列表。
    pub(crate) fn remove_voice_participant(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(participant) = self.voice_participants.get(index) else {
            return;
        };
        if participant.user_id.is_empty() {
            return;
        }
        let user_id = participant.user_id.clone();
        let Some(room) = self.voice_room.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.voice_participants.remove(index);
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::moderate_voice_participant(&room, &user_id, "remove"), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Err(error) = result {
                    app.automod_notice = Some(format!("移出语音失败：{}", error.user_message()));
                    app.refresh_voice_participants(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 切换某位参与者的服务器静音状态。
    pub(crate) fn toggle_participant_mute(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(participant) = self.voice_participants.get_mut(index) else {
            return;
        };
        if participant.user_id.is_empty() {
            return;
        }
        let user_id = participant.user_id.clone();
        let next_muted = !participant.muted;
        participant.muted = next_muted;
        let Some(room) = self.voice_room.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let action = if next_muted { "mute" } else { "unmute" };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::moderate_voice_participant(&room, &user_id, action), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Err(error) = result {
                    app.automod_notice = Some(format!("静音操作失败：{}", error.user_message()));
                    app.refresh_voice_participants(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 管理员关闭某参与者的摄像头。
    pub(crate) fn turn_off_voice_camera(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(participant) = self.voice_participants.get_mut(index) else {
            return;
        };
        if participant.user_id.is_empty() {
            return;
        }
        let user_id = participant.user_id.clone();
        participant.camera = false;
        let Some(room) = self.voice_room.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::moderate_voice_participant(&room, &user_id, "camera_off"),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Err(error) = result {
                    app.automod_notice = Some(format!("关闭摄像头失败：{}", error.user_message()));
                    app.refresh_voice_participants(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 管理员停止某参与者的屏幕共享。
    pub(crate) fn turn_off_voice_screen(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(participant) = self.voice_participants.get_mut(index) else {
            return;
        };
        if participant.user_id.is_empty() {
            return;
        }
        let user_id = participant.user_id.clone();
        participant.screen = false;
        let Some(room) = self.voice_room.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::moderate_voice_participant(&room, &user_id, "screen_off"),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Err(error) = result {
                    app.automod_notice = Some(format!("停止共享失败：{}", error.user_message()));
                    app.refresh_voice_participants(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 拉取当前用户在语音频道的治理权限，用于隐藏无权限操作。
    fn fetch_voice_permissions(&mut self, cx: &mut Context<Self>) {
        let (Some(channel_id), Some(net)) = (self.voice_channel_id.clone(), self.net.clone())
        else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::VoicePermissionsDto>(
                    api::voice_permissions(&channel_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(permissions) = result {
                    app.voice_can_moderate = permissions.manage_channels;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// 重新拉取当前语音频道参与者，事件丢失时兜底。
    fn refresh_voice_participants(&mut self, cx: &mut Context<Self>) {
        let (Some(channel_id), Some(net)) = (self.voice_channel_id.clone(), self.net.clone())
        else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::VoiceParticipantDto>>(
                    api::voice_participants(&channel_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = result {
                    app.voice_participants = rows
                        .into_iter()
                        .map(|participant| VoiceParticipant {
                            user_id: participant.user_id,
                            name: crate::data::persist::leak(participant.name),
                            color: participant.color,
                            muted: !participant.mic,
                            camera: participant.camera,
                            screen: participant.screen,
                        })
                        .collect();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn voice_label(&self) -> Option<(String, String)> {
        self.voice_channel
            .as_ref()
            .map(|(index, channel)| (self.servers[*index].name.clone(), channel.clone()))
    }

    // -----------------------------------------------------------------------
    // 用户设置
    // -----------------------------------------------------------------------

    // ---------------------------- 成员上下文菜单 ----------------------------

    /// 打开成员上下文菜单（右键成员行触发），同时收起其他浮层。
    pub(crate) fn open_member_menu(
        &mut self,
        name: &'static str,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        self.member_menu = Some(MemberMenuState {
            name,
            anchor: MenuAnchor::Point(x, y),
        });
        self.profile_target = None;
        self.close_message_menu();
        self.channel_menu = None;
        self.category_menu = None;
        self.show_pins = false;
        self.show_inbox = false;
        self.show_server_menu = false;
        self.show_status_menu = false;
        self.emoji_picker_open = false;
        self.emoji_target = None;
        cx.notify();
    }

    /// 关闭成员上下文菜单。
    pub(crate) fn close_member_menu(&mut self, cx: &mut Context<Self>) {
        self.member_menu = None;
        cx.notify();
    }

    /// 菜单目标成员的角色名，视图只读这一份解析结果。
    pub(crate) fn member_menu_role(&self) -> Option<&'static str> {
        let name = self.member_menu.as_ref()?.name;
        self.members
            .iter()
            .find(|member| member.name == name)
            .and_then(|member| member.role)
    }

    /// 是否已被屏蔽（屏蔽名单按基础名存，成员展示名要先去后缀）。
    pub(crate) fn member_menu_blocked(&self) -> bool {
        let Some(menu) = self.member_menu.as_ref() else {
            return false;
        };
        let short = base_name(menu.name);
        self.blocked_users.iter().any(|name| name == short)
    }

    /// 从成员菜单发起私信：复用 start_dm（自动补建会话条目）。
    pub(crate) fn member_send_dm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.member_menu.clone() else {
            return;
        };
        self.member_menu = None;
        self.start_dm(base_name(menu.name), window, cx);
    }

    /// 从成员菜单查看资料卡。
    pub(crate) fn member_open_profile(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.member_menu.clone() else {
            return;
        };
        self.member_menu = None;
        self.toggle_profile(menu.name);
        cx.notify();
    }

    /// 从成员菜单提及：把「@基础名 」追加到输入框并聚焦。
    pub(crate) fn member_mention(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.member_menu.clone() else {
            return;
        };
        let short = base_name(menu.name);
        let current = self.composer.read(cx).value().to_string();
        let next = if current.trim().is_empty() {
            format!("@{short} ")
        } else {
            format!("{current}@{short} ")
        };
        self.composer.update(cx, |input, cx| {
            input.set_value(&next, window, cx);
            input.focus(window, cx);
        });
        self.member_menu = None;
        cx.notify();
    }

    /// 复制成员用户名到剪贴板。
    pub(crate) fn member_copy_name(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.member_menu.clone() else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(format!(
            "@{}",
            base_name(menu.name)
        )));
        self.member_menu = None;
        cx.notify();
    }

    /// 切换成员屏蔽状态（只动屏蔽名单，不改好友列表——成员未必是好友）。
    pub(crate) fn member_toggle_block(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.member_menu.clone() else {
            return;
        };
        let short = base_name(menu.name);
        if let Some(position) = self.blocked_users.iter().position(|name| name == short) {
            self.blocked_users.remove(position);
        } else {
            self.blocked_users.push(short.to_string());
        }
        self.member_menu = None;
        cx.notify();
    }

    // ----------------------------------------------------------------------

    // ------------------------------- 搜索中心 -------------------------------

    /// 打开搜索中心：继承顶栏搜索框的关键词，按当前视图选默认范围，并收起浮层。
    pub(crate) fn open_search_center(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let seed = self.search_query.trim().to_string();
        self.search_center_input
            .update(cx, |input, cx| input.set_value(seed.clone(), window, cx));
        self.search_center_query = seed;
        // 私信视图默认在私信里搜，其余默认搜当前服务器。
        self.search_scope = if self.view_mode == ViewMode::DirectMessage {
            SearchScope::Dm
        } else {
            SearchScope::CurrentServer
        };

        self.show_search_center = true;
        self.show_pins = false;
        self.show_inbox = false;
        self.show_bookmarks = false;
        self.close_thread(); self.close_read_receipts(); self.close_edit_history();
        self.show_status_menu = false;
        self.show_attachment_picker = false;
        self.close_sticker_picker();
        self.emoji_picker_open = false;
        self.emoji_target = None;
        self.profile_target = None;
        self.close_message_menu();
        self.channel_menu = None;
        self.category_menu = None;
        self.member_menu = None;
        self.show_server_menu = false;
        self.show_voice_room = false;
        self.run_search(cx);
        cx.notify();
    }

    /// 关闭搜索中心，回到聊天区（关键词保留，便于再次打开）。
    pub(crate) fn close_search_center(&mut self, cx: &mut Context<Self>) {
        self.show_search_center = false;
        cx.notify();
    }

    /// 打开帮助中心：清空搜索、回到「全部」分类列表。
    pub(crate) fn open_help_center(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.help_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.help_query.clear();
        self.help_category = None;
        self.help_article = None;
        self.show_help_center = true;
        self.show_quick_switcher = false;
        self.show_pins = false;
        self.show_inbox = false;
        self.show_status_menu = false;
        self.profile_target = None;
        self.close_message_menu();
        cx.notify();
    }

    /// 关闭帮助中心（详情页一并复位）。
    pub(crate) fn close_help_center(&mut self, cx: &mut Context<Self>) {
        self.show_help_center = false;
        self.help_article = None;
        cx.notify();
    }

    /// 标题栏 ? 按钮：开着就关，关着就开。
    pub(crate) fn toggle_help_center(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.show_help_center {
            self.close_help_center(cx);
        } else {
            self.open_help_center(window, cx);
        }
    }

    /// 切换帮助分类（None = 全部），并回到列表。
    pub(crate) fn set_help_category(
        &mut self,
        category: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        self.help_category = category;
        self.help_article = None;
        cx.notify();
    }

    /// 打开某篇帮助文档。
    pub(crate) fn open_help_article(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.help_article = Some(id);
        cx.notify();
    }

    /// 从文档详情退回列表。
    pub(crate) fn close_help_article(&mut self, cx: &mut Context<Self>) {
        self.help_article = None;
        cx.notify();
    }

    /// 当前分类 + 关键词过滤后的帮助文档。
    pub(crate) fn help_matches(&self) -> Vec<HelpArticle> {
        let query = self.help_query.trim().to_lowercase();
        self.help_articles
            .iter()
            .copied()
            .filter(|article| self.help_category.is_none_or(|c| article.category == c))
            .filter(|article| article.matches(&query))
            .collect()
    }

    /// 按 id 取一篇帮助文档（详情页渲染用）。
    pub(crate) fn help_article_ref(&self, id: &str) -> Option<HelpArticle> {
        self.help_articles.iter().copied().find(|a| a.id == id)
    }

    /// 某分类下的文档数量（分类导航右侧计数，None 为全部）。
    pub(crate) fn help_category_count(&self, category: Option<&'static str>) -> usize {
        self.help_articles
            .iter()
            .filter(|a| category.is_none_or(|c| a.category == c))
            .count()
    }

    /// 从搜索词里移除一个高级过滤 token（搜索栏「已应用」标签点击）。
    pub(crate) fn remove_search_filter(
        &mut self,
        token: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lowered = token.to_lowercase();
        let next = self
            .search_center_query
            .split_whitespace()
            .filter(|part| part.to_lowercase() != lowered)
            .collect::<Vec<_>>()
            .join(" ");
        self.search_center_query = next.clone();
        self.search_center_input
            .update(cx, |input, cx| input.set_value(&next, window, cx));
        self.run_search(cx);
        cx.notify();
    }

    /// 切换搜索范围并立即重跑。
    pub(crate) fn set_search_scope(&mut self, scope: SearchScope, cx: &mut Context<Self>) {
        if self.search_scope == scope {
            return;
        }
        self.search_scope = scope;
        self.run_search(cx);
        cx.notify();
    }

    /// 按当前关键词、高级过滤条件与范围重算结果；无任何约束时结果直接清空。
    fn search_scope_params(&self) -> (&'static str, Option<String>) {
        match self.search_scope {
            SearchScope::CurrentServer => (
                "server",
                self.remote.servers.get(&self.active_server_name()).cloned(),
            ),
            SearchScope::AllServers => ("all", None),
            SearchScope::Dm => ("dm", None),
            SearchScope::Everything => ("everywhere", None),
        }
    }

    /// 搜索结果分页：用最后一条命中的 message_id 作为 before 游标。
    pub(crate) fn load_more_search(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || !self.search_has_more || self.search_loading_more {
            return;
        }
        let Some(before) = self
            .search_results
            .last()
            .map(|hit| hit.message_id.clone())
            .filter(|id| !id.is_empty())
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let (scope, server_id) = self.search_scope_params();
        let query = self.search_center_query.clone();
        self.search_loading_more = true;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::SearchPageDto>(
                    api::search(&query, scope, server_id.as_deref(), Some(&before), 50),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(page) => {
                        for hit in page.items {
                            if app
                                .search_results
                                .iter()
                                .any(|existing| existing.message_id == hit.message_id)
                            {
                                continue;
                            }
                            app.search_results.push(search_hit_from(app, hit));
                        }
                        app.search_has_more = page.has_more;
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("加载更多失败：{}", error.user_message()));
                    }
                }
                app.search_loading_more = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn run_search(&mut self, cx: &mut Context<Self>) {
        let filters = SearchFilters::parse(&self.search_center_query);
        self.search_filters = filters.clone();
        self.search_results.clear();
        self.search_has_more = false;
        self.search_loading_more = false;
        if filters.is_empty() {
            return;
        }

        if self.is_online()
            && let Some(net) = self.net.clone()
        {
            let (scope, server_id) = self.search_scope_params();
            let query = self.search_center_query.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute_as::<crate::net::dto::SearchPageDto>(
                        api::search(&query, scope, server_id.as_deref(), None, 50),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    match result {
                        Ok(page) => {
                            app.search_results = page
                                .items
                                .into_iter()
                                .map(|hit| search_hit_from(app, hit))
                                .collect();
                            app.search_has_more = page.has_more;
                        }
                        Err(error) => {
                            app.automod_notice = Some(format!("搜索失败：{}", error.user_message()));
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        let want_servers = matches!(
            self.search_scope,
            SearchScope::CurrentServer | SearchScope::AllServers | SearchScope::Everything
        );
        let want_dm = matches!(self.search_scope, SearchScope::Dm | SearchScope::Everything);
        let only_current = self.search_scope == SearchScope::CurrentServer;
        let mut hits: Vec<SearchHit> = Vec::new();

        if want_servers {
            for (index, server) in self.servers.iter().enumerate() {
                if only_current && index != self.active_server {
                    continue;
                }
                for category in &server.categories {
                    for channel in &category.channels {
                        // 语音频道不承载消息，跳过。
                        if channel.kind != ChannelKind::Text {
                            continue;
                        }
                        let key = format!("{}/{}", server.name, channel.name);
                        let Some(messages) = self.messages.get(&key) else {
                            continue;
                        };
                        for message in messages {
                            if !filters.matches_in(message, &channel.name) {
                                continue;
                            }
                            hits.push(SearchHit {
                                message_id: message.id.clone(),
                                server: server.name.clone(),
                                channel: channel.name.clone(),
                                is_dm: false,
                                author: message.author,
                                time: message.time,
                                text: message.text.clone(),
                                color: message.color,
                            });
                        }
                    }
                }
            }
        }

        if want_dm {
            for conversation in &self.dm_conversations {
                let Some(messages) = self.dm_messages.get(conversation.friend) else {
                    continue;
                };
                for message in messages {
                    if filters.in_channel.is_some() || !filters.matches(message) {
                        continue;
                    }
                    hits.push(SearchHit {
                        message_id: message.id.clone(),
                        server: "私信".into(),
                        channel: conversation.friend.to_string(),
                        is_dm: true,
                        author: message.author,
                        time: message.time,
                        text: message.text.clone(),
                        color: message.color,
                    });
                }
            }
        }

        hits.truncate(60);
        self.search_results = hits;
    }

    /// 跳到某条结果：私信走 open_dm，频道先切服务器再切频道；搜索中心随之关闭。
    pub(crate) fn open_search_hit(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(hit) = self.search_results.get(index).cloned() else {
            return;
        };
        self.show_search_center = false;
        if hit.is_dm {
            self.open_dm(hit.channel, window, cx);
        } else if let Some(server_index) = self
            .servers
            .iter()
            .position(|server| server.name == hit.server)
        {
            self.active_server = server_index;
            self.select_channel(hit.channel, window, cx);
        }
        if hit.message_id.is_empty() {
            cx.notify();
            return;
        }
        if let Some(index) = self
            .current_messages()
            .iter()
            .position(|message| message.id == hit.message_id)
        {
            self.reveal_message(index);
            self.automod_notice = Some("已定位到搜索结果".into());
        } else {
            self.pending_jump = Some((self.session_key(), hit.message_id.clone()));
            self.automod_notice = Some("正在定位搜索结果…".into());
            if self.has_more_messages() {
                self.load_older_messages(cx);
            }
        }
        cx.notify();
    }

    // ----------------------------------------------------------------------

    // ------------------------------- 探索页 -------------------------------

    /// 打开探索页：切换到独立整屏页面，保留当前频道选择以便返回。
    pub(crate) fn open_discover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.view_mode = ViewMode::Discover;
        self.show_voice_room = false;
        self.show_search_center = false;
        self.show_help_center = false;
        self.close_thread(); self.close_read_receipts(); self.close_edit_history();
        self.member_menu = None;
        self.discover_category = None;
        self.discover_filter.clear();
        self.discover_servers.clear();
        self.discover_has_more = false;
        self.refresh_discover(true, cx);
        self.refresh_discover_recommended(cx);
        self.discover_search
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.profile_target = None;
        self.close_message_menu();
        self.show_pins = false;
        self.show_inbox = false;
        self.show_status_menu = false;
        self.show_attachment_picker = false;
        self.close_sticker_picker();
        self.emoji_picker_open = false;
        self.emoji_target = None;
        self.channel_menu = None;
        self.category_menu = None;
        self.show_server_menu = false;
        cx.notify();
    }

    /// 关闭探索页，回到频道视图。
    pub(crate) fn close_discover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.view_mode = ViewMode::Server;
        self.reset_session(window, cx);
    }

    /// 切换探索页分类筛选；None 表示「全部」。
    pub(crate) fn set_discover_category(
        &mut self,
        category: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        self.discover_category = category;
        cx.notify();
    }

    /// 拉取探索服务器；reset 从头加载，否则追加下一页。
    pub(crate) fn refresh_discover(&mut self, reset: bool, cx: &mut Context<Self>) {
        if self.discover_loading || !self.is_online() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        let offset = if reset { 0 } else { self.discover_servers.len() };
        self.discover_loading = true;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::DiscoverServerDto>>(
                    api::discover_servers("", "", "members", offset, 20),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.discover_loading = false;
                if let Ok(rows) = result {
                    let more = rows.len() == 20;
                    let mapped: Vec<_> = rows
                        .iter()
                        .map(crate::net::hydrate::discover_server_from)
                        .collect();
                    if reset {
                        app.discover_servers = mapped;
                    } else {
                        app.discover_servers.extend(mapped);
                    }
                    app.discover_has_more = more;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn set_server_preview_channel(
        &mut self,
        channel_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::set_server_preview_channel(&server_id, channel_id.as_deref()),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.server_review_notice = Some(match result {
                    Ok(_) => "试读频道已更新".into(),
                    Err(error) => format!("设置失败：{}", error.user_message()),
                });
                let target = channel_id.clone();
                app.preview_channel_by_server.insert(server_name.clone(), target);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn open_discover_detail(
        &mut self,
        server_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::DiscoverServerDetailDto>(
                    api::discover_server_detail(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(dto) => {
                        app.discover_detail = Some(crate::data::DiscoverDetail {
                            id: dto.id,
                            name: dto.name,
                            color: dto.icon_color,
                            description: dto.description,
                            category: dto.category,
                            tags: dto.tags,
                            members: dto.member_count as usize,
                            owner_name: dto.owner_name,
                            joined: dto.joined,
                            categories: dto
                                .categories
                                .into_iter()
                                .map(|category| {
                                    (
                                        category.name,
                                        category
                                            .channels
                                            .into_iter()
                                            .map(|channel| (channel.name, channel.kind))
                                            .collect(),
                                    )
                                })
                                .collect(),
                            uncategorized: dto
                                .uncategorized
                                .into_iter()
                                .map(|channel| (channel.name, channel.kind))
                                .collect(),
                            welcome_headline: dto
                                .welcome
                                .as_ref()
                                .map(|w| w.headline.clone())
                                .unwrap_or_default(),
                            welcome_description: dto
                                .welcome
                                .as_ref()
                                .map(|w| w.description.clone())
                                .unwrap_or_default(),
                            rules: dto
                                .welcome
                                .map(|w| {
                                    w.rules
                                        .into_iter()
                                        .map(|rule| (rule.title, rule.body))
                                        .collect()
                                })
                                .unwrap_or_default(),
                            preview_channel: dto
                                .preview_channel
                                .map(|channel| (channel.id, channel.name)),
                            preview_messages: dto
                                .preview_messages
                                .into_iter()
                                .map(|message| crate::data::DiscoverPreviewMessage {
                                    author: message.author.name,
                                    color: message.author.color,
                                    content: message.content,
                                    created_at: message.created_at,
                                })
                                .collect(),
                            preview_members: dto
                                .members
                                .into_iter()
                                .map(|member| crate::data::DiscoverMember {
                                    name: member.name,
                                    color: member.color,
                                    bot: member.bot,
                                })
                                .collect(),
                        });
                    }
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("加载服务器详情失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn close_discover_detail(&mut self, cx: &mut Context<Self>) {
        self.discover_detail = None;
        cx.notify();
    }

    pub(crate) fn refresh_discover_recommended(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::DiscoverServerDto>>(
                    api::discover_recommended(6),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = result {
                    app.discover_recommended = rows
                        .iter()
                        .map(crate::net::hydrate::discover_server_from)
                        .collect();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn join_recommended_server(
        &mut self,
        server_id: String,
        server_name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(existing) = self.servers.iter().position(|server| server.name == server_name) {
            self.select_server(existing, window, cx);
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.pending_server_id = Some(server_id.clone());
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::join_discover_server(&server_id), true)
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(_) => {
                    app.refresh_structure(cx);
                    app.refresh_discover(true, cx);
                    app.refresh_discover_recommended(cx);
                    app.open_welcome(server_name.clone(), cx);
                }
                Err(error) => {
                    app.automod_notice = Some(format!("加入失败：{}", error.user_message()));
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn load_more_discover(&mut self, cx: &mut Context<Self>) {
        self.refresh_discover(false, cx);
    }

    /// 加入探索服务器：在线走服务端加入，离线回退本地演示。
    pub(crate) fn join_discover_server(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self.discover_servers.get(index).cloned() else {
            return;
        };
        if let Some(existing) = self.servers.iter().position(|server| server.name == entry.name) {
            self.select_server(existing, window, cx);
            return;
        }
        if entry.id.is_empty() {
            let mut server = Server::new(entry.name.clone(), entry.color);
            server.description = entry.description.clone();
            self.servers.push(server);
            let position = self.servers.len() - 1;
            if let Some(target) = self.discover_servers.get_mut(index) {
                target.joined = true;
            }
            self.select_server(position, window, cx);
            self.open_welcome(entry.name.clone(), cx);
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        let server_id = entry.id.clone();
        let server_name = entry.name.clone();
        self.pending_server_id = Some(server_id.clone());
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::join_discover_server(&server_id), true)
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(_) => {
                    app.refresh_structure(cx);
                    app.open_welcome(server_name.clone(), cx);
                }
                Err(error) => {
                    if error.status == Some(403) && error.message.contains("封禁") {
                        app.show_appeal = true;
                        app.appeal_server_id = server_id.clone();
                        app.appeal_server_name = server_name.clone();
                        app.appeal_notice = None;
                    }
                    app.automod_notice = Some(format!("加入失败：{}", error.user_message()));
                }
            });
            let _ = this.update(cx, |app, cx| {
                if let Some(entry) =
                    app.discover_servers.iter_mut().find(|item| item.id == server_id)
                {
                    entry.joined = true;
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn close_appeal(&mut self, cx: &mut Context<Self>) {
        self.show_appeal = false;
        self.appeal_notice = None;
        cx.notify();
    }

    pub(crate) fn submit_appeal(&mut self, cx: &mut Context<Self>) {
        let reason = self.appeal_reason_input.read(cx).value().trim().to_string();
        if reason.chars().count() < 10 {
            self.appeal_notice = Some("请至少填写 10 个字符说明情况".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        let server_id = self.appeal_server_id.clone();
        self.appeal_notice = Some("正在提交申诉…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::create_appeal(&server_id, &reason), true).await;
            let _ = this.update(cx, |app, cx| {
                app.appeal_notice = Some(match result {
                    Ok(_) => "申诉已提交，请等待管理员处理".into(),
                    Err(error) => format!("提交失败：{}", error.user_message()),
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_server_appeals(&mut self, cx: &mut Context<Self>) {
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            self.server_appeals_notice = Some("服务器尚未同步".into());
            cx.notify();
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::AppealListDto>(
                    api::server_appeals(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(list) => {
                        app.server_appeals = list.items;
                        app.server_appeals_notice = None;
                    }
                    Err(error) => {
                        app.server_appeals_notice =
                            Some(format!("加载申诉失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn review_server_appeal(
        &mut self,
        appeal_id: String,
        status: String,
        cx: &mut Context<Self>,
    ) {
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let approved = status == "approved";
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::review_appeal(&server_id, &appeal_id, &status, ""), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.server_appeals_notice = Some(match result {
                    Ok(_) if approved => "申诉已通过，封禁已解除".into(),
                    Ok(_) => "申诉已拒绝".into(),
                    Err(error) => format!("处理失败：{}", error.user_message()),
                });
                app.refresh_server_appeals(cx);
                cx.notify();
            });
        })
        .detach();
    }

    // -----------------------------------------------------------------------

    // ---------------------------- 服务器设置页 ----------------------------

    /// 打开服务器设置页：预填当前服务器名称与简介，并收起所有浮层。
    pub(crate) fn open_server_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let server = &self.servers[self.active_server];
        let name = server.name.clone();
        let description = server.description.clone();
        self.server_name_edit
            .update(cx, |input, cx| input.set_value(name, window, cx));
        self.server_desc_edit
            .update(cx, |input, cx| input.set_value(description, window, cx));

        self.show_server_settings = true;
        self.show_voice_room = false;
        self.show_search_center = false;
        self.show_help_center = false;
        self.close_thread(); self.close_read_receipts(); self.close_edit_history();
        self.member_menu = None;
        self.server_settings_section = ServerSettingsSection::Overview;
        self.boost_notice = None;
        self.invite_copied_code = None;
        self.show_settings = false;
        self.show_server_menu = false;
        self.channel_menu = None;
        self.category_menu = None;
        self.member_menu = None;
        self.profile_target = None;
        self.close_message_menu();
        self.show_pins = false;
        self.show_inbox = false;
        self.show_status_menu = false;
        self.show_attachment_picker = false;
        self.close_sticker_picker();
        self.emoji_picker_open = false;
        self.emoji_target = None;
        self.show_invite = false;
        self.close_topic_editor();
        cx.notify();
    }

    /// 关闭服务器设置页，回到主界面。
    pub(crate) fn close_server_settings(&mut self, cx: &mut Context<Self>) {
        self.show_server_settings = false;
        self.invite_copied_code = None;
        self.show_member_nick = false;
        self.member_nick_target.clear();
        cx.notify();
    }

    /// 切换服务器设置分类。
    pub(crate) fn select_server_settings_section(
        &mut self,
        section: ServerSettingsSection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.server_settings_section = section;
        self.invite_copied_code = None;
        self.role_notice = None;
        self.permission_notice = None;
        self.automod_notice = None;
        self.boost_notice = None;
        // 进角色页/权限页时默认选中第一个角色，右侧详情不至于空白。
        if (section == ServerSettingsSection::Roles || section == ServerSettingsSection::Permissions)
            && self.selected_role.is_none()
            && let Some(first) = self.roles.first().map(|role| role.name.clone())
        {
            self.select_role(first, window, cx);
        }
        self.commands_notice = None;
        self.integrations_notice = None;
        self.support_notice = None;
        self.soundboard_notice = None;
        if section == ServerSettingsSection::AutoMod {
            self.refresh_automod_admin(cx);
        }
        if section == ServerSettingsSection::Audit {
            self.refresh_permission_changes(cx);
        }
        if section == ServerSettingsSection::Permissions {
            self.refresh_permission_templates(cx);
        }
        if section == ServerSettingsSection::Soundboard {
            self.refresh_soundboard(cx);
        }
        if section == ServerSettingsSection::Invites {
            self.refresh_invite_analytics(cx);
        }
        if section == ServerSettingsSection::Commands {
            self.refresh_server_commands(cx);
        }
        if section == ServerSettingsSection::Integrations {
            self.refresh_integrations(cx);
            self.refresh_bot_apps(cx);
        }
        if section == ServerSettingsSection::EventSubs {
            self.refresh_event_subscriptions(cx);
        }
        if section == ServerSettingsSection::Emoji {
            self.refresh_server_emojis(cx);
        }
        if section == ServerSettingsSection::Reports {
            self.refresh_server_reports(cx);
        }
        if section == ServerSettingsSection::Appeals {
            self.refresh_server_appeals(cx);
        }
        if section == ServerSettingsSection::Retention {
            self.refresh_retention(cx);
        }
        // 进自动审核页时默认选中第一条规则。
        if section == ServerSettingsSection::AutoMod
            && self.selected_automod.is_none()
            && let Some(first) = self.automod_rules.first().map(|rule| rule.name.clone())
        {
            self.selected_automod = Some(first);
        }
        cx.notify();
    }

    /// 重新拉取当前服务器的斜杠命令（进入设置页/增删后调用）。
    pub(crate) fn refresh_server_commands(&mut self, cx: &mut Context<Self>) {
        let server = self.active_server_name();
        self.commands_by_server.remove(&server);
        self.ensure_commands(cx);
        cx.notify();
    }

    /// 切换命令用量统计范围：清缓存并按天数重新拉取。
    pub(crate) fn set_command_usage_range(
        &mut self,
        range: CommandUsageRange,
        cx: &mut Context<Self>,
    ) {
        if self.command_usage_range == range {
            return;
        }
        self.command_usage_range = range;
        self.refresh_server_commands(cx);
    }

    /// 拉取当前服务器自定义表情并为缺失的图片做解码缓存。
    pub(crate) fn refresh_server_emojis(&mut self, cx: &mut Context<Self>) {
        if self.view_mode != ViewMode::Server {
            return;
        }
        let server = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::ServerEmojiDto>>(
                    api::server_emojis(&server_id),
                    true,
                )
                .await;
            let Ok(rows) = result else {
                return;
            };
            let urls: Vec<String> = rows
                .iter()
                .map(|emoji| emoji.url.clone())
                .filter(|url| !url.is_empty())
                .collect();
            let _ = this.update(cx, |app, cx| {
                app.server_emoji_cache.insert(server.clone(), rows);
                cx.notify();
            });
            for url in urls {
                let fetch_url = url.clone();
                let bytes = cx
                    .background_executor()
                    .spawn(async move {
                        use std::io::Read;
                        let response = ureq::get(&fetch_url).call().ok()?;
                        let mut data = Vec::new();
                        response.into_reader().read_to_end(&mut data).ok()?;
                        Some(data)
                    })
                    .await;
                if let Some(bytes) = bytes
                    && let Some(render) = decode_emoji_render(&bytes)
                {
                    let _ = this.update(cx, |app, cx| {
                        app.emoji_images.insert(url, render);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
        cx.notify();
    }

    /// 拉取贴纸 / GIF 目录并预解码全部图片；离线或已加载时跳过。
    pub(crate) fn refresh_catalog(&mut self, cx: &mut Context<Self>) {
        if self.catalog_loaded {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.catalog_loaded = true;
        cx.spawn(async move |this, cx| {
            let packs = net
                .execute_as::<Vec<crate::net::dto::StickerPackDto>>(api::sticker_catalog(), true)
                .await;
            let gifs = net
                .execute_as::<Vec<crate::net::dto::GifDto>>(api::gif_catalog(), true)
                .await;
            let (Ok(packs), Ok(gifs)) = (packs, gifs) else {
                return;
            };
            let mut stickers = Vec::new();
            let mut pack_names: Vec<&'static str> = Vec::new();
            let mut urls = Vec::new();
            for pack in packs {
                let pack_name = crate::data::persist::leak(pack.name);
                if !pack_names.contains(&pack_name) {
                    pack_names.push(pack_name);
                }
                for sticker in pack.stickers {
                    if !sticker.url.is_empty() {
                        urls.push(sticker.url.clone());
                    }
                    stickers.push(
                        crate::data::Sticker::new(
                            crate::data::persist::leak(sticker.emoji),
                            crate::data::persist::leak(sticker.name),
                            pack_name,
                        )
                        .with_asset(sticker.id, sticker.url),
                    );
                }
            }
            let mut gif_items = Vec::new();
            let mut categories: Vec<&'static str> = Vec::new();
            for gif in gifs {
                let category = crate::data::persist::leak(gif.category);
                if !categories.contains(&category) {
                    categories.push(category);
                }
                if !gif.url.is_empty() {
                    urls.push(gif.url.clone());
                }
                gif_items.push(
                    crate::data::Gif::new(
                        crate::data::persist::leak(gif.title),
                        crate::data::persist::leak(gif.emoji),
                        gif.color,
                        category,
                        crate::data::persist::leak(gif.tags.join(" ")),
                    )
                    .with_asset(gif.id, gif.url),
                );
            }
            if stickers.is_empty() || gif_items.is_empty() {
                return;
            }
            let first_pack = pack_names.first().copied().unwrap_or("日常");
            let first_category = categories.first().copied().unwrap_or("热门");
            let _ = this.update(cx, |app, cx| {
                app.stickers = stickers;
                app.sticker_packs = pack_names;
                if !app.sticker_packs.contains(&app.sticker_pack) {
                    app.sticker_pack = first_pack;
                }
                app.gifs = gif_items;
                app.gif_categories = categories;
                if !app.gif_categories.contains(&app.gif_category) {
                    app.gif_category = first_category;
                }
                cx.notify();
            });
            for url in urls {
                let fetch_url = url.clone();
                let bytes = cx
                    .background_executor()
                    .spawn(async move {
                        use std::io::Read;
                        let response = ureq::get(&fetch_url).call().ok()?;
                        let mut data = Vec::new();
                        response.into_reader().read_to_end(&mut data).ok()?;
                        Some(data)
                    })
                    .await;
                if let Some(bytes) = bytes
                    && let Some(render) = decode_image_render(&bytes)
                {
                    let _ = this.update(cx, |app, cx| {
                        app.emoji_images.insert(url, render);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
        cx.notify();
    }

    /// 选择本地图片并上传为服务器自定义表情（名字取文件名）。
    pub(crate) fn upload_server_emoji(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("图片", &["png", "jpg", "jpeg", "gif", "webp"])
            .pick_file()
        else {
            return;
        };
        let name: String = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("emoji")
            .to_lowercase()
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    ch
                } else {
                    '_'
                }
            })
            .collect();
        let name = name.trim_matches('_').to_string();
        if name.len() < 2 {
            self.emoji_notice = Some("文件名至少需要 2 个字母/数字".into());
            cx.notify();
            return;
        }
        let Some(server_id) = self.remote.servers.get(&self.active_server_name()).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            self.emoji_notice = Some("离线模式无法上传自定义表情".into());
            cx.notify();
            return;
        };
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("emoji.png")
            .to_string();
        let mime = mime_for_path(&path).to_string();
        self.emoji_notice = Some("正在上传表情…".into());
        cx.spawn(async move |this, cx| {
            let result = net.upload_attachment(path, filename, mime).await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(file_id) => {
                        let request = api::create_server_emoji(&server_id, &name, &file_id);
                        let net = app.net.clone();
                        if let Some(net) = net {
                            cx.spawn(async move |this, cx| {
                                let created = net.execute(request, true).await;
                                let _ = this.update(cx, |app, cx| {
                                    app.emoji_notice = Some(match created {
                                        Ok(_) => "表情已上传".into(),
                                        Err(error) => format!("上传失败：{}", error.user_message()),
                                    });
                                    app.refresh_server_emojis(cx);
                                    cx.notify();
                                });
                            })
                            .detach();
                        }
                    }
                    Err(error) => {
                        app.emoji_notice = Some(format!("上传失败：{}", error.user_message()));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn delete_server_emoji(
        &mut self,
        emoji_id: String,
        cx: &mut Context<Self>,
    ) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::delete_server_emoji(&server_id, &emoji_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.emoji_notice = Some(match result {
                    Ok(_) => "表情已删除".into(),
                    Err(error) => format!("删除失败：{}", error.user_message()),
                });
                app.refresh_server_emojis(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn active_server_emojis(&self) -> &[crate::net::dto::ServerEmojiDto] {
        self.server_emoji_cache
            .get(&self.active_server_name())
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// 取缓存的图片；未缓存时在后台下载并解码，下一帧可用。
    pub(crate) fn ensure_image(
        &self,
        url: &str,
        cx: &mut Context<Self>,
    ) -> Option<std::sync::Arc<gpui_kit::RenderImage>> {
        if url.is_empty() {
            return None;
        }
        if let Some(render) = self.emoji_images.get(url) {
            return Some(render.clone());
        }
        {
            let mut loading = self.image_loading.borrow_mut();
            if !loading.insert(url.to_string()) {
                return None;
            }
        }
        let fetch_url = url.to_string();
        let cache_key = url.to_string();
        cx.spawn(async move |this, cx| {
            let target = fetch_url.clone();
            let bytes = cx
                .background_executor()
                .spawn(async move {
                    use std::io::Read;
                    let response = ureq::get(&target).call().ok()?;
                    let mut data = Vec::new();
                    response.into_reader().read_to_end(&mut data).ok()?;
                    Some(data)
                })
                .await;
            let render = bytes.and_then(|bytes| decode_image_render(&bytes));
            let _ = this.update(cx, |app, cx| {
                app.image_loading.borrow_mut().remove(&cache_key);
                if let Some(render) = render {
                    app.emoji_images.insert(cache_key, render);
                }
                cx.notify();
            });
        })
        .detach();
        None
    }

    /// 已加载图片的服务器自定义表情（`name` 不含冒号）。
    pub(crate) fn custom_emoji_image(        &self,
        name: &str,
    ) -> Option<std::sync::Arc<gpui_kit::RenderImage>> {
        let rows = self.server_emoji_cache.get(&self.active_server_name())?;
        let emoji = rows.iter().find(|emoji| emoji.name == name)?;
        self.emoji_images.get(&emoji.url).cloned()
    }

    /// 创建自定义斜杠命令。
    pub(crate) fn create_server_command(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .command_name_edit
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let response = self.command_response_edit.read(cx).value().trim().to_string();
        if name.is_empty() || response.is_empty() {
            self.commands_notice = Some("命令名和回复模板都要填写".into());
            cx.notify();
            return;
        }
        if !valid_command_name(&name) {
            self.commands_notice = Some("命令名只能包含小写字母、数字与连字符".into());
            cx.notify();
            return;
        }
        let (Some(server_id), Some(net)) = (
            self.remote
                .servers
                .get(&self.active_server_name())
                .cloned(),
            self.net.clone(),
        ) else {
            self.commands_notice = Some("当前离线，无法创建命令".into());
            cx.notify();
            return;
        };
        let display = name.clone();
        self.command_name_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        self.command_response_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::create_server_command(&server_id, &name, &response), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.commands_notice = Some(format!("已创建 /{display}"));
                        app.refresh_server_commands(cx);
                    }
                    Err(error) => {
                        app.commands_notice =
                            Some(format!("创建失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 删除自定义命令。
    pub(crate) fn delete_server_command(&mut self, command_id: String, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote
                .servers
                .get(&self.active_server_name())
                .cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::delete_server_command(&server_id, &command_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.commands_notice = Some("命令已删除".into());
                        app.refresh_server_commands(cx);
                    }
                    Err(error) => {
                        app.commands_notice =
                            Some(format!("删除失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 拉取机器人 / Webhook 列表（进入页面与增删后调用）。
    pub(crate) fn refresh_event_subscriptions(&mut self, cx: &mut Context<Self>) {
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::EventSubscriptionListDto>(
                    api::event_subscriptions(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(list) => {
                        app.event_subscriptions = list.items;
                        app.eventsub_notice = None;
                    }
                    Err(error) => {
                        app.eventsub_notice =
                            Some(format!("加载订阅失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn create_event_subscription(&mut self, cx: &mut Context<Self>) {
        let url = self.eventsub_url_input.read(cx).value().trim().to_string();
        let secret = self.eventsub_secret_input.read(cx).value().trim().to_string();
        if !url.starts_with("http://") && !url.starts_with("https://") {
            self.eventsub_notice = Some("URL 必须是 http/https".into());
            cx.notify();
            return;
        }
        if secret.chars().count() < 16 {
            self.eventsub_notice = Some("密钥至少 16 位".into());
            cx.notify();
            return;
        }
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::create_event_subscription(&server_id, &url, &secret), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.eventsub_notice = Some(match result {
                    Ok(_) => "事件订阅已创建".into(),
                    Err(error) => format!("创建失败：{}", error.user_message()),
                });
                app.refresh_event_subscriptions(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_event_subscription(
        &mut self,
        subscription_id: String,
        cx: &mut Context<Self>,
    ) {
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::delete_event_subscription(&server_id, &subscription_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.eventsub_notice = Some(match result {
                    Ok(_) => "事件订阅已删除".into(),
                    Err(error) => format!("删除失败：{}", error.user_message()),
                });
                app.refresh_event_subscriptions(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_dev_app_category(&mut self, category: &str, cx: &mut Context<Self>) {
        self.dev_app_category = category.to_string();
        cx.notify();
    }

    pub(crate) fn toggle_dev_app_permission(
        &mut self,
        permission: &str,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self
            .dev_app_permissions
            .iter()
            .position(|item| item == permission)
        {
            self.dev_app_permissions.remove(index);
        } else {
            self.dev_app_permissions.push(permission.to_string());
        }
        cx.notify();
    }

    pub(crate) fn set_bot_app_category(&mut self, category: &str, cx: &mut Context<Self>) {
        self.bot_app_category = category.to_string();
        cx.notify();
    }

    pub(crate) fn submit_server_discovery(&mut self, cx: &mut Context<Self>) {
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::submit_server_discovery(&server_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.discovery_by_server
                            .insert(server_name.clone(), ("pending".into(), String::new()));
                        app.server_review_notice = Some("已提交发现页审核".into());
                    }
                    Err(error) => {
                        app.server_review_notice =
                            Some(format!("提交失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn withdraw_server_discovery(&mut self, cx: &mut Context<Self>) {
        let server_name = self.active_server_name();
        let Some(server_id) = self.remote.servers.get(&server_name).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::withdraw_server_discovery(&server_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.discovery_by_server
                            .insert(server_name.clone(), ("draft".into(), String::new()));
                        app.server_review_notice = Some("已撤回发现页上架".into());
                    }
                    Err(error) => {
                        app.server_review_notice =
                            Some(format!("撤回失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_ops_overview(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        let days = self.ops_days;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::AdminOverviewDto>(
                    api::admin_overview(days),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(data) => {
                        app.ops_overview = Some(data);
                        app.ops_notice = None;
                    }
                    Err(error) => {
                        app.ops_notice =
                            Some(format!("加载运营数据失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_ops_days(&mut self, days: u32, cx: &mut Context<Self>) {
        self.ops_days = days;
        self.refresh_ops_overview(cx);
        cx.notify();
    }

    pub(crate) fn refresh_server_reviews(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::ServerReviewDto>>(
                    api::server_review_queue("pending"),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(rows) => {
                        app.server_review_queue = rows;
                        app.server_review_notice = None;
                    }
                    Err(error) => {
                        app.server_review_notice =
                            Some(format!("加载服务器审核队列失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn review_server_discovery(
        &mut self,
        server_id: String,
        approve: bool,
        cx: &mut Context<Self>,
    ) {
        let note = self.server_review_note.read(cx).value().trim().to_string();
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let decision = if approve { "approve" } else { "reject" };
            let result = net
                .execute(
                    api::review_server_discovery(&server_id, decision, &note),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.server_review_notice = Some(match result {
                    Ok(_) if approve => "服务器已上架发现页".into(),
                    Ok(_) => "服务器审核已拒绝".into(),
                    Err(error) => format!("审核失败：{}", error.user_message()),
                });
                app.refresh_server_reviews(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_developer_apps(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::BotAppDto>>(api::my_bot_apps(), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(rows) => {
                        app.developer_apps = rows;
                        app.dev_app_notice = None;
                    }
                    Err(error) => {
                        app.dev_app_notice =
                            Some(format!("加载应用失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn load_developer_analytics(
        &mut self,
        app_id: String,
        cx: &mut Context<Self>,
    ) {
        self.dev_analytics_app = Some(app_id);
        self.dev_analytics = None;
        self.dev_analytics_notice = None;
        self.refresh_developer_analytics(cx);
    }

    pub(crate) fn set_developer_analytics_days(
        &mut self,
        days: u32,
        cx: &mut Context<Self>,
    ) {
        self.dev_analytics_days = days;
        if self.dev_analytics_app.is_some() {
            self.refresh_developer_analytics(cx);
        }
        cx.notify();
    }

    pub(crate) fn refresh_developer_analytics(&mut self, cx: &mut Context<Self>) {
        let Some(app_id) = self.dev_analytics_app.clone() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let days = self.dev_analytics_days;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::BotAppAnalyticsDto>(
                    api::bot_app_analytics(&app_id, days),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(data) => {
                        app.dev_analytics = Some(data);
                        app.dev_analytics_notice = None;
                    }
                    Err(error) => {
                        app.dev_analytics_notice =
                            Some(format!("加载分析失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn create_developer_app(&mut self, cx: &mut Context<Self>) {
        let name = self.dev_app_name_input.read(cx).value().trim().to_string();
        let description = self
            .dev_app_description_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let website = self
            .dev_app_website_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let category = self.dev_app_category.clone();
        let permissions = self.dev_app_permissions.clone();
        if name.chars().count() < 2 {
            self.dev_app_notice = Some("应用名称至少 2 个字符".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<serde_json::Value>(
                    api::create_bot_app(
                        &name,
                        &description,
                        &category,
                        &website,
                        &permissions,
                    ),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(value) => {
                        let app_name = value["name"].as_str().unwrap_or(&name).to_string();
                        let secret = value["client_secret"].as_str().unwrap_or("").to_string();
                        app.dev_app_secret = Some((app_name, secret));
                        app.dev_app_notice = Some("应用已创建；client_secret 只显示一次".into());
                        app.refresh_developer_apps(cx);
                    }
                    Err(error) => {
                        app.dev_app_notice =
                            Some(format!("创建失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn submit_developer_app(
        &mut self,
        app_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::submit_bot_app(&app_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.dev_app_notice = Some(match result {
                    Ok(_) => "已提交审核".into(),
                    Err(error) => format!("提交失败：{}", error.user_message()),
                });
                app.refresh_developer_apps(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn withdraw_developer_app(
        &mut self,
        app_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::withdraw_bot_app(&app_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.dev_app_notice = Some(match result {
                    Ok(_) => "已下架".into(),
                    Err(error) => format!("下架失败：{}", error.user_message()),
                });
                app.refresh_developer_apps(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_app_reviews(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::BotAppDto>>(
                    api::admin_bot_apps("pending"),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(rows) => {
                        app.app_review_queue = rows;
                        app.app_review_notice = None;
                    }
                    Err(error) => {
                        app.app_review_notice =
                            Some(format!("加载审核队列失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn review_developer_app(
        &mut self,
        app_id: String,
        approve: bool,
        cx: &mut Context<Self>,
    ) {
        let note = self
            .app_review_note
            .read(cx)
            .value()
            .trim()
            .to_string();
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let decision = if approve { "approve" } else { "reject" };
            let result = net
                .execute(api::review_bot_app(&app_id, decision, &note), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.app_review_notice = Some(match result {
                    Ok(_) if approve => "已通过并上架".into(),
                    Ok(_) => "已拒绝".into(),
                    Err(error) => format!("审核失败：{}", error.user_message()),
                });
                app.refresh_app_reviews(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn rate_bot_app(
        &mut self,
        app_id: String,
        rating: u32,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::rate_bot_app(&app_id, rating), true).await;
            let _ = this.update(cx, |app, cx| {
                app.integrations_notice = Some(match result {
                    Ok(_) => format!("已提交 {rating} 星评价"),
                    Err(error) => format!("评分失败：{}", error.user_message()),
                });
                app.refresh_bot_apps(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_bot_apps(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::BotAppDto>>(api::bot_apps(), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = result {
                    app.bot_apps = rows;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn install_bot_app(&mut self, app_id: String, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        let key = format!("{server_id}/{app_id}");
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::install_bot_app(&app_id, &server_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.installed_bot_apps.insert(key.clone());
                        app.integrations_notice = Some("应用已安装".into());
                        app.refresh_integrations(cx);
                    }
                    Err(error) => {
                        app.integrations_notice =
                            Some(format!("安装失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_integrations(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        if self.webhook_channel.is_none() {
            self.webhook_channel = self
                .servers
                .get(self.active_server)
                .map(|server| {
                    server
                        .categories
                        .iter()
                        .flat_map(|category| category.channels.iter())
                        .find(|channel| channel.kind == ChannelKind::Text)
                        .map(|channel| channel.name.clone())
                })
                .flatten();
        }
        let server = self.active_server_name();
        cx.spawn(async move |this, cx| {
            let bots = net
                .execute_as::<Vec<crate::net::dto::BotDto>>(api::server_bots(&server_id), true)
                .await;
            let webhooks = net
                .execute_as::<Vec<crate::net::dto::WebhookDto>>(
                    api::server_webhooks(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = bots {
                    app.bots_by_server.insert(server.clone(), rows);
                }
                if let Ok(rows) = webhooks {
                    app.webhooks_by_server.insert(server, rows);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_webhook_channel(&mut self, channel: String, cx: &mut Context<Self>) {
        self.webhook_channel = Some(channel);
        cx.notify();
    }

    /// 创建机器人：token 只在创建时返回一次。
    pub(crate) fn create_bot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.bot_name_edit.read(cx).value().trim().to_string();
        if name.len() < 2 {
            self.integrations_notice = Some("机器人名称至少 2 个字符".into());
            cx.notify();
            return;
        }
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            self.integrations_notice = Some("当前离线，无法创建机器人".into());
            cx.notify();
            return;
        };
        self.bot_name_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::BotCreatedDto>(
                    api::create_bot(&server_id, &name),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(bot) => {
                        app.bot_secret = Some((bot.name.clone(), bot.token.clone()));
                        app.integrations_notice =
                            Some(format!("已创建机器人 {}#{}，token 只显示一次", bot.name, bot.tag));
                        app.refresh_integrations(cx);
                    }
                    Err(error) => {
                        app.integrations_notice =
                            Some(format!("创建机器人失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn revoke_bot(&mut self, bot_id: String, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::revoke_bot(&server_id, &bot_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.integrations_notice = Some(match result {
                    Ok(_) => "机器人已撤销".into(),
                    Err(error) => format!("撤销失败：{}", error.user_message()),
                });
                app.refresh_integrations(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn create_webhook(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .webhook_name_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        let Some(channel_name) = self.webhook_channel.clone() else {
            self.integrations_notice = Some("请选择要投递的频道".into());
            cx.notify();
            return;
        };
        if name.is_empty() {
            self.integrations_notice = Some("请填写 Webhook 名称".into());
            cx.notify();
            return;
        }
        let Some(channel_id) = self
            .remote
            .channels
            .get(&format!("{}/{}", self.active_server_name(), channel_name))
            .cloned()
        else {
            self.integrations_notice = Some("找不到目标频道".into());
            cx.notify();
            return;
        };
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        self.webhook_name_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::WebhookCreatedDto>(
                    api::create_webhook(&server_id, &name, &channel_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(hook) => {
                        app.webhook_secret = Some((hook.name.clone(), hook.url.clone()));
                        app.integrations_notice =
                            Some(format!("已创建 Webhook「{}」，URL 只显示一次", hook.name));
                        app.refresh_integrations(cx);
                    }
                    Err(error) => {
                        app.integrations_notice =
                            Some(format!("创建 Webhook 失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 管理页「测试」：让 Webhook 向绑定频道发一条示例消息，并刷新统计。
    pub(crate) fn test_webhook(&mut self, webhook_id: String, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            self.integrations_notice = Some("离线模式无法测试 Webhook".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::test_webhook(&server_id, &webhook_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.integrations_notice = Some(match result {
                    Ok(_) => "测试消息已发送，稍后刷新统计".into(),
                    Err(error) => format!("测试失败：{}", error.user_message()),
                });
                app.refresh_integrations(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn revoke_webhook(&mut self, webhook_id: String, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::revoke_webhook(&server_id, &webhook_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.integrations_notice = Some(match result {
                    Ok(_) => "Webhook 已撤销".into(),
                    Err(error) => format!("撤销失败：{}", error.user_message()),
                });
                app.refresh_integrations(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 拉取会话列表、2FA 状态与最近安全审计。
    pub(crate) fn refresh_security(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let sessions = net
                .execute_as::<Vec<crate::net::dto::SessionInfoDto>>(api::sessions(), true)
                .await;
            let me = net
                .execute_as::<crate::net::dto::UserDto>(api::me(), true)
                .await;
            let audit = net
                .execute_as::<Vec<crate::net::dto::SecurityAuditDto>>(api::security_audit(), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = sessions {
                    app.security_sessions = rows;
                }
                if let Ok(me) = me {
                    app.twofa_enabled = me.totp_enabled;
                }
                if let Ok(rows) = audit {
                    app.security_audit = rows;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn revoke_security_session(&mut self, session_id: String, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::revoke_session(&session_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.security_notice = Some(match result {
                    Ok(_) => "会话已撤销".into(),
                    Err(error) => format!("撤销失败：{}", error.user_message()),
                });
                app.refresh_security(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn logout_everywhere(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::logout_all(), true).await;
            let _ = this.update(cx, |app, cx| {
                app.security_notice = Some(match result {
                    Ok(_) => "已退出全部设备，请重新登录".into(),
                    Err(error) => format!("退出失败：{}", error.user_message()),
                });
                app.logout(cx);
            });
        })
        .detach();
    }

    pub(crate) fn change_account_password(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = self.old_password_edit.read(cx).value().to_string();
        let new = self.new_password_edit.read(cx).value().to_string();
        if old.is_empty() || new.len() < 8 {
            self.security_notice = Some("请填写当前密码，新密码至少 8 位".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.old_password_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        self.new_password_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::change_password(&old, &new), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.security_notice = Some(match result {
                    Ok(_) => "密码已修改，其他设备会话已撤销".into(),
                    Err(error) => format!("修改失败：{}", error.user_message()),
                });
                app.refresh_security(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn start_two_factor(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::TwoFactorSetupDto>(api::two_factor_setup(), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(setup) => {
                        app.twofa_secret = Some((setup.secret, setup.otpauth_url));
                        app.security_notice = Some("请用验证器扫描/录入密钥后输入验证码启用".into());
                    }
                    Err(error) => {
                        app.security_notice =
                            Some(format!("初始化 2FA 失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn enable_two_factor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = self.twofa_code_edit.read(cx).value().trim().to_string();
        if code.is_empty() {
            self.security_notice = Some("请输入验证器中的 6 位验证码".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.twofa_code_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::TwoFactorEnabledDto>(
                    api::two_factor_enable(&code),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(enabled) => {
                        app.twofa_enabled = true;
                        app.twofa_secret = None;
                        app.recovery_codes = enabled.recovery_codes;
                        app.security_notice =
                            Some("双因素认证已启用，恢复码只显示一次".into());
                    }
                    Err(error) => {
                        app.security_notice =
                            Some(format!("启用失败：{}", error.user_message()));
                    }
                }
                app.refresh_security(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn disable_two_factor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = self.twofa_code_edit.read(cx).value().trim().to_string();
        if code.is_empty() {
            self.security_notice = Some("请输入验证码或恢复码".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.twofa_code_edit
            .update(cx, |input, cx| input.set_value(String::new(), window, cx));
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::two_factor_disable(&code), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.twofa_enabled = false;
                        app.recovery_codes.clear();
                        app.security_notice = Some("双因素认证已关闭".into());
                    }
                    Err(error) => {
                        app.security_notice =
                            Some(format!("关闭失败：{}", error.user_message()));
                    }
                }
                app.refresh_security(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// 保存「概览」：改名时同步迁移消息键与折叠键，保留分类展开状态。
    pub(crate) fn set_server_verification(&mut self, level: u8, cx: &mut Context<Self>) {
        let index = self.active_server;
        let old = self.servers[index].verification_level;
        self.servers[index].verification_level = level;
        let current = self.servers[index].name.clone();
        if let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&current).cloned(),
            self.net.clone(),
        ) {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::set_server_verification(&server_id, level), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.servers[index].verification_level = old;
                        app.automod_notice =
                            Some(format!("验证等级设置失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn save_server_overview(&mut self, cx: &mut Context<Self>) {
        let index = self.active_server;
        let new_name = self.server_name_edit.read(cx).value().trim().to_string();
        let new_desc = self.server_desc_edit.read(cx).value().trim().to_string();
        let current = self.servers[index].name.clone();

        if self.is_online()
            && let (Some(server_id), Some(net)) = (
                self.remote.servers.get(&current).cloned(),
                self.net.clone(),
            )
        {
            let name_arg = (!new_name.is_empty() && new_name != current).then_some(new_name.clone());
            let desc_arg = (!new_desc.is_empty()).then_some(new_desc.clone());
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_server(&server_id, name_arg.as_deref(), desc_arg.as_deref(), None), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("保存服务器失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }

        if !new_name.is_empty() && new_name != current {
            let old_prefix = format!("{current}/");
            let new_prefix = format!("{new_name}/");

            // 消息按「服务器/频道」存键，改名前先搬走。
            let keys: Vec<String> = self
                .messages
                .keys()
                .filter(|key| key.starts_with(&old_prefix))
                .cloned()
                .collect();
            for key in keys {
                if let Some(messages) = self.messages.remove(&key) {
                    let renamed = format!("{new_prefix}{}", &key[old_prefix.len()..]);
                    self.messages.insert(renamed, messages);
                }
            }

            // 分类折叠键同样带服务器名前缀。
            for key in self.collapsed.iter_mut() {
                if let Some(rest) = key.strip_prefix(&old_prefix) {
                    *key = format!("{new_prefix}{rest}");
                }
            }

            // 活动、论坛帖子与书签按服务器名归属，改名后同步迁移。
            self.rename_events_server(&current, &new_name);
            self.rename_forum_server(&current, &new_name);
            self.rename_bookmarks_server(&current, &new_name);
            self.rename_welcome_server(&current, &new_name);
            self.rename_boost_server(&current, &new_name);

            let badge = new_name.chars().next().unwrap_or('?').to_string();
            self.servers[index].name = new_name;
            self.servers[index].badge = badge;

            // 邀请按服务器名归属，改名后一并搬到新名下。
            let new_key = self.servers[index].name.clone();
            for invite in self.invites.iter_mut() {
                if invite.server == current {
                    invite.server = new_key.clone();
                }
            }
            self.log_audit(
                AuditKind::Server,
                "更新了服务器名称",
                format!("{current} → {new_key}"),
            );
        }

        if !new_desc.is_empty() && self.servers[index].description != new_desc {
            self.servers[index].description = new_desc;
            self.log_audit(AuditKind::Server, "更新了服务器简介", "新的简介已保存");
        }
        cx.notify();
    }

    /// 切换服务器图标颜色（点击即生效）。
    pub(crate) fn set_server_color(&mut self, color: u32, cx: &mut Context<Self>) {
        let index = self.active_server;
        if self.servers[index].color != color {
            self.servers[index].color = color;
            if self.is_online()
                && let (Some(server_id), Some(net)) = (
                    self.remote.servers.get(&self.active_server_name()).cloned(),
                    self.net.clone(),
                )
            {
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute(api::patch_server(&server_id, None, None, Some(color)), true)
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Err(error) = result {
                            app.automod_notice = Some(format!("换色失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            self.log_audit(
                AuditKind::Server,
                "更新了服务器图标颜色",
                format!("#{color:06x}"),
            );
        }
        cx.notify();
    }

    /// 移除一个服务器表情，暂存到「已移除」区以便恢复。
    pub(crate) fn remove_server_emoji(&mut self, emoji: &'static str, cx: &mut Context<Self>) {
        if let Some(position) = self.server_emojis.iter().position(|item| *item == emoji) {
            self.server_emojis.remove(position);
            self.removed_server_emojis.push(emoji);
            self.log_audit(AuditKind::Emoji, "移除了表情", emoji);
        }
        cx.notify();
    }

    /// 从「已移除」区恢复一个表情。
    pub(crate) fn restore_server_emoji(&mut self, emoji: &'static str, cx: &mut Context<Self>) {
        if let Some(position) = self
            .removed_server_emojis
            .iter()
            .position(|item| *item == emoji)
        {
            self.removed_server_emojis.remove(position);
            self.server_emojis.push(emoji);
            self.log_audit(AuditKind::Emoji, "恢复了表情", emoji);
        }
        cx.notify();
    }

    // ---------------------------- 角色管理 ----------------------------

    /// 角色下的成员数。
    pub(crate) fn role_member_count(&self, role: &str) -> usize {
        self.members
            .iter()
            .filter(|member| member.role == Some(role))
            .count()
    }

    /// 上移/下移角色并提交完整顺序；失败回滚。
    pub(crate) fn move_role(&mut self, index: usize, delta: isize, cx: &mut Context<Self>) {
        let target = index as isize + delta;
        if target < 0 || target as usize >= self.roles.len() {
            return;
        }
        self.move_role_to(index, target as usize, cx);
    }

    /// 把角色从 `from` 移到 `to`（拖拽落点）并提交完整顺序。
    pub(crate) fn move_role_to(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        if from == to || from >= self.roles.len() || to >= self.roles.len() {
            return;
        }
        let previous = self.roles.clone();
        let role = self.roles.remove(from);
        self.roles.insert(to.min(self.roles.len()), role);
        if !self.is_online() {
            self.role_notice = Some("角色顺序已更新（本地）");
            cx.notify();
            return;
        }
        let server_name = self.active_server_name();
        let server_id = self.remote.servers.get(&server_name).cloned();
        let ids: Vec<String> = self
            .roles
            .iter()
            .filter_map(|role| {
                self.remote
                    .roles
                    .get(&format!("{server_name}/{}", role.name))
                    .cloned()
            })
            .collect();
        if ids.len() != self.roles.len() {
            self.roles = previous;
            self.role_notice = Some("角色顺序尚未同步");
            cx.notify();
            return;
        }
        let (Some(server_id), Some(net)) = (server_id, self.net.clone()) else {
            self.roles = previous;
            self.role_notice = Some("角色顺序暂不可用");
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::reorder_roles(&server_id, &ids), true).await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.role_notice = Some("角色顺序已更新");
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.roles = previous;
                        app.role_notice = Some("角色排序失败");
                        app.automod_notice = Some(error.user_message());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 选中角色并把名称预填到输入框。
    pub(crate) fn select_role(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let role_name = name.clone();
        let icon = self
            .roles
            .iter()
            .find(|role| role.name == name)
            .map(|role| role.icon.clone())
            .unwrap_or_default();
        self.role_name_edit
            .update(cx, |input, cx| input.set_value(role_name, window, cx));
        self.role_icon_edit
            .update(cx, |input, cx| input.set_value(icon, window, cx));
        self.selected_role = Some(name);
        self.role_notice = None;
        cx.notify();
    }

    /// 保存选中角色的图标。
    pub(crate) fn save_role_icon(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.selected_role.clone() else {
            return;
        };
        let icon = self.role_icon_edit.read(cx).value().trim().to_string();
        if icon.chars().count() > 32 {
            self.role_notice = Some("角色图标最多 32 个字符");
            cx.notify();
            return;
        }
        let server_name = self.active_server_name();
        let role_id = self
            .remote
            .roles
            .get(&format!("{server_name}/{current}"))
            .cloned();
        if !self.is_online() {
            if let Some(role) = self.roles.iter_mut().find(|role| role.name == current) {
                role.icon = icon;
            }
            self.role_notice = Some("角色图标已更新（本地）");
            cx.notify();
            return;
        }
        let (Some(role_id), Some(net)) = (role_id, self.net.clone()) else {
            self.role_notice = Some("角色尚未同步");
            cx.notify();
            return;
        };
        let role_name = current.clone();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::patch_role(&role_id, None, None, Some(&icon)), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        if let Some(role) = app.roles.iter_mut().find(|role| role.name == role_name) {
                            role.icon = icon.clone();
                        }
                        app.role_notice = Some("角色图标已更新");
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.role_notice = Some("角色图标保存失败");
                        app.automod_notice = Some(error.user_message());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 新建角色：名称自动去重、颜色按角色表轮换，建完直接选中。
    pub(crate) fn create_role(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut serial = self.roles.len() + 1;
        let mut name = format!("新角色 {serial}");
        while self.roles.iter().any(|role| role.name == name) {
            serial += 1;
            name = format!("新角色 {serial}");
        }
        let color = ROLE_COLORS[self.roles.len() % ROLE_COLORS.len()];
        if self.is_online()
            && let (Some(server_id), Some(net)) =
                (self.remote.servers.get(&self.active_server_name()).cloned(), self.net.clone())
        {
            let role_name = name.clone();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::create_role(&server_id, &role_name, color), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.role_notice = Some("创建角色失败");
                        app.automod_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            self.select_role(name, window, cx);
            return;
        }
        self.roles.push(Role::new(name.clone(), color));
        self.log_audit(AuditKind::Role, "创建了角色", name.clone());
        self.select_role(name, window, cx);
        self.role_notice = Some("已新建角色，改名后回车保存");
        cx.notify();
    }

    /// 保存角色名称：非空、不与其它角色重名；成员身上的角色名与折叠键一起迁移。
    pub(crate) fn save_role_name(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.selected_role.clone() else {
            return;
        };
        let new_name = self.role_name_edit.read(cx).value().trim().to_string();
        if new_name.is_empty() {
            self.role_notice = Some("角色名不能为空");
            cx.notify();
            return;
        }
        if new_name == current {
            self.role_notice = Some("角色名未变化");
            cx.notify();
            return;
        }
        if self.roles.iter().any(|role| role.name == new_name) {
            self.role_notice = Some("已有同名角色");
            cx.notify();
            return;
        }

        let server_name = self.active_server_name();
        if self.is_online()
            && let (Some(role_id), Some(net)) = (
                self.remote
                    .roles
                    .get(&format!("{server_name}/{current}"))
                    .cloned(),
                self.net.clone(),
            )
        {
            let renamed = new_name.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_role(&role_id, Some(&renamed), None, None), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.role_notice = Some("角色改名失败");
                        app.automod_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        // 角色名是成员的归属键：改名要同步成员与成员栏的折叠 key。
        let leaked = persist::leak(new_name.clone());
        for role in self.roles.iter_mut() {
            if role.name == current {
                role.name = new_name.clone();
            }
        }
        for member in self.members.iter_mut() {
            if member.role == Some(current.as_str()) {
                member.role = Some(leaked);
            }
        }
        let old_key = format!("role-{current}");
        let new_key = format!("role-{new_name}");
        for key in self.collapsed_roles.iter_mut() {
            if *key == old_key {
                *key = new_key.clone();
            }
        }
        // 角色名同时是权限归属键，一起迁移。
        for grant in self.role_permissions.iter_mut() {
            if grant.role == current {
                grant.role = new_name.clone();
            }
        }

        self.log_audit(
            AuditKind::Role,
            "更新了角色名称",
            format!("{current} → {new_name}"),
        );
        self.selected_role = Some(new_name);
        self.role_notice = Some("角色名已更新");
        cx.notify();
    }

    /// 改角色颜色（点色块即生效）。
    pub(crate) fn set_role_color(&mut self, color: u32, cx: &mut Context<Self>) {
        let Some(current) = self.selected_role.clone() else {
            return;
        };
        let mut changed = false;
        if let Some(role) = self.roles.iter_mut().find(|role| role.name == current)
            && role.color != color
        {
            role.color = color;
            changed = true;
        }
        if changed {
            let server_name = self.active_server_name();
            if self.is_online()
                && let (Some(role_id), Some(net)) = (
                    self.remote
                        .roles
                        .get(&format!("{server_name}/{current}"))
                        .cloned(),
                    self.net.clone(),
                )
            {
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute(api::patch_role(&role_id, None, Some(color), None), true)
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Err(error) = result {
                            app.automod_notice = Some(error.user_message());
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            self.log_audit(
                AuditKind::Role,
                "更新了角色颜色",
                format!("{current} · #{color:06x}"),
            );
        }
        self.role_notice = Some("颜色已更新");
        cx.notify();
    }

    /// 删除角色：成员回到「无角色」，对应的折叠 key 一并清掉。
    pub(crate) fn delete_role(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.selected_role.clone() else {
            return;
        };
        if self.is_online()
            && let (Some(role_id), Some(net)) = (
                self.remote
                    .roles
                    .get(&format!("{}/{}", self.active_server_name(), current))
                    .cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::delete_role(&role_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.selected_role = None;
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.role_notice = Some("删除角色失败");
                        app.automod_notice = Some(error.user_message());
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        self.roles.retain(|role| role.name != current);
        for member in self.members.iter_mut() {
            if member.role == Some(current.as_str()) {
                member.role = None;
            }
        }
        let key = format!("role-{current}");
        self.collapsed_roles.retain(|item| item != &key);
        self.role_permissions.retain(|grant| grant.role != current);
        self.log_audit(AuditKind::Role, "删除了角色", current.clone());
        self.selected_role = None;
        self.role_notice = Some("角色已删除，相关成员回到「无角色」");
        cx.notify();
    }

    /// 给当前服务器全部成员批量授予/移除选中角色。
    pub(crate) fn bulk_assign_selected_role(
        &mut self,
        assigned: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(role) = self.selected_role.clone() else {
            return;
        };
        let server_name = self.active_server_name();
        let server_id = self.remote.servers.get(&server_name).cloned();
        let role_id = self
            .remote
            .roles
            .get(&format!("{server_name}/{role}"))
            .cloned();
        let user_ids: Vec<String> = self
            .members
            .iter()
            .filter_map(|member| {
                self.remote
                    .members
                    .get(&format!("{server_name}/{}", member.name))
                    .cloned()
            })
            .collect();
        let (Some(server_id), Some(role_id), Some(net)) = (server_id, role_id, self.net.clone())
        else {
            self.role_notice = Some("角色或成员尚未同步");
            cx.notify();
            return;
        };
        if user_ids.is_empty() {
            self.role_notice = Some("没有可批量操作的成员");
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::bulk_assign_role(&server_id, &role_id, &user_ids, assigned),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(value) => {
                        let updated = value.get("updated").and_then(|v| v.as_u64()).unwrap_or(0);
                        app.role_notice = Some(if assigned {
                            "已批量加入角色"
                        } else {
                            "已批量移除角色"
                        });
                        if updated == 0 {
                            app.role_notice = Some("没有成员需要变更");
                        }
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.role_notice = Some("批量角色操作失败");
                        app.automod_notice = Some(error.user_message());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 在「当前角色 / 无角色」之间切换某个成员的归属。
    ///
    /// 角色名是 `&'static str`，这里按次 leak 一份（每次点击几十字节，Demo 量级可忽略）。
    pub(crate) fn toggle_member_role(&mut self, member_name: &str, cx: &mut Context<Self>) {
        let Some(current) = self.selected_role.clone() else {
            return;
        };
        let leaked = persist::leak(current.clone());
        let Some(index) = self.members.iter().position(|m| m.name == member_name) else {
            return;
        };
        let had_role = self.members[index].role == Some(current.as_str());
        self.members[index].role = if had_role { None } else { Some(leaked) };
        if self.is_online()
            && let (Some(server_id), Some(role_id), Some(user_id), Some(net)) = (
                self.remote.servers.get(&self.active_server_name()).cloned(),
                self.remote
                    .roles
                    .get(&format!("{}/{}", self.active_server_name(), current))
                    .cloned(),
                self.remote
                    .members
                    .get(&format!("{}/{}", self.active_server_name(), member_name))
                    .cloned(),
                self.net.clone(),
            )
        {
            let assigned = !had_role;
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::assign_role(&server_id, &user_id, &role_id, assigned), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("角色更新失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        if had_role {
            self.log_audit(
                AuditKind::Role,
                "移除了成员的角色",
                format!("{member_name} ✕ {current}"),
            );
        } else {
            self.log_audit(
                AuditKind::Role,
                "给成员授予了角色",
                format!("{member_name} → {current}"),
            );
        }
        cx.notify();
    }

    // ---------------------------- 权限管理 ----------------------------

    /// 查询某角色对某权限位的当前状态；没有显式设置就是「继承」。
    pub(crate) fn permission_state(&self, role: &str, key: &str) -> PermissionState {
        self.role_permissions
            .iter()
            .find(|grant| grant.role == role && grant.permission == key)
            .map(|grant| grant.state)
            .unwrap_or(PermissionState::Unset)
    }

    /// 套用服务器角色权限模板并批量保存。
    pub(crate) fn apply_role_permission_preset(
        &mut self,
        role: String,
        preset: RolePermissionPreset,
        cx: &mut Context<Self>,
    ) {
        self.role_permissions.retain(|grant| grant.role != role);
        for (permission, state) in crate::data::role_permission_preset(preset) {
            if state != PermissionState::Unset {
                self.role_permissions
                    .push(PermissionGrant::new(role.clone(), permission, state));
            }
        }
        self.role_notice = Some("已套用角色模板");
        if !self.is_online() {
            cx.notify();
            return;
        }
        let server_name = self.active_server_name();
        let server_id = self.remote.servers.get(&server_name).cloned();
        let role_id = self
            .remote
            .roles
            .get(&format!("{server_name}/{role}"))
            .cloned();
        let (Some(server_id), Some(role_id), Some(net)) = (server_id, role_id, self.net.clone())
        else {
            self.role_notice = Some("角色模板已应用（本地）");
            cx.notify();
            return;
        };
        let items: Vec<serde_json::Value> = crate::data::PERMISSIONS
            .iter()
            .map(|definition| {
                serde_json::json!({
                    "role_id": role_id,
                    "permission": definition.key,
                    "state": self.permission_state(&role, definition.key).api_value(),
                })
            })
            .collect();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::write_permissions(&server_id, serde_json::Value::Array(items)),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.role_notice = Some("角色模板已保存");
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.role_notice = Some("角色模板保存失败");
                        app.automod_notice = Some(error.user_message());
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 循环切换角色权限位：继承 → 允许 → 拒绝 → 继承；允许/拒绝落库，回到继承删除记录。
    pub(crate) fn cycle_permission(
        &mut self,
        role: String,
        key: &'static str,
        label: &'static str,
        cx: &mut Context<Self>,
    ) {
        let before = self.permission_state(&role, key);
        let after = before.next();
        if let Some(index) = self
            .role_permissions
            .iter()
            .position(|grant| grant.role == role && grant.permission == key)
        {
            if after == PermissionState::Unset {
                self.role_permissions.remove(index);
            } else {
                self.role_permissions[index].state = after;
            }
        } else if after != PermissionState::Unset {
            self.role_permissions
                .push(PermissionGrant::new(role.clone(), key, after));
        }

        if self.is_online() {
            let server_name = self.active_server_name();
            let server_id = self.remote.servers.get(&server_name).cloned();
            let role_id = self
                .remote
                .roles
                .get(&format!("{server_name}/{role}"))
                .cloned();
            if let (Some(server_id), Some(role_id), Some(net)) = (server_id, role_id, self.net.clone()) {
                let items: Vec<serde_json::Value> = crate::data::PERMISSIONS
                    .iter()
                    .map(|definition| {
                        let state = match self.permission_state(&role, definition.key) {
                            PermissionState::Unset => "inherit",
                            PermissionState::Allow => "allow",
                            PermissionState::Deny => "deny",
                        };
                        serde_json::json!({
                            "role_id": role_id,
                            "permission": definition.key,
                            "state": state,
                        })
                    })
                    .collect();
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute(api::write_permissions(&server_id, serde_json::Value::Array(items)), true)
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Err(error) = result {
                            app.automod_notice = Some(format!("保存权限失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
        }
        self.permission_notice = Some(match after {
            PermissionState::Unset => "已恢复为继承默认",
            PermissionState::Allow => "已设为允许",
            PermissionState::Deny => "已设为拒绝",
        });
        self.log_audit(
            AuditKind::Role,
            "更新了角色权限",
            format!("{role} · {label}：{} → {}", before.label(), after.label()),
        );
        cx.notify();
    }

    /// 当前权限页聚焦的角色：优先用角色页选中项，否则回落到第一个角色。
    pub(crate) fn permission_role(&self) -> Option<String> {
        self.selected_role
            .clone()
            .or_else(|| self.roles.first().map(|role| role.name.clone()))
    }

    /// 权限页切换聚焦角色（不写角色页的名称输入草稿）。
    pub(crate) fn select_permission_role(&mut self, name: String, cx: &mut Context<Self>) {
        self.selected_role = Some(name);
        self.permission_notice = None;
        cx.notify();
    }

    // ---------------------------- 自动审核 ----------------------------

    /// 选中一条规则（并清空关键词输入草稿）。
    pub(crate) fn select_automod_rule(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_automod = Some(name.clone());
        self.automod_notice = None;
        self.automod_keyword_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        if let Some(rule) = self.automod_rules.iter().find(|rule| rule.name == name) {
            let domains = rule.allow_domains.join(", ");
            let limit = if rule.trigger == "link" {
                rule.max_links.to_string()
            } else if rule.trigger == "rate" {
                rule.rate_limit.to_string()
            } else {
                rule.mention_limit.to_string()
            };
            let window_value = rule.rate_window_seconds.to_string();
            self.automod_domains_edit
                .update(cx, |input, cx| input.set_value(&domains, window, cx));
            self.automod_limit_edit
                .update(cx, |input, cx| input.set_value(&limit, window, cx));
            self.automod_window_edit
                .update(cx, |input, cx| input.set_value(&window_value, window, cx));
            self.automod_schedule_from_edit
                .update(cx, |input, cx| input.set_value(&rule.active_from, window, cx));
            self.automod_schedule_until_edit
                .update(cx, |input, cx| input.set_value(&rule.active_until, window, cx));
            self.automod_daily_from_edit
                .update(cx, |input, cx| input.set_value(&rule.daily_from, window, cx));
            self.automod_daily_until_edit
                .update(cx, |input, cx| input.set_value(&rule.daily_until, window, cx));
        }
        cx.notify();
    }

    /// 当前聚焦的规则名：选中项优先，否则回落第一条。
    pub(crate) fn automod_rule_focus(&self) -> Option<String> {
        self.selected_automod.clone().or_else(|| {
            self.automod_rules
                .first()
                .map(|rule| rule.name.clone())
        })
    }

    /// 新建规则：名称非空且不重名，默认启用、动作为拦截、关键词为空。
    pub(crate) fn create_automod_rule(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .automod_name_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            self.automod_notice = Some("规则名称不能为空".into());
            cx.notify();
            return;
        }
        if self.automod_rules.iter().any(|rule| rule.name == name) {
            self.automod_notice = Some("已有同名规则".into());
            cx.notify();
            return;
        }
        if self.is_online()
            && let (Some(server_id), Some(net)) = (
                self.remote.servers.get(&self.active_server_name()).cloned(),
                self.net.clone(),
            )
        {
            let rule_name = name.clone();
            cx.spawn(async move |this, cx| {
                let empty: Vec<String> = Vec::new();
                let result = net
                    .execute(
                        api::create_automod_rule(&server_id, &rule_name, "block", &empty),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("创建规则失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            self.automod_name_edit
                .update(cx, |input, cx| input.set_value("", window, cx));
            return;
        }
        let rule = AutoModRule::new(
            name.clone(),
            "新规则，添加关键词后生效。",
            &[],
            AutoModAction::Block,
            true,
        );
        self.automod_rules.push(rule);
        self.log_audit(
            AuditKind::Server,
            "创建了自动审核规则",
            name.clone(),
        );
        self.automod_name_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.select_automod_rule(name, window, cx);
        self.automod_notice = Some("规则已创建，添加关键词后生效".into());
        cx.notify();
    }

    /// 删除选中的规则。
    pub(crate) fn delete_automod_rule(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.selected_automod.clone() else {
            return;
        };
        if self.is_online()
            && let (Some(rule_id), Some(net)) = (
                self.automod_rules
                    .iter()
                    .find(|rule| rule.name == current)
                    .map(|rule| rule.id.clone())
                    .filter(|id| !id.is_empty()),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::delete_automod_rule(&rule_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.selected_automod = None;
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("删除规则失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        self.automod_rules.retain(|rule| rule.name != current);
        self.log_audit(AuditKind::Server, "删除了自动审核规则", current.clone());
        self.selected_automod = None;
        self.automod_notice = Some("规则已删除".into());
        cx.notify();
    }

    /// 切换选中规则的启用状态。
    pub(crate) fn toggle_automod_rule(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote_toggle = None;
        let net_handle = self.is_online().then(|| self.net.clone()).flatten();
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            rule.enabled = !rule.enabled;
            let text = if rule.enabled { "启用" } else { "停用" };
            if let Some(net) = net_handle.clone().filter(|_| !rule.id.is_empty()) {
                remote_toggle = Some((net, rule.id.clone(), rule.enabled));
            }
            self.log_audit(
                AuditKind::Server,
                "更新了自动审核规则",
                format!("{current} · {text}"),
            );
        }
        if let Some((net, rule_id, enabled)) = remote_toggle {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_automod_rule(&rule_id, None, None, Some(enabled), None), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("更新规则失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 修改选中规则的处理动作。
    pub(crate) fn set_automod_action(
        &mut self,
        action: AutoModAction,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote_action = None;
        let net_handle = self.is_online().then(|| self.net.clone()).flatten();
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current)
            && rule.action != action
        {
            rule.action = action;
            if let Some(net) = net_handle.clone().filter(|_| !rule.id.is_empty()) {
                remote_action = Some((net, rule.id.clone(), action));
            }
            self.log_audit(
                AuditKind::Server,
                "更新了自动审核规则",
                format!("{current} · 动作改为{}", action.label()),
            );
        }
        if let Some((net, rule_id, action)) = remote_action {
            let action_key = match action {
                AutoModAction::Block => "block",
                AutoModAction::Warn => "warn",
            };
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_automod_rule(&rule_id, None, Some(action_key), None, None), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("更新动作失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 切换触发条件；链接/提及规则无需关键词。
    pub(crate) fn set_automod_trigger(&mut self, trigger: &str, cx: &mut Context<Self>) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote = None;
        let mut audit_label = None;
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            rule.trigger = trigger.to_string();
            audit_label = Some(rule.trigger_label());
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((
                    net,
                    rule.id.clone(),
                    rule.allow_domains.clone(),
                    rule.max_links,
                    rule.mention_limit,
                    rule.rate_limit,
                    rule.rate_window_seconds,
                    rule.exempt_role_ids.clone(),
                    rule.exempt_channel_ids.clone(),
                    rule.exempt_category_ids.clone(),
                ));
            }
        }
        if let Some(label) = audit_label {
            self.log_audit(
                AuditKind::Server,
                "更新了自动审核规则",
                format!("{current} · 触发条件 {label}"),
            );
        }
        if let Some((
            net,
            rule_id,
            domains,
            max_links,
            mention_limit,
            rate_limit,
            rate_window,
            exempt_roles,
            exempt_channels,
            exempt_categories,
        )) = remote
        {
            let trigger = trigger.to_string();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_config(
                            &rule_id,
                            &trigger,
                            &domains,
                            max_links,
                            mention_limit,
                            rate_limit,
                            rate_window,
                            &exempt_roles,
                            &exempt_channels,
                            &exempt_categories,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice =
                            Some(format!("更新触发条件失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 切换规则的频道豁免；被豁免频道内的消息跳过该规则。
    pub(crate) fn toggle_automod_exempt_channel(
        &mut self,
        channel_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote = None;
        let mut added = false;
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            if let Some(index) = rule
                .exempt_channel_ids
                .iter()
                .position(|id| *id == channel_id)
            {
                rule.exempt_channel_ids.remove(index);
            } else {
                rule.exempt_channel_ids.push(channel_id.clone());
                added = true;
            }
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((
                    net,
                    rule.id.clone(),
                    rule.trigger.clone(),
                    rule.allow_domains.clone(),
                    rule.max_links,
                    rule.mention_limit,
                    rule.rate_limit,
                    rule.rate_window_seconds,
                    rule.exempt_role_ids.clone(),
                    rule.exempt_channel_ids.clone(),
                    rule.exempt_category_ids.clone(),
                ));
            }
        }
        self.log_audit(
            AuditKind::Server,
            "更新了自动审核规则",
            format!("{current} · {}频道豁免", if added { "添加" } else { "移除" }),
        );
        if let Some((
            net,
            rule_id,
            trigger,
            domains,
            max_links,
            mention_limit,
            rate_limit,
            rate_window,
            exempt_roles,
            exempt_channels,
            exempt_categories,
        )) = remote
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_config(
                            &rule_id,
                            &trigger,
                            &domains,
                            max_links,
                            mention_limit,
                            rate_limit,
                            rate_window,
                            &exempt_roles,
                            &exempt_channels,
                            &exempt_categories,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice =
                            Some(format!("更新豁免频道失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 切换规则的分类豁免；豁免分类下的频道跳过该规则。
    pub(crate) fn toggle_automod_exempt_category(
        &mut self,
        category_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote = None;
        let mut added = false;
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            if let Some(index) = rule
                .exempt_category_ids
                .iter()
                .position(|id| *id == category_id)
            {
                rule.exempt_category_ids.remove(index);
            } else {
                rule.exempt_category_ids.push(category_id.clone());
                added = true;
            }
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((
                    net,
                    rule.id.clone(),
                    rule.trigger.clone(),
                    rule.allow_domains.clone(),
                    rule.max_links,
                    rule.mention_limit,
                    rule.rate_limit,
                    rule.rate_window_seconds,
                    rule.exempt_role_ids.clone(),
                    rule.exempt_channel_ids.clone(),
                    rule.exempt_category_ids.clone(),
                ));
            }
        }
        self.log_audit(
            AuditKind::Server,
            "更新了自动审核规则",
            format!("{current} · {}分类豁免", if added { "添加" } else { "移除" }),
        );
        if let Some((
            net,
            rule_id,
            trigger,
            domains,
            max_links,
            mention_limit,
            rate_limit,
            rate_window,
            exempt_roles,
            exempt_channels,
            exempt_categories,
        )) = remote
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_config(
                            &rule_id,
                            &trigger,
                            &domains,
                            max_links,
                            mention_limit,
                            rate_limit,
                            rate_window,
                            &exempt_roles,
                            &exempt_channels,
                            &exempt_categories,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice =
                            Some(format!("更新豁免分类失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 保存规则的生效/结束时间；空值表示长期生效。
    pub(crate) fn save_automod_schedule(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let active_from = self
            .automod_schedule_from_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        let active_until = self
            .automod_schedule_until_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        let mut remote = None;
        let mut daily = (String::new(), String::new(), Vec::new());
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            rule.active_from = active_from.clone();
            rule.active_until = active_until.clone();
            daily = (
                rule.daily_from.clone(),
                rule.daily_until.clone(),
                rule.daily_days.clone(),
            );
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((net, rule.id.clone()));
            }
        }
        self.log_audit(
            AuditKind::Server,
            "更新了自动审核规则",
            format!("{current} · 定时窗口已更新"),
        );
        if let Some((net, rule_id)) = remote {
            let daily = daily.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_schedule(
                            &rule_id,
                            &active_from,
                            &active_until,
                            &daily.0,
                            &daily.1,
                            &daily.2,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.automod_notice = Some(match result {
                        Ok(_) => "定时窗口已保存".into(),
                        Err(error) => format!("保存失败：{}", error.user_message()),
                    });
                    cx.notify();
                });
            })
            .detach();
        } else {
            self.automod_notice = Some("定时窗口已更新".into());
        }
        cx.notify();
    }

    /// 保存每日重复时段；两个都留空表示不限制。
    pub(crate) fn save_automod_daily(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let daily_from = self
            .automod_daily_from_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        let daily_until = self
            .automod_daily_until_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        let mut remote = None;
        let mut window = (String::new(), String::new(), Vec::new());
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            rule.daily_from = daily_from.clone();
            rule.daily_until = daily_until.clone();
            window = (
                rule.active_from.clone(),
                rule.active_until.clone(),
                rule.daily_days.clone(),
            );
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((net, rule.id.clone()));
            }
        }
        self.log_audit(
            AuditKind::Server,
            "更新了自动审核规则",
            format!("{current} · 每日时段已更新"),
        );
        if let Some((net, rule_id)) = remote {
            let window = window.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_schedule(
                            &rule_id,
                            &window.0,
                            &window.1,
                            &daily_from,
                            &daily_until,
                            &window.2,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.automod_notice = Some(match result {
                        Ok(_) => "每日时段已保存".into(),
                        Err(error) => format!("保存失败：{}", error.user_message()),
                    });
                    cx.notify();
                });
            })
            .detach();
        } else {
            self.automod_notice = Some("每日时段已更新".into());
        }
        cx.notify();
    }

    /// 切换每日时段适用星期；1=周一，7=周日。
    pub(crate) fn toggle_automod_daily_day(&mut self, day: u32, cx: &mut Context<Self>) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote = None;
        let mut window = (String::new(), String::new(), Vec::new());
        let mut daily = (String::new(), String::new());
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            if let Some(index) = rule.daily_days.iter().position(|item| *item == day) {
                rule.daily_days.remove(index);
            } else {
                rule.daily_days.push(day);
                rule.daily_days.sort_unstable();
            }
            window = (
                rule.active_from.clone(),
                rule.active_until.clone(),
                rule.daily_days.clone(),
            );
            daily = (rule.daily_from.clone(), rule.daily_until.clone());
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((net, rule.id.clone()));
            }
        }
        self.log_audit(
            AuditKind::Server,
            "更新了自动审核规则",
            format!("{current} · 每日星期已更新"),
        );
        if let Some((net, rule_id)) = remote {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_schedule(
                            &rule_id,
                            &window.0,
                            &window.1,
                            &daily.0,
                            &daily.1,
                            &window.2,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice =
                            Some(format!("更新星期失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn refresh_automod_admin(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let stats_days = self.oncall_stats_days;
        cx.spawn(async move |this, cx| {
            let holidays = net
                .execute_as::<Vec<crate::net::dto::AutoModHolidayDto>>(
                    api::automod_holidays(&server_id),
                    true,
                )
                .await;
            let oncall = net
                .execute_as::<crate::net::dto::OncallDto>(api::server_oncall(&server_id), true)
                .await;
            let shifts = net
                .execute_as::<Vec<crate::net::dto::OncallShiftDto>>(
                    api::oncall_shifts(&server_id, 30),
                    true,
                )
                .await;
            let calendar = net
                .execute_as::<crate::net::dto::OncallCalendarDto>(
                    api::oncall_calendar(&server_id, 30),
                    true,
                )
                .await;
            let stats = net
                .execute_as::<crate::net::dto::OncallStatsDto>(
                    api::oncall_stats(&server_id, stats_days),
                    true,
                )
                .await;
            let trend = net
                .execute_as::<crate::net::dto::OncallTrendDto>(
                    api::oncall_trend(&server_id, stats_days),
                    true,
                )
                .await;
            let health = net
                .execute_as::<crate::net::dto::OncallHealthDto>(
                    api::oncall_health(&server_id, stats_days),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = holidays {
                    app.automod_holidays = rows;
                }
                if let Ok(rows) = shifts {
                    app.oncall_shifts = rows;
                }
                if let Ok(data) = calendar {
                    app.oncall_calendar = Some(data);
                }
                if let Ok(data) = stats {
                    app.oncall_stats = Some(data);
                }
                if let Ok(data) = trend {
                    app.oncall_trend = Some(data);
                }
                if let Ok(data) = health {
                    app.oncall_health = Some(data);
                }
                if let Ok(row) = oncall {
                    app.oncall_user_id = row.user_id.clone();
                    app.oncall_user_name = row.user_name;
                    app.oncall_note = row.note;
                    app.oncall_source = row.source;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn add_automod_holiday(&mut self, cx: &mut Context<Self>) {
        let date = self
            .automod_holiday_date_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        let name = self
            .automod_holiday_name_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        if date.len() != 10 {
            self.automod_admin_notice = Some("日期格式应为 YYYY-MM-DD".into());
            cx.notify();
            return;
        }
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::add_automod_holiday(&server_id, &date, &name), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.automod_admin_notice = Some(match result {
                    Ok(_) => "节假日已添加".into(),
                    Err(error) => format!("添加失败：{}", error.user_message()),
                });
                app.refresh_automod_admin(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_automod_holiday(
        &mut self,
        holiday_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::delete_automod_holiday(&holiday_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.automod_admin_notice = Some(match result {
                    Ok(_) => "节假日已删除".into(),
                    Err(error) => format!("删除失败：{}", error.user_message()),
                });
                app.refresh_automod_admin(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_automod_holiday_mode(
        &mut self,
        mode: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote = None;
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            rule.holiday_mode = mode.to_string();
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((net, rule.id.clone(), mode.to_string()));
            }
        }
        self.log_audit(
            AuditKind::Server,
            "更新了自动审核规则",
            format!("{current} · 节假日策略已更新"),
        );
        if let Some((net, rule_id, mode)) = remote {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_automod_holiday_mode(&rule_id, &mode), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice =
                            Some(format!("更新节假日策略失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn select_oncall_user(&mut self, user_id: String, cx: &mut Context<Self>) {
        if self.oncall_user_id.as_deref() == Some(user_id.as_str()) {
            self.oncall_user_id = None;
        } else {
            self.oncall_user_id = Some(user_id);
        }
        cx.notify();
    }

    pub(crate) fn save_oncall(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let user_id = self.oncall_user_id.clone();
        let note = self.oncall_note_edit.read(cx).value().trim().to_string();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::set_server_oncall(&server_id, user_id.as_deref(), &note),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.automod_admin_notice = Some(match result {
                    Ok(_) => "值班联系人已保存".into(),
                    Err(error) => format!("保存失败：{}", error.user_message()),
                });
                app.refresh_automod_admin(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn add_oncall_shift(&mut self, cx: &mut Context<Self>) {
        let Some(user_id) = self.oncall_user_id.clone() else {
            self.automod_admin_notice = Some("请先选择值班成员".into());
            cx.notify();
            return;
        };
        let starts_at = self
            .oncall_shift_start_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        let ends_at = self
            .oncall_shift_end_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        if starts_at.is_empty() || ends_at.is_empty() {
            self.automod_admin_notice = Some("请填写轮班开始与结束时间".into());
            cx.notify();
            return;
        }
        let note = self.oncall_note_edit.read(cx).value().trim().to_string();
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::add_oncall_shift(&server_id, &user_id, &starts_at, &ends_at, &note),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.automod_admin_notice = Some(match result {
                    Ok(_) => "轮班已添加".into(),
                    Err(error) => format!("添加失败：{}", error.user_message()),
                });
                app.refresh_automod_admin(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_oncall_shift(
        &mut self,
        shift_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::delete_oncall_shift(&shift_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.automod_admin_notice = Some(match result {
                    Ok(_) => "轮班已删除".into(),
                    Err(error) => format!("删除失败：{}", error.user_message()),
                });
                app.refresh_automod_admin(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn export_oncall_csv(&mut self, cx: &mut Context<Self>) {
        let mut lines = vec!["date,start,end,user,note".to_string()];
        for shift in &self.oncall_shifts {
            let cell = |value: &str| {
                if value.contains([',', '"', '\n', '\r']) {
                    format!("\"{}\"", value.replace('"', "\"\""))
                } else {
                    value.to_string()
                }
            };
            lines.push(
                [
                    cell(shift.starts_at.get(0..10).unwrap_or("")),
                    cell(shift.starts_at.get(11..16).unwrap_or("")),
                    cell(shift.ends_at.get(11..16).unwrap_or("")),
                    cell(&shift.user_name),
                    cell(&shift.note),
                ]
                .join(","),
            );
        }
        let csv = lines.join("\r\n") + "\r\n";
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(csv));
        self.automod_admin_notice = Some("值班表 CSV 已复制".into());
        cx.notify();
    }

    pub(crate) fn export_oncall(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<serde_json::Value>(api::export_oncall(&server_id, 30), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(value) => match serde_json::to_string_pretty(&value) {
                        Ok(text) => {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                            app.automod_admin_notice =
                                Some("值班表已导出到剪贴板".into());
                        }
                        Err(error) => {
                            app.automod_admin_notice = Some(format!("导出失败：{error}"));
                        }
                    },
                    Err(error) => {
                        app.automod_admin_notice =
                            Some(format!("导出失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn create_oncall_feed(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::OncallFeedDto>(
                    api::create_oncall_feed(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(feed) => {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(feed.url.clone()));
                    app.automod_admin_notice =
                        Some(format!("订阅链接已复制：{}", feed.url));
                    cx.notify();
                }
                Err(error) => {
                    app.automod_admin_notice =
                        Some(format!("生成订阅失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn revoke_oncall_feed(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::revoke_oncall_feed(&server_id), true).await;
            let _ = this.update(cx, |app, cx| {
                app.automod_admin_notice = Some(match result {
                    Ok(_) => "值班订阅已撤销".into(),
                    Err(error) => format!("撤销失败：{}", error.user_message()),
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn select_oncall_history_user(
        &mut self,
        user_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.oncall_history_user = user_id;
        self.refresh_oncall_history(true, cx);
        cx.notify();
    }

    pub(crate) fn set_oncall_stats_days(&mut self, days: u32, cx: &mut Context<Self>) {
        self.oncall_stats_days = days;
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let stats = net
                .execute_as::<crate::net::dto::OncallStatsDto>(
                    api::oncall_stats(&server_id, days),
                    true,
                )
                .await;
            let trend = net
                .execute_as::<crate::net::dto::OncallTrendDto>(
                    api::oncall_trend(&server_id, days),
                    true,
                )
                .await;
            let health = net
                .execute_as::<crate::net::dto::OncallHealthDto>(
                    api::oncall_health(&server_id, days),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(data) = stats {
                    app.oncall_stats = Some(data);
                }
                if let Ok(data) = trend {
                    app.oncall_trend = Some(data);
                }
                if let Ok(data) = health {
                    app.oncall_health = Some(data);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_oncall_view(&mut self, view: &str, cx: &mut Context<Self>) {
        self.oncall_view = view.to_string();
        if view == "history" {
            self.refresh_oncall_history(true, cx);
        }
        cx.notify();
    }

    pub(crate) fn refresh_oncall_history(
        &mut self,
        reset: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let offset = if reset { 0 } else { self.oncall_history_offset };
        let user_id = self.oncall_history_user.clone().unwrap_or_default();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::OncallHistoryDto>(
                    api::oncall_history(&server_id, 20, offset, &user_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(data) => {
                    if offset == 0 {
                        app.oncall_history = data.items;
                    } else {
                        app.oncall_history.extend(data.items);
                    }
                    app.oncall_history_has_more = data.has_more;
                    app.oncall_history_offset = data.next_offset.unwrap_or(0);
                    cx.notify();
                }
                Err(error) => {
                    app.automod_admin_notice =
                        Some(format!("加载值班历史失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn export_automod_rules(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<serde_json::Value>(api::export_automod_rules(&server_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(value) => match serde_json::to_string_pretty(&value) {
                        Ok(text) => {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                            app.automod_notice = Some("规则已导出到剪贴板".into());
                        }
                        Err(error) => {
                            app.automod_notice = Some(format!("导出失败：{error}"));
                        }
                    },
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("导出失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn import_automod_rules(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            self.automod_notice = Some("剪贴板为空".into());
            cx.notify();
            return;
        };
        let Some(value) = serde_json::from_str::<serde_json::Value>(&text).ok() else {
            self.automod_notice = Some("剪贴板不是有效 JSON".into());
            cx.notify();
            return;
        };
        let rules = value
            .get("rules")
            .cloned()
            .unwrap_or_else(|| value.clone());
        if !rules.is_array() {
            self.automod_notice = Some("导入内容必须包含 rules 数组".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::import_automod_rules(&server_id, rules), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.automod_notice = Some("规则导入完成".into());
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("导入失败：{}", error.user_message()))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 切换规则的角色豁免；被豁免的成员不参与该规则扫描。
    pub(crate) fn toggle_automod_exempt_role(
        &mut self,
        role_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote = None;
        let mut added = false;
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            if let Some(index) = rule.exempt_role_ids.iter().position(|id| *id == role_id) {
                rule.exempt_role_ids.remove(index);
            } else {
                rule.exempt_role_ids.push(role_id.clone());
                added = true;
            }
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((
                    net,
                    rule.id.clone(),
                    rule.trigger.clone(),
                    rule.allow_domains.clone(),
                    rule.max_links,
                    rule.mention_limit,
                    rule.rate_limit,
                    rule.rate_window_seconds,
                    rule.exempt_role_ids.clone(),
                    rule.exempt_channel_ids.clone(),
                    rule.exempt_category_ids.clone(),
                ));
            }
        }
        self.log_audit(
            AuditKind::Server,
            "更新了自动审核规则",
            format!("{current} · {}角色豁免", if added { "添加" } else { "移除" }),
        );
        if let Some((
            net,
            rule_id,
            trigger,
            domains,
            max_links,
            mention_limit,
            rate_limit,
            rate_window,
            exempt_roles,
            exempt_channels,
            exempt_categories,
        )) = remote
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_config(
                            &rule_id,
                            &trigger,
                            &domains,
                            max_links,
                            mention_limit,
                            rate_limit,
                            rate_window,
                            &exempt_roles,
                            &exempt_channels,
                            &exempt_categories,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice =
                            Some(format!("更新豁免角色失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 保存链接域名 / 数量上限（链接或提及规则）。
    pub(crate) fn save_automod_config(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let domains: Vec<String> = self
            .automod_domains_edit
            .read(cx)
            .value()
            .split([',', '\n', ' '])
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty())
            .collect();
        let limit = self
            .automod_limit_edit
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(0);
        let window_seconds = self
            .automod_window_edit
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(0);
        let mut remote = None;
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            if rule.trigger == "link" {
                rule.allow_domains = domains.clone();
                rule.max_links = limit;
            } else if rule.trigger == "mention_spam" {
                rule.mention_limit = limit.max(1);
            } else if rule.trigger == "rate" {
                rule.rate_limit = limit.max(1);
                rule.rate_window_seconds = window_seconds.max(1);
            }
            if !rule.id.is_empty()
                && let Some(net) = self.net.clone()
            {
                remote = Some((
                    net,
                    rule.id.clone(),
                    rule.trigger.clone(),
                    rule.allow_domains.clone(),
                    rule.max_links,
                    rule.mention_limit,
                    rule.rate_limit,
                    rule.rate_window_seconds,
                    rule.exempt_role_ids.clone(),
                    rule.exempt_channel_ids.clone(),
                    rule.exempt_category_ids.clone(),
                ));
            }
            self.log_audit(
                AuditKind::Server,
                "更新了自动审核规则",
                format!("{current} · 配置已更新"),
            );
        }
        if let Some((
            net,
            rule_id,
            trigger,
            domains,
            max_links,
            mention_limit,
            rate_limit,
            rate_window,
            exempt_roles,
            exempt_channels,
            exempt_categories,
        )) = remote
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::patch_automod_config(
                            &rule_id,
                            &trigger,
                            &domains,
                            max_links,
                            mention_limit,
                            rate_limit,
                            rate_window,
                            &exempt_roles,
                            &exempt_channels,
                            &exempt_categories,
                        ),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.automod_notice = Some(match result {
                        Ok(_) => "规则配置已保存".into(),
                        Err(error) => format!("保存失败：{}", error.user_message()),
                    });
                    cx.notify();
                });
            })
            .detach();
        } else {
            self.automod_notice = Some("规则配置已更新".into());
        }
        cx.notify();
    }

    /// 给选中规则添加关键词（去重、忽略空值）。
    pub(crate) fn add_automod_keyword(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keyword = self
            .automod_keyword_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        if keyword.is_empty() {
            return;
        }
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote_keywords = None;
        let net_handle = self.is_online().then(|| self.net.clone()).flatten();
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current) {
            if rule.keywords.iter().any(|key| key == &keyword) {
                self.automod_notice = Some("关键词已存在".into());
            } else {
                rule.keywords.push(keyword.clone());
                if let Some(net) = net_handle.clone().filter(|_| !rule.id.is_empty()) {
                    remote_keywords = Some((net, rule.id.clone(), rule.keywords.clone()));
                }
                self.log_audit(
                    AuditKind::Server,
                    "添加了审核关键词",
                    format!("{current} · {keyword}"),
                );
                self.automod_notice = Some("关键词已添加".into());
            }
        }
        if let Some((net, rule_id, keywords)) = remote_keywords {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_automod_rule(&rule_id, None, None, None, Some(&keywords)), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("添加关键词失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        self.automod_keyword_edit
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    /// 删除选中规则的一个关键词。
    pub(crate) fn remove_automod_keyword(
        &mut self,
        keyword: String,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.automod_rule_focus() else {
            return;
        };
        let mut remote_remove = None;
        let net_handle = self.is_online().then(|| self.net.clone()).flatten();
        if let Some(rule) = self.automod_rules.iter_mut().find(|rule| rule.name == current)
            && let Some(index) = rule.keywords.iter().position(|key| key == &keyword)
        {
            rule.keywords.remove(index);
            if let Some(net) = net_handle.clone().filter(|_| !rule.id.is_empty()) {
                remote_remove = Some((net, rule.id.clone(), rule.keywords.clone()));
            }
            self.log_audit(
                AuditKind::Server,
                "移除了审核关键词",
                format!("{current} · {keyword}"),
            );
        }
        if let Some((net, rule_id, keywords)) = remote_remove {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_automod_rule(&rule_id, None, None, None, Some(&keywords)), true)
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Err(error) = result {
                        app.automod_notice = Some(format!("移除关键词失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// 检查文本是否命中启用的审核规则；返回（动作、规则名、命中关键词）。
    pub(crate) fn automod_check(&self, text: &str) -> Option<(AutoModAction, String, String)> {
        for rule in self.automod_rules.iter().filter(|rule| rule.enabled) {
            if let Some(keyword) = rule.matched_keyword(text) {
                return Some((rule.action, rule.name.clone(), keyword.to_string()));
            }
        }
        None
    }

    /// 关闭聊天区的审核提示条。
    pub(crate) fn dismiss_automod_notice(&mut self, cx: &mut Context<Self>) {
        self.automod_notice = None;
        cx.notify();
    }

    // ---------------------------- 邀请管理 ----------------------------

    /// 当前服务器可用于邀请的文字频道（语音频道不能做邀请落地页）。
    pub(crate) fn invite_channel_options(&self) -> Vec<String> {
        self.servers[self.active_server]
            .categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .filter(|channel| channel.kind == ChannelKind::Text)
            .map(|channel| channel.name.clone())
            .collect()
    }

    /// 邀请频道失效时回落到第一个文字频道；服务器切换 / 频道删除后都要调一次。
    pub(crate) fn sync_invite_channel(&mut self) {
        let options = self.invite_channel_options();
        if !options.iter().any(|name| name == &self.invite_channel) {
            self.invite_channel = options.first().cloned().unwrap_or_default();
        }
    }

    /// 当前服务器的邀请列表（副本，视图只读）。
    pub(crate) fn refresh_invite_analytics(&mut self, cx: &mut Context<Self>) {
        let (Some(server_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.net.clone(),
        ) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::InviteAnalyticsDto>(
                    api::invite_analytics(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(data) = result {
                    app.invite_analytics = Some(data);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn server_invites(&self) -> Vec<Invite> {
        let server = self.servers[self.active_server].name.as_str();
        self.invites
            .iter()
            .filter(|invite| invite.server == server)
            .cloned()
            .collect()
    }

    /// 当前服务器最新一条邀请码；一条都没有时退回按服务器名生成的 slug。
    pub(crate) fn primary_invite_code(&self) -> String {
        self.server_invites()
            .first()
            .map(|invite| invite.code.clone())
            .unwrap_or_else(|| self.invite_code())
    }

    pub(crate) fn set_invite_channel(&mut self, name: String, cx: &mut Context<Self>) {
        self.invite_channel = name;
        cx.notify();
    }

    pub(crate) fn set_invite_expiry(&mut self, expiry: InviteExpiry, cx: &mut Context<Self>) {
        self.invite_expiry = expiry;
        cx.notify();
    }

    /// 次数上限：0 表示不限。
    pub(crate) fn set_invite_max_uses(&mut self, max: u32, cx: &mut Context<Self>) {
        self.invite_max_uses = max;
        cx.notify();
    }

    /// 生成一条邀请并立刻复制链接。邀请码形如 `dev-community-4`，与已有码去重。
    pub(crate) fn create_invite(&mut self, cx: &mut Context<Self>) {
        self.sync_invite_channel();
        let channel = self.invite_channel.clone();
        if channel.is_empty() {
            return;
        }

        let server = self.servers[self.active_server].name.clone();
        if self.is_online()
            && let (Some(channel_id), Some(net)) = (
                self.remote
                    .channels
                    .get(&format!("{server}/{channel}"))
                    .cloned(),
                self.net.clone(),
            )
        {
            let expiry = match self.invite_expiry {
                InviteExpiry::ThirtyMinutes | InviteExpiry::OneHour => "1h",
                InviteExpiry::SixHours | InviteExpiry::TwelveHours | InviteExpiry::OneDay => "1d",
                InviteExpiry::SevenDays => "7d",
                InviteExpiry::Never => "never",
            };
            let max_uses = (self.invite_max_uses > 0).then_some(self.invite_max_uses);
            let max_uses = max_uses;
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::create_invite(&channel_id, expiry, max_uses), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(value) => {
                        if let Some(code) = value.get("code").and_then(|code| code.as_str()) {
                            app.invite_copied_code = Some(code.to_string());
                            cx.write_to_clipboard(ClipboardItem::new_string(format!(
                                "discord.gg/{code}"
                            )));
                        }
                        app.refresh_structure(cx);
                    }
                    Err(error) => {
                        app.invite_copied_code = None;
                        app.automod_notice = Some(format!("创建邀请失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let base = self.invite_code();
        let mut serial = self.invites.iter().filter(|invite| invite.server == server).count() + 1;
        let mut code = format!("{base}-{serial}");
        while self.invites.iter().any(|invite| invite.code == code) {
            serial += 1;
            code = format!("{base}-{serial}");
        }

        self.log_audit(
            AuditKind::Invite,
            "创建了邀请",
            format!("discord.gg/{code} · #{channel}"),
        );
        self.invites.insert(
            0,
            Invite {
                code: code.clone(),
                server,
                channel,
                inviter: persist::leak(self.me.display_name.clone()),
                uses: 0,
                max_uses: self.invite_max_uses,
                expiry: self.invite_expiry,
                created_minutes: 0,
            },
        );
        cx.write_to_clipboard(ClipboardItem::new_string(format!("discord.gg/{code}")));
        self.invite_copied_code = Some(code);
        cx.notify();
    }

    /// 复制某条邀请的链接，并在列表行上标记「已复制」。
    pub(crate) fn copy_invite_link(&mut self, code: &str, cx: &mut Context<Self>) {
        let Some(invite) = self.invites.iter().find(|invite| invite.code == code) else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(invite.link()));
        self.invite_copied_code = Some(code.to_string());
        cx.notify();
    }

    /// 撤销（删除）一条邀请。
    pub(crate) fn revoke_invite(&mut self, code: &str, cx: &mut Context<Self>) {
        if self.is_online()
            && let Some(net) = self.net.clone()
        {
            let invite_code = code.to_string();
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::revoke_invite(&invite_code), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("撤销邀请失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        self.invites.retain(|invite| invite.code != code);
        if self.invite_copied_code.as_deref() == Some(code) {
            self.invite_copied_code = None;
        }
        self.log_audit(
            AuditKind::Invite,
            "撤销了邀请",
            format!("discord.gg/{code}"),
        );
        cx.notify();
    }

    // ---------------------------- 成员管理 ----------------------------

    /// 搜索框关键词（转小写，匹配时不用再转）。
    pub(crate) fn member_query(&self, cx: &Context<Self>) -> String {
        self.member_search.read(cx).value().trim().to_lowercase()
    }

    /// 单个成员是否命中筛选与搜索：名字和昵称都参与匹配。
    fn member_matches(&self, index: usize, filter: &MemberFilter, query: &str) -> bool {
        let Some(member) = self.members.get(index) else {
            return false;
        };
        let by_filter = match filter {
            MemberFilter::All => true,
            MemberFilter::Role(role) => member.role == Some(role.as_str()),
            MemberFilter::NoRole => member.role.is_none(),
        };
        if !by_filter {
            return false;
        }
        query.is_empty()
            || member.name.to_lowercase().contains(query)
            || member.display().to_lowercase().contains(query)
    }

    /// 当前搜索 + 筛选下命中的成员索引（保持 members 原顺序）。
    pub(crate) fn filtered_members(&self, cx: &Context<Self>) -> Vec<usize> {
        let query = self.member_query(cx);
        (0..self.members.len())
            .filter(|index| self.member_matches(*index, &self.member_filter, &query))
            .collect()
    }

    /// 某个筛选下的成员数（不看搜索，用于筛选条计数）。
    pub(crate) fn member_count_of(&self, filter: &MemberFilter) -> usize {
        (0..self.members.len())
            .filter(|index| self.member_matches(*index, filter, ""))
            .count()
    }

    pub(crate) fn set_member_filter(&mut self, filter: MemberFilter, cx: &mut Context<Self>) {
        self.member_filter = filter;
        cx.notify();
    }

    pub(crate) fn clear_member_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.member_search
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    /// 打开昵称弹层：输入框预填当前昵称，没昵称就填原名。
    pub(crate) fn open_member_nick(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self
            .members
            .iter()
            .find(|member| member.name == name)
            .map(|member| member.display().to_string())
            .unwrap_or_default();
        self.member_nick_input
            .update(cx, |input, cx| input.set_value(current, window, cx));
        self.member_nick_target = name;
        self.show_member_nick = true;
        cx.notify();
    }

    /// 保存昵称：留空或填回原名都等于清除昵称。
    pub(crate) fn save_member_nick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.member_nick_input.read(cx).value().trim().to_string();
        let target = std::mem::take(&mut self.member_nick_target);
        self.show_member_nick = false;
        self.member_nick_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        if target.is_empty() {
            cx.notify();
            return;
        }
        let Some(index) = self.members.iter().position(|member| member.name == target) else {
            cx.notify();
            return;
        };
        if self.is_online()
            && let (Some(server_id), Some(user_id), Some(net)) = (
                self.remote.servers.get(&self.active_server_name()).cloned(),
                self.remote
                    .members
                    .get(&format!("{}/{}", self.active_server_name(), target))
                    .cloned(),
                self.net.clone(),
            )
        {
            let nickname = value.clone();
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::patch_member(&server_id, &user_id, &nickname), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("昵称修改失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let before = self.members[index].display().to_string();
        if value.is_empty() || value == target {
            self.members[index].nick = None;
        } else {
            self.members[index].nick = Some(persist::leak(value.clone()));
        }
        let after = self.members[index].display().to_string();
        if before != after {
            self.log_audit(
                AuditKind::Member,
                "更新了成员昵称",
                format!("{before} → {after}"),
            );
        }
        cx.notify();
    }

    pub(crate) fn close_member_nick(&mut self, cx: &mut Context<Self>) {
        self.show_member_nick = false;
        self.member_nick_target.clear();
        cx.notify();
    }

    pub(crate) fn timeout_member(
        &mut self,
        name: &str,
        minutes: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        if let (Some(server_id), Some(user_id), Some(net)) = (
            self.remote.servers.get(&self.active_server_name()).cloned(),
            self.remote
                .members
                .get(&format!("{}/{}", self.active_server_name(), name))
                .cloned(),
            self.net.clone(),
        ) {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::timeout_member(&server_id, &user_id, minutes, "管理操作"), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("禁言操作失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            self.close_member_menu(cx);
        }
    }

    /// 把成员移出服务器（演示：只从本地列表删除）。
    pub(crate) fn kick_member(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(index) = self.members.iter().position(|member| member.name == name) else {
            return;
        };
        if self.is_online()
            && let (Some(server_id), Some(user_id), Some(net)) = (
                self.remote.servers.get(&self.active_server_name()).cloned(),
                self.remote
                    .members
                    .get(&format!("{}/{}", self.active_server_name(), name))
                    .cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::kick_member(&server_id, &user_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("移出成员失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let display = self.members[index].display().to_string();
        self.members.remove(index);
        // 被移除的人如果正被资料卡或右键菜单指着，一并关掉。
        if self.profile_target.is_some_and(|target| target == name) {
            self.profile_target = None;
        }
        if self.member_menu.as_ref().is_some_and(|menu| menu.name == name) {
            self.member_menu = None;
        }
        self.log_audit(AuditKind::Member, "将成员移出了服务器", display);
        cx.notify();
    }

    /// 封禁成员：移出列表并记入封禁列表（原因留空，等后续补）。
    pub(crate) fn ban_member(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(index) = self.members.iter().position(|member| member.name == name) else {
            return;
        };
        if self.is_online()
            && let (Some(server_id), Some(user_id), Some(net)) = (
                self.remote.servers.get(&self.active_server_name()).cloned(),
                self.remote
                    .members
                    .get(&format!("{}/{}", self.active_server_name(), name))
                    .cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(api::ban_member(&server_id, &user_id, "", 0), true)
                    .await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => app.refresh_structure(cx),
                    Err(error) => {
                        app.automod_notice = Some(format!("封禁失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let display = self.members[index].display().to_string();
        let by = self.me.display_name.clone();
        self.members.remove(index);
        self.bans.insert(
            0,
            BannedUser {
                name: display.clone(),
                reason: String::new(),
                minutes: 0,
                by,
            },
        );
        if self.profile_target.is_some_and(|target| target == name) {
            self.profile_target = None;
        }
        if self.member_menu.as_ref().is_some_and(|menu| menu.name == name) {
            self.member_menu = None;
        }
        self.log_audit(AuditKind::Member, "封禁了成员", display);
        cx.notify();
    }

    /// 撤销封禁：只清掉列表里的记录，不自动把人加回服务器。
    pub(crate) fn unban_member(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(position) = self.bans.iter().position(|entry| entry.name == name) {
            let removed = self.bans.remove(position);
            self.log_audit(AuditKind::Member, "撤销了对成员的封禁", removed.name);
        }
        if self.is_online()
            && let (Some(server_id), Some(net)) =
                (self.remote.servers.get(&self.active_server_name()).cloned(), self.net.clone())
        {
            let user_id = self.remote.blocks.get(name).cloned().or_else(|| {
                self.bans
                    .iter()
                    .find(|entry| entry.name == name)
                    .and_then(|_| self.remote.blocks.get(name).cloned())
            });
            if let Some(user_id) = user_id {
                cx.spawn(async move |this, cx| {
                    let result = net.execute(api::unban_member(&server_id, &user_id), true).await;
                    let _ = this.update(cx, |app, cx| match result {
                        Ok(_) => app.refresh_structure(cx),
                        Err(error) => {
                            app.automod_notice = Some(format!("撤销封禁失败：{}", error.user_message()));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
        }
        cx.notify();
    }

    // ---------------------------- 审核日志 ----------------------------

    /// 最新一条日志的序号；日志为空时是 0，新条目自然从 1 开始。
    pub(crate) fn load_permission_template_diff(
        &mut self,
        template_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::PermissionTemplateDiffDto>(
                    api::permission_template_diff(&template_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(diff) => app.permission_template_diff = Some(diff),
                    Err(error) => {
                        app.permission_template_notice =
                            Some(format!("对比失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_permission_templates(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::PermissionTemplateSummaryDto>>(
                    api::permission_template_list(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(rows) = result {
                    app.permission_templates = rows;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn save_permission_template(&mut self, cx: &mut Context<Self>) {
        let name = self
            .permission_template_name_edit
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            self.permission_template_notice = Some("请输入模板名称".into());
            cx.notify();
            return;
        }
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::save_permission_template(&server_id, &name), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.permission_template_notice = Some(match result {
                    Ok(_) => "当前权限已保存为新版本".into(),
                    Err(error) => format!("保存失败：{}", error.user_message()),
                });
                app.refresh_permission_templates(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn apply_saved_permission_template(
        &mut self,
        template_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::apply_permission_template(&template_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.permission_template_notice = Some(match result {
                    Ok(_) => "权限模板已应用".into(),
                    Err(error) => format!("应用失败：{}", error.user_message()),
                });
                app.refresh_structure(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_saved_permission_template(
        &mut self,
        template_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::delete_permission_template(&template_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.permission_template_notice = Some(match result {
                    Ok(_) => "权限模板已删除".into(),
                    Err(error) => format!("删除失败：{}", error.user_message()),
                });
                app.refresh_permission_templates(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn export_permission_template(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<serde_json::Value>(api::permission_template(&server_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(value) => match serde_json::to_string_pretty(&value) {
                        Ok(text) => {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                            app.permission_template_notice =
                                Some("权限模板已导出到剪贴板".into());
                        }
                        Err(error) => {
                            app.permission_template_notice =
                                Some(format!("导出失败：{error}"));
                        }
                    },
                    Err(error) => {
                        app.permission_template_notice =
                            Some(format!("导出失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn import_permission_template(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            self.permission_template_notice = Some("剪贴板为空".into());
            cx.notify();
            return;
        };
        let Some(value) = serde_json::from_str::<serde_json::Value>(&text).ok() else {
            self.permission_template_notice = Some("剪贴板不是有效 JSON".into());
            cx.notify();
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::import_permission_template(&server_id, value), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.permission_template_notice = Some(match result {
                    Ok(_) => "权限模板已导入".into(),
                    Err(error) => format!("导入失败：{}", error.user_message()),
                });
                app.refresh_structure(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_permission_changes(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self
            .remote
            .servers
            .get(&self.active_server_name())
            .cloned()
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::PermissionChangesDto>(
                    api::permission_changes(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(data) => {
                        app.permission_changes = data.items;
                        app.permission_change_notice = None;
                    }
                    Err(error) => {
                        app.permission_change_notice =
                            Some(format!("加载权限差异失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn export_permission_changes(&mut self, cx: &mut Context<Self>) {
        let role_name = |roles: &[crate::data::Role], role_id: &str| {
            roles
                .iter()
                .find(|role| role.id == role_id)
                .map(|role| role.name.clone())
                .unwrap_or_else(|| role_id.to_string())
        };
        let cell = |value: &str| {
            if value.contains([',', '"', '\n', '\r']) {
                format!("\"{}\"", value.replace('"', "\"\""))
            } else {
                value.to_string()
            }
        };
        let mut lines = vec![
            "created_at,actor,scope,channel,role,permission,before,after".to_string(),
        ];
        for entry in &self.permission_changes {
            for change in &entry.changes {
                lines.push(
                    [
                        cell(&entry.created_at),
                        cell(&entry.actor_name),
                        cell(&entry.scope),
                        cell(&entry.channel_name),
                        cell(&role_name(&self.roles, &change.role_id)),
                        cell(&change.permission),
                        cell(&change.before),
                        cell(&change.after),
                    ]
                    .join(","),
                );
            }
        }
        let csv = lines.join("\r\n") + "\r\n";
        cx.write_to_clipboard(ClipboardItem::new_string(csv));
        self.permission_change_notice = Some("权限差异 CSV 已复制".into());
        cx.notify();
    }

    pub(crate) fn audit_newest_seq(&self) -> u32 {
        self.audit.last().map(|entry| entry.seq).unwrap_or(0)
    }

    /// 追加一条日志。操作者固定为当前用户，序号接在最新一条之后。
    /// 超过 `AUDIT_LIMIT` 时丢最旧的几条。
    pub(crate) fn log_audit(
        &mut self,
        kind: AuditKind,
        action: impl Into<String>,
        detail: impl Into<String>,
    ) {
        let seq = self.audit_newest_seq() + 1;
        let actor = self.me.display_name.clone();
        self.audit
            .push(AuditEntry::new(seq, kind, actor, action, detail));
        if self.audit.len() > AUDIT_LIMIT {
            let overflow = self.audit.len() - AUDIT_LIMIT;
            self.audit.drain(..overflow);
        }
    }

    /// 当前筛选下的日志，最新的排在最前面。
    pub(crate) fn audit_visible(&self) -> Vec<&AuditEntry> {
        self.audit
            .iter()
            .rev()
            .filter(|entry| self.audit_filter.is_none_or(|kind| entry.kind == kind))
            .collect()
    }

    /// 某个类别（`None` = 全部）的条数，用于筛选条上的计数。
    pub(crate) fn audit_count(&self, kind: Option<AuditKind>) -> usize {
        self.audit
            .iter()
            .filter(|entry| kind.is_none_or(|value| entry.kind == value))
            .count()
    }

    /// 把当前筛选后的审计日志导出为 CSV。
    pub(crate) fn export_audit_log(&mut self, cx: &mut Context<Self>) {
        let entries = self.audit_visible();
        if entries.is_empty() {
            self.audit_export_notice = Some("没有可导出的日志".into());
            cx.notify();
            return;
        }
        let csv = crate::data::export::audit_csv(&entries);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let server = self.active_server_name();
        let safe: String = server
            .chars()
            .map(|ch| if ch.is_alphanumeric() || ch == '-' || ch == '_' { ch } else { '-' })
            .collect();
        let filename = format!("audit-{safe}-{stamp}.csv");
        let Some(path) = rfd::FileDialog::new().set_file_name(&filename).save_file() else {
            return;
        };
        self.audit_export_notice = Some(match std::fs::write(&path, csv) {
            Ok(_) => format!("审计日志已导出到 {}", path.display()),
            Err(error) => format!("导出失败：{error}"),
        });
        cx.notify();
    }

    pub(crate) fn set_audit_filter(&mut self, kind: Option<AuditKind>, cx: &mut Context<Self>) {
        self.audit_filter = kind;
        cx.notify();
    }

    /// 清空日志（不可撤销）。
    pub(crate) fn clear_audit(&mut self, cx: &mut Context<Self>) {
        if self.is_online()
            && let (Some(server_id), Some(net)) = (
                self.remote.servers.get(&self.active_server_name()).cloned(),
                self.net.clone(),
            )
        {
            cx.spawn(async move |this, cx| {
                let result = net.execute(api::clear_audit(&server_id), true).await;
                let _ = this.update(cx, |app, cx| match result {
                    Ok(_) => {
                        app.audit.clear();
                        app.audit_filter = None;
                        cx.notify();
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("清空日志失败：{}", error.user_message()));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        self.audit.clear();
        self.audit_filter = None;
        cx.notify();
    }

    // -----------------------------------------------------------------------

    /// 打开设置页（覆盖主界面），同时关闭其他浮层并把资料写回账户表单。
    pub(crate) fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_account_form(window, cx);
        self.show_settings = true;
        self.show_server_settings = false;
        self.show_voice_room = false;
        self.show_search_center = false;
        self.show_help_center = false;
        self.close_thread(); self.close_read_receipts(); self.close_edit_history();
        self.show_status_menu = false;
        self.profile_target = None;
        self.close_message_menu();
        self.emoji_picker_open = false;
        self.emoji_target = None;
        self.show_pins = false;
        self.show_create_server = false;
        self.show_create_channel = false;
        self.channel_menu = None;
        self.close_topic_editor();
        self.show_server_menu = false;
        self.show_invite = false;
        self.close_category_menu();
        self.close_category_rename();
        self.close_create_category();
        self.show_attachment_picker = false;
        self.close_sticker_picker();
    }

    /// 关闭设置页返回主界面。
    pub(crate) fn close_settings(&mut self) {
        self.show_settings = false;
    }

    /// 把 `me` 写回账户表单（打开设置时调用，丢弃上次未保存的编辑）。
    pub(crate) fn sync_account_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let me = self.me.clone();
        self.account_name_input
            .update(cx, |input, cx| input.set_value(me.display_name.clone(), window, cx));
        self.account_username_input
            .update(cx, |input, cx| input.set_value(me.username.clone(), window, cx));
        self.account_email_input
            .update(cx, |input, cx| input.set_value(me.email.clone(), window, cx));
        self.account_bio_input
            .update(cx, |input, cx| input.set_value(me.bio.clone(), window, cx));
        self.account_status_input.update(cx, |input, cx| {
            input.set_value(me.custom_status.clone(), window, cx)
        });
        self.account_notice = None;
    }

    /// 保存账户改动：显示名与用户名为必填，邮箱、简介允许留空。
    pub(crate) fn save_account(&mut self, cx: &mut Context<Self>) {
        let name = self.account_name_input.read(cx).value().trim().to_string();
        let username = self
            .account_username_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let email = self.account_email_input.read(cx).value().trim().to_string();
        let bio = self.account_bio_input.read(cx).value().trim().to_string();
        let custom_status = self
            .account_status_input
            .read(cx)
            .value()
            .trim()
            .to_string();

        if name.is_empty() || username.is_empty() {
            self.account_notice = Some("显示名称与用户名不能为空");
            cx.notify();
            return;
        }

        let email_changed = email != self.me.email;
        self.me.display_name = name.clone();
        self.me.username = username;
        self.me.email = email;
        if email_changed {
            self.email_verified = false;
        }
        self.me.bio = bio.clone();
        self.me.custom_status = custom_status.clone();
        if let Some(net) = self.net.clone() {
            cx.spawn(async move |this, cx| {
                let result = net
                    .execute(
                        api::update_me(Some(&name), Some(&bio), Some(&custom_status)),
                        true,
                    )
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.account_notice = Some(match result {
                        Ok(_) => "已保存",
                        Err(_) => "保存失败，请检查网络或权限",
                    });
                    cx.notify();
                });
            })
            .detach();
        } else {
            self.account_notice = Some("已保存");
        }
        cx.notify();
    }

    /// 放弃未保存的编辑，把表单恢复成当前资料。
    pub(crate) fn reset_account_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_account_form(window, cx);
        cx.notify();
    }

    /// 换头像颜色：立即生效，不需要点保存。
    pub(crate) fn set_avatar_color(&mut self, color: u32, cx: &mut Context<Self>) {
        self.me.color = color;
        self.account_notice = Some("头像颜色已更新");
        cx.notify();
    }

    /// 切换设置页左侧分类。
    pub(crate) fn export_sla_csv(&mut self, cx: &mut Context<Self>) {
        let Some(sla) = &self.service_sla else {
            self.sla_notice = Some("暂无可导出的 SLA 数据".into());
            cx.notify();
            return;
        };
        let mut lines = vec![
            "type,component,date,checks,uptime_percent,incidents,status".to_string(),
        ];
        for component in &sla.components {
            lines.push(format!(
                "component,{},{},{},{:.2},{},{}",
                component.name,
                "",
                component.checks,
                component.uptime,
                component.incidents,
                component.status
            ));
        }
        for day in &sla.daily {
            lines.push(format!(
                "daily,{},{},{},{:.2},,",
                "", day.date, day.checks, day.uptime
            ));
        }
        cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\r\n") + "\r\n"));
        self.sla_notice = Some("SLA CSV 已复制".into());
        cx.notify();
    }

    pub(crate) fn copy_sla_weekly(&mut self, cx: &mut Context<Self>) {
        let Some(sla) = &self.service_sla else {
            self.sla_notice = Some("暂无可生成的周报".into());
            cx.notify();
            return;
        };
        let mut text = format!("# 服务周报（近 {} 天）\n\n", sla.days);
        text.push_str(&format!("生成时间：{}\n\n## 组件可用率\n\n", sla.generated_at));
        for component in &sla.components {
            if component.checks == 0 {
                text.push_str(&format!("- {}：暂无采样\n", component.name));
            } else {
                text.push_str(&format!(
                    "- {}：{:.2}%（{} 次检查，{} 次降级）\n",
                    component.name, component.uptime, component.checks, component.incidents
                ));
            }
        }
        text.push_str("\n## 每日可用率\n\n");
        for day in sla.daily.iter().filter(|day| day.checks > 0) {
            text.push_str(&format!(
                "- {}：{:.2}%（{} 次检查）\n",
                day.date, day.uptime, day.checks
            ));
        }
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.sla_notice = Some("服务周报已复制".into());
        cx.notify();
    }

    pub(crate) fn export_ops_csv(&mut self, cx: &mut Context<Self>) {
        let Some(data) = &self.ops_overview else {
            self.ops_notice = Some("暂无可导出的运营数据".into());
            cx.notify();
            return;
        };
        let mut lines = vec!["section,name,metric,value".to_string()];
        for (name, value) in [
            ("total_users", data.total_users.to_string()),
            ("new_users", data.new_users.to_string()),
            ("active_users", data.active_users.to_string()),
            ("messages", data.messages.to_string()),
            ("total_servers", data.total_servers.to_string()),
            ("public_servers", data.public_servers.to_string()),
            ("pending_reports", data.pending_reports.to_string()),
            ("storage_bytes", data.storage_bytes.to_string()),
        ] {
            lines.push(format!("metric,{name},,{},", value));
        }
        for day in &data.daily {
            lines.push(format!(
                "daily,{},{},{}",
                day.date, day.active_users, day.messages
            ));
        }
        for server in &data.top_servers {
            lines.push(format!(
                "top_server,{},{},{}",
                server.name, server.server_id, server.messages
            ));
        }
        cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\r\n") + "\r\n"));
        self.ops_notice = Some("运营数据 CSV 已复制".into());
        cx.notify();
    }

    pub(crate) fn refresh_service_sla(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        let days = self.sla_days;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::SlaDto>(api::service_sla(days), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(data) => {
                        app.service_sla = Some(data);
                        app.sla_notice = None;
                    }
                    Err(error) => {
                        app.sla_notice =
                            Some(format!("加载可用率失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_sla_days(&mut self, days: u32, cx: &mut Context<Self>) {
        self.sla_days = days;
        self.refresh_service_sla(cx);
        cx.notify();
    }

    pub(crate) fn refresh_support(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let status = net
                .execute_as::<crate::net::dto::ServiceStatusDto>(api::service_status(), false)
                .await;
            let tickets = net
                .execute_as::<Vec<crate::net::dto::SupportTicketDto>>(
                    api::support_tickets(),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(data) = status {
                    app.service_status = Some(data);
                }
                if let Ok(rows) = tickets {
                    app.support_tickets = rows;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            self.update_notice = Some("离线模式无法检查更新".into());
            cx.notify();
            return;
        };
        let platform = crate::update::release_platform();
        let arch = crate::update::release_arch();
        self.update_checking = true;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<crate::net::dto::ReleaseInfoDto>(
                    api::latest_release(platform, arch),
                    false,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.update_checking = false;
                match result {
                    Ok(info) => {
                        app.update_notice = Some(if info.version != env!("CARGO_PKG_VERSION") {
                            format!(
                                "发现新版本 {}（当前 {}）",
                                info.version,
                                env!("CARGO_PKG_VERSION")
                            )
                        } else {
                            "当前已是最新版本".into()
                        });
                        app.release_info = Some(info);
                    }
                    Err(error) => {
                        app.update_notice = Some(format!("检查更新失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn download_update(&mut self, cx: &mut Context<Self>) {
        if self.update_downloading {
            return;
        }
        let Some(info) = self.release_info.clone() else {
            return;
        };
        if info.url.is_empty() {
            self.update_notice = Some("发布清单缺少下载地址".into());
            cx.notify();
            return;
        }
        self.update_downloading = true;
        self.update_notice = Some("正在下载更新…".into());
        let (tx, rx) = async_channel::bounded(1);
        std::thread::Builder::new()
            .name("dgpui-update".into())
            .spawn(move || {
                let result = crate::update::download_and_install(
                    &info.url,
                    &info.sha256,
                    &info.version,
                );
                let _ = tx.send_blocking(result);
            })
            .ok();
        cx.spawn(async move |this, cx| {
            let result = rx.recv().await;
            let _ = this.update(cx, |app, cx| {
                app.update_downloading = false;
                app.update_notice = Some(match result {
                    Ok(Ok(message)) => message,
                    Ok(Err(error)) => error,
                    Err(_) => "更新下载中断".into(),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn set_support_category(&mut self, category: &str, cx: &mut Context<Self>) {
        self.support_category = category.to_string();
        cx.notify();
    }

    pub(crate) fn submit_support_ticket(&mut self, cx: &mut Context<Self>) {
        let subject = self.support_subject.read(cx).value().trim().to_string();
        let body = self.support_body.read(cx).value().trim().to_string();
        if subject.chars().count() < 3 || body.chars().count() < 5 {
            self.support_notice = Some("标题至少 3 字，描述至少 5 字".into());
            cx.notify();
            return;
        }
        let (Some(net), category) = (self.net.clone(), self.support_category.clone()) else {
            self.support_notice = Some("离线模式无法提交工单".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::create_support_ticket(&category, &subject, &body), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.support_notice = Some(match result {
                    Ok(_) => "工单已提交，我们会通过账号邮箱联系你".into(),
                    Err(error) => format!("提交失败：{}", error.user_message()),
                });
                app.refresh_support(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn select_settings_section(
        &mut self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) {
        self.settings_section = section;
        self.security_notice = None;
        if section == SettingsSection::Privacy {
            self.refresh_security(cx);
        }
        if section == SettingsSection::Support {
            self.refresh_support(cx);
            self.refresh_service_sla(cx);
        }
        if section == SettingsSection::Developer {
            self.refresh_developer_apps(cx);
        }
        if section == SettingsSection::AppReview {
            self.refresh_app_reviews(cx);
        }
        if section == SettingsSection::ServerReview {
            self.refresh_server_reviews(cx);
        }
        if section == SettingsSection::OpsDashboard {
            self.refresh_ops_overview(cx);
        }
        cx.notify();
    }

    /// 切换主题：同时改自定义色板与 gpui-component 的组件主题（输入框等控件读后者）。
    /// 色板是原子量，`cx.notify()` 后整棵树会用新颜色重建。
    pub(crate) fn set_language(&mut self, language: crate::i18n::Language, cx: &mut Context<Self>) {
        self.language = language;
        cx.notify();
    }

    pub(crate) fn set_theme(
        &mut self,
        theme: ThemeChoice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.theme_choice = theme;
        let light = match theme {
            ThemeChoice::Light => true,
            ThemeChoice::Dark => false,
            ThemeChoice::System => Self::window_is_light(window),
        };
        palette::set_light(light);
        Theme::change(
            if light { ThemeMode::Light } else { ThemeMode::Dark },
            Some(window),
            cx,
        );
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // 在线会话：健康检查 / 登录 / 首屏同步 / 退出
    // -----------------------------------------------------------------------

    pub(crate) fn is_online(&self) -> bool {
        self.auth_status == AuthStatus::Ready
    }

    fn check_health(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            self.auth_status = AuthStatus::Demo;
            return;
        };
        let session_file = self
            .net
            .as_ref()
            .map(|net| net.config().session_file.clone());
        let base = self.net.as_ref().map(|net| net.config().base.clone());
        cx.spawn(async move |this, cx| {
            let health = net.execute(api::health(), false).await;
            if health.is_err() {
                let _ = this.update(cx, |app, cx| {
                    app.auth_status = AuthStatus::Demo;
                    cx.notify();
                });
                return;
            }
            let saved = session_file
                .as_deref()
                .zip(base.as_deref())
                .and_then(|(path, base)| auth::load_refresh_token(path, base));
            if let Some(refresh_token) = saved {
                net.session().set_refresh_only(refresh_token);
                if net.refresh().await.is_ok() {
                    let _ = this.update(cx, |app, cx| {
                        app.auth_status = AuthStatus::Login;
                        app.login_busy = false;
                        app.begin_boot(cx);
                    });
                    return;
                }
            }
            let _ = this.update(cx, |app, cx| {
                app.auth_status = AuthStatus::Login;
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn has_more_messages(&self) -> bool {
        if self.view_mode == ViewMode::DirectMessage {
            if let Some(group_id) = &self.active_group {
                return self
                    .group_has_more
                    .get(group_id)
                    .copied()
                    .unwrap_or(false);
            }
            return self
                .active_dm
                .as_ref()
                .and_then(|friend| self.dm_has_more.get(friend))
                .copied()
                .unwrap_or(false);
        }
        self.has_more_messages
            .get(&self.session_key())
            .copied()
            .unwrap_or(false)
    }

    /// 群组私信向上分页。
    fn load_older_group_messages(&mut self, cx: &mut Context<Self>) {
        let Some(group_id) = self.active_group.clone() else {
            return;
        };
        let Some(before) = self
            .group_messages
            .get(&group_id)
            .and_then(|messages| messages.first())
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty())
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.loading_older = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<PageDto<crate::net::dto::GroupMessageDto>>(
                    api::group_messages(&group_id, Some(&before), 50),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.loading_older = false;
                match result {
                    Ok(page) => {
                        let mut older: Vec<Message> = page
                            .items
                            .iter()
                            .map(|dto| {
                                let mut message = hydrate::group_message_from(dto);
                                if dto.author.id == app.remote.me_id {
                                    message.author = "你";
                                }
                                message
                            })
                            .collect();
                        let existing = app.group_messages.entry(group_id.clone()).or_default();
                        older.retain(|message| {
                            !existing.iter().any(|item| {
                                (!message.id.is_empty() && item.id == message.id)
                                    || (message.client_nonce.is_some()
                                        && item.client_nonce == message.client_nonce)
                            })
                        });
                        older.append(existing);
                        *existing = older;
                        app.group_has_more.insert(group_id.clone(), page.has_more);
                        hydrate::resolve_reply_refs(existing);
                    }
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("加载更早群组消息失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 私信向上分页：以当前最早消息 id 为 before 游标。
    fn load_older_dm_messages(&mut self, cx: &mut Context<Self>) {
        let Some(friend) = self.active_dm.clone() else {
            return;
        };
        let Some(dm_id) = self.remote.dms.get(&friend).cloned() else {
            return;
        };
        let Some(before) = self
            .dm_messages
            .get(&friend)
            .and_then(|messages| messages.first())
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty())
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.loading_older = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<PageDto<crate::net::dto::DmMessageDto>>(
                    api::dm_messages(&dm_id, Some(&before), 50),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.loading_older = false;
                match result {
                    Ok(page) => {
                        let mut older: Vec<Message> = page
                            .items
                            .iter()
                            .map(|dto| {
                                let mut message = hydrate::dm_message_from(dto);
                                if dto.author.id == app.remote.me_id {
                                    message.author = "你";
                                }
                                message
                            })
                            .collect();
                        let existing = app.dm_messages.entry(friend.clone()).or_default();
                        older.retain(|message| {
                            !existing.iter().any(|item| {
                                (!message.id.is_empty() && item.id == message.id)
                                    || (message.client_nonce.is_some()
                                        && item.client_nonce == message.client_nonce)
                            })
                        });
                        older.append(existing);
                        *existing = older;
                        app.dm_has_more.insert(friend.clone(), page.has_more);
                        hydrate::resolve_reply_refs(existing);
                    }
                    Err(error) => {
                        app.automod_notice =
                            Some(format!("加载更早私信失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn load_older_messages(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || self.loading_older || !self.has_more_messages() {
            return;
        }
        if self.view_mode == ViewMode::DirectMessage {
            if self.active_group.is_some() {
                self.load_older_group_messages(cx);
            } else {
                self.load_older_dm_messages(cx);
            }
            return;
        }
        let key = self.session_key();
        let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
            return;
        };
        let Some(before) = self
            .messages
            .get(&key)
            .and_then(|messages| messages.first())
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty())
        else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.loading_older = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<PageDto<MessageDto>>(api::messages(&channel_id, Some(&before), 50), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.loading_older = false;
                match result {
                    Ok(page) => {
                        let mut older: Vec<Message> = page
                            .items
                            .iter()
                            .map(|dto| {
                                let mut message = hydrate::message_from(dto);
                                if dto.author.id == app.remote.me_id {
                                    message.author = "你";
                                }
                                message
                            })
                            .collect();
                        let existing = app.messages.entry(key.clone()).or_default();
                        older.retain(|message| {
                            !existing.iter().any(|item| {
                                (!message.id.is_empty() && item.id == message.id)
                                    || (message.client_nonce.is_some()
                                        && item.client_nonce == message.client_nonce)
                            })
                        });
                        older.append(existing);
                        *existing = older;
                        app.has_more_messages.insert(key, page.has_more);
                        app.try_reveal_pending(cx);
                    }
                    Err(error) => {
                        app.automod_notice = Some(format!("加载更早消息失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn typing_active(&self) -> bool {
        self.typing_until
            .is_some_and(|until| std::time::Instant::now() < until)
    }

    pub(crate) fn typing_label(&self) -> String {
        match &self.typing_name {
            Some(name) => format!("{name} 正在输入…"),
            None => format!("{} 正在输入…", self.session_title()),
        }
    }

    fn maybe_send_typing(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() {
            return;
        }
        if self
            .last_typing_sent
            .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(3))
        {
            return;
        }
        let request = if let Some(group_id) = &self.active_group {
            Some(api::group_typing(group_id))
        } else {
            match self.view_mode {
            ViewMode::Server => self
                .remote
                .channels
                .get(&self.active_key())
                .cloned()
                .map(|channel_id| api::typing(&channel_id)),
            ViewMode::DirectMessage => self
                .active_dm
                .as_ref()
                .and_then(|friend| self.remote.dms.get(friend))
                .cloned()
                .map(|dm_id| api::dm_typing(&dm_id)),
            _ => None,
            }
        };
        let Some(request) = request else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.last_typing_sent = Some(std::time::Instant::now());
        cx.spawn(async move |_this, _cx| {
            let _ = net.execute(request, true).await;
        })
        .detach();
    }

    fn show_typing(&mut self, name: String, cx: &mut Context<Self>) {
        self.typing_name = Some(name);
        self.typing_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(4))
                .await;
            let _ = this.update(cx, |app, cx| {
                if !app.typing_active() {
                    app.typing_until = None;
                    app.typing_name = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn mark_active_channel_read(&self, cx: &mut Context<Self>) {
        if !self.is_online() {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        let Some(channel_id) = self.remote.channels.get(&self.active_key()).cloned() else {
            return;
        };
        let Some(message_id) = self
            .current_messages()
            .last()
            .map(|message| message.id.clone())
            .filter(|id| !id.is_empty())
        else {
            return;
        };
        cx.spawn(async move |_this, _cx| {
            let _ = net
                .execute(api::mark_channel_read(&channel_id, &message_id), true)
                .await;
        })
        .detach();
    }

    /// 拉取当前频道各成员的已读位置，填充自己消息的读者列表。
    pub(crate) fn refresh_channel_read_states(&mut self, cx: &mut Context<Self>) {
        if self.view_mode != ViewMode::Server {
            return;
        }
        let key = self.active_key();
        let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::ReadStateDto>>(
                    api::read_states(&channel_id),
                    true,
                )
                .await;
            if let Ok(rows) = result {
                let _ = this.update(cx, |app, cx| {
                    app.apply_read_states(&key, rows);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn apply_read_states(&mut self, key: &str, rows: Vec<crate::net::dto::ReadStateDto>) {
        let me = self.remote.me_id.clone();
        if let Some(messages) = self.messages.get_mut(key) {
            apply_read_receipts(messages, &me, rows);
        }
    }

    fn apply_dm_read_states(&mut self, friend: &str, rows: Vec<crate::net::dto::ReadStateDto>) {
        let me = self.remote.me_id.clone();
        if let Some(messages) = self.dm_messages.get_mut(friend) {
            apply_read_receipts(messages, &me, rows);
        }
    }

    /// 拉取当前私信对方的已读位置，填充自己消息的读者列表。
    pub(crate) fn refresh_dm_read_states(&mut self, cx: &mut Context<Self>) {
        if self.view_mode != ViewMode::DirectMessage {
            return;
        }
        let Some(friend) = self.active_dm.clone() else {
            return;
        };
        let Some(dm_id) = self.remote.dms.get(&friend).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::ReadStateDto>>(
                    api::dm_read_states(&dm_id),
                    true,
                )
                .await;
            if let Ok(rows) = result {
                let _ = this.update(cx, |app, cx| {
                    app.apply_dm_read_states(&friend, rows);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// READY 表明存在无法补发的事件缺口：刷新结构，并重新拉取当前会话最近一页消息。
    fn resync_after_gap(&mut self, cx: &mut Context<Self>) {
        self.refresh_structure(cx);
        match self.view_mode {
            ViewMode::Server => {
                let key = self.active_key();
                let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
                    return;
                };
                let Some(net) = self.net.clone() else {
                    return;
                };
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute_as::<PageDto<MessageDto>>(
                            api::messages(&channel_id, None, 50),
                            true,
                        )
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Ok(page) = result {
                            app.apply_recent_page(&key, page);
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            ViewMode::DirectMessage => {
                let Some(friend) = self.active_dm.clone() else {
                    return;
                };
                let Some(dm_id) = self.remote.dms.get(&friend).cloned() else {
                    return;
                };
                let Some(net) = self.net.clone() else {
                    return;
                };
                cx.spawn(async move |this, cx| {
                    let result = net
                        .execute_as::<PageDto<crate::net::dto::DmMessageDto>>(
                            api::dm_messages(&dm_id, None, 50),
                            true,
                        )
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let Ok(page) = result {
                            app.apply_recent_dm_page(&friend, page);
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            _ => {}
        }
    }

    /// 用服务端最近一页替换本地「最近窗口」，保留更早历史与未确认的乐观消息。
    fn apply_recent_page(&mut self, key: &str, page: PageDto<MessageDto>) {
        let incoming: Vec<Message> = page
            .items
            .iter()
            .map(|dto| {
                let mut message = hydrate::message_from(dto);
                if dto.author.id == self.remote.me_id {
                    message.author = "你";
                }
                message
            })
            .collect();
        let mut existing = self.messages.remove(key).unwrap_or_default();
        merge_recent_messages(&mut existing, incoming);
        self.messages.insert(key.to_string(), existing);
        self.has_more_messages.insert(key.to_string(), page.has_more);
    }

    fn apply_recent_dm_page(&mut self, friend: &str, page: PageDto<crate::net::dto::DmMessageDto>) {
        let incoming: Vec<Message> = page
            .items
            .iter()
            .map(|dto| {
                let mut message = hydrate::dm_message_from(dto);
                if dto.author.id == self.remote.me_id {
                    message.author = "你";
                }
                message
            })
            .collect();
        let mut existing = self.dm_messages.remove(friend).unwrap_or_default();
        merge_recent_messages(&mut existing, incoming);
        self.dm_messages.insert(friend.to_string(), existing);
    }

    fn ensure_channel_loaded(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || self.view_mode != ViewMode::Server {
            return;
        }
        let key = self.active_key();
        if self.loaded_channels.contains(&key) {
            return;
        }
        let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.loaded_channels.insert(key.clone());
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<PageDto<MessageDto>>(api::messages(&channel_id, None, 50), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(page) => {
                        let mut incoming: Vec<Message> = page
                            .items
                            .iter()
                            .map(|dto| {
                                let mut message = hydrate::message_from(dto);
                                if dto.author.id == app.remote.me_id {
                                    message.author = "你";
                                }
                                message
                            })
                            .collect();
                        let mut existing = app.messages.remove(&key).unwrap_or_default();
                        for message in incoming.drain(..) {
                            if !message.id.is_empty()
                                && let Some(index) =
                                    existing.iter().position(|item| item.id == message.id)
                            {
                                existing[index] = message;
                            } else {
                                existing.push(message);
                            }
                        }
                        existing.sort_by(|a, b| a.id.cmp(&b.id));
                        app.has_more_messages.insert(key.clone(), page.has_more);
                        app.messages.insert(key, existing);
                        app.position_after_open(cx);
                        app.refresh_channel_read_states(cx);
                    }
                    Err(error) => {
                        app.loaded_channels.remove(&key);
                        app.automod_notice = Some(format!("加载消息失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn start_event_loop(&mut self, rx: Receiver<NetEvent>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            while let Ok(event) = rx.recv().await {
                let _ = this.update(cx, |app, cx| app.handle_net_event(event, cx));
            }
        })
        .detach();
    }

    fn start_gateway(&mut self, cx: &mut Context<Self>) {
        self.stop_gateway();
        let Some(net) = self.net.clone() else {
            return;
        };
        if !net.is_logged_in() {
            return;
        }
        self.gateway = Some(WsClient::start(
            net.config().clone(),
            net.session(),
            self.gateway_tx.clone(),
            self.last_event_id.clone(),
        ));
        cx.notify();
    }

    fn stop_gateway(&mut self) {
        if let Some(mut gateway) = self.gateway.take() {
            gateway.stop();
        }
        self.gateway_connected = false;
    }

    fn refresh_for_gateway(&mut self, cx: &mut Context<Self>) {
        if self.auth_status != AuthStatus::Ready {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.refresh().await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.gateway_retry_attempt = 0;
                        app.gateway_retry_scheduled = false;
                        app.start_gateway(cx);
                    }
                    Err(error) if should_logout_on_refresh_error(&error) => {
                        app.gateway_retry_attempt = 0;
                        app.gateway_retry_scheduled = false;
                        app.logout(cx);
                    }
                    Err(error) => {
                        // 网络/超时/5xx 只影响实时连接，不能清掉本地登录态。
                        app.automod_notice = Some(format!(
                            "实时连接暂不可用：{}",
                            error.user_message()
                        ));
                        app.schedule_gateway_retry(cx);
                    }
                }
            });
        })
        .detach();
    }

    /// 刷新失败后的退避重试：2s → 4s → 8s → 16s → 30s（封顶）。
    fn schedule_gateway_retry(&mut self, cx: &mut Context<Self>) {
        if self.gateway_retry_scheduled || self.auth_status != AuthStatus::Ready {
            return;
        }
        self.gateway_retry_scheduled = true;
        self.gateway_retry_attempt = self.gateway_retry_attempt.saturating_add(1);
        let delay = std::time::Duration::from_secs(gateway_retry_delay_secs(
            self.gateway_retry_attempt,
        ));
        self.automod_notice = Some(format!(
            "实时连接暂不可用，{} 秒后重试",
            delay.as_secs()
        ));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |app, cx| {
                app.gateway_retry_scheduled = false;
                if app.auth_status == AuthStatus::Ready {
                    app.refresh_for_gateway(cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn handle_net_event(&mut self, event: NetEvent, cx: &mut Context<Self>) {
        match event {
            NetEvent::Connected => {
                self.gateway_connected = true;
                self.gateway_retry_attempt = 0;
                self.gateway_retry_scheduled = false;
                cx.notify();
            }
            NetEvent::Disconnected { reason } => {
                self.gateway_connected = false;
                if reason.contains("4001") || reason.to_ascii_lowercase().contains("unauthorized") {
                    self.refresh_for_gateway(cx);
                }
                cx.notify();
            }
            NetEvent::NeedAuth => self.refresh_for_gateway(cx),
            NetEvent::Gateway { event, id, data } => {
                if crate::net::ws::is_duplicate(self.last_event_id.as_deref(), &id) {
                    return;
                }
                if !id.is_empty() {
                    self.last_event_id = Some(id);
                }
                if event == "READY" {
                    self.gateway_connected = true;
                    // 断线重连后校准语音房间：在线成员可能已变化，必要时重新加入
                    self.resync_voice(cx);
                    // 服务端无法用事件补齐（游标过期 / 积压过多）时，主动重拉结构与会话消息。
                    if data.get("gap").and_then(|value| value.as_bool()) == Some(true)
                        && self.is_online()
                    {
                        self.resync_after_gap(cx);
                    }
                    cx.notify();
                    return;
                }
                self.apply_gateway_event(&event, &data, cx);
            }
        }
    }

    fn apply_gateway_event(&mut self, event: &str, data: &serde_json::Value, cx: &mut Context<Self>) {
        match event {
            "MESSAGE_CREATE" => {
                if let Some(dm_id) = data.get("dm_id").and_then(|value| value.as_str()) {
                    if let Ok(dto) = serde_json::from_value::<crate::net::dto::DmMessageDto>(data.clone()) {
                        let active = self.view_mode == ViewMode::DirectMessage
                            && self
                                .remote
                                .dms
                                .iter()
                                .any(|(friend, id)| {
                                    id == dm_id && Some(friend.as_str()) == self.active_dm.as_deref()
                                });
                        let at_bottom = self.is_at_bottom();
                        self.insert_dm_message(dm_id, &dto);
                        if active {
                            if at_bottom {
                                self.mark_current_dm_read(cx);
                            } else if let Some(friend) = self.active_dm.clone() {
                                self.bump_dm_unread(&friend);
                            }
                        }
                    }
                } else if let Ok(dto) = serde_json::from_value::<MessageDto>(data.clone())
                    && let Some(key) = self.channel_key_for_id(&dto.channel_id)
                {
                    let current = self.view_mode == ViewMode::Server && key == self.session_key();
                    let at_bottom = self.is_at_bottom();
                    self.insert_message(&key, &dto);
                    if current {
                        if at_bottom {
                            self.mark_current_channel_read(cx);
                        } else {
                            self.bump_channel_unread(&key);
                        }
                    } else if self.channel_notify(&key) != NotifyLevel::Nothing {
                        self.bump_channel_unread(&key);
                    }
                }
            }
            "GROUP_DM_CREATE" => {
                if let Ok(group) =
                    serde_json::from_value::<crate::net::dto::GroupDmDto>(data.clone())
                {
                    if let Some(existing) =
                        self.group_dms.iter_mut().find(|item| item.id == group.id)
                    {
                        *existing = group;
                    } else {
                        self.group_dms.insert(0, group);
                    }
                    cx.notify();
                }
            }
            "GROUP_DM_UPDATE" => {
                if let Ok(group) =
                    serde_json::from_value::<crate::net::dto::GroupDmDto>(data.clone())
                {
                    if let Some(existing) =
                        self.group_dms.iter_mut().find(|item| item.id == group.id)
                    {
                        *existing = group;
                    } else {
                        self.group_dms.insert(0, group);
                    }
                    cx.notify();
                }
            }
            "GROUP_DM_REMOVE" => {
                if let Some(group_id) = data.get("id").and_then(|value| value.as_str()) {
                    self.group_dms.retain(|group| group.id != group_id);
                    self.group_messages.remove(group_id);
                    self.group_has_more.remove(group_id);
                    if self.active_group.as_deref() == Some(group_id) {
                        self.active_group = None;
                        self.active_dm = None;
                        self.show_group_info = false;
                        self.view_mode = ViewMode::Friends;
                    }
                    cx.notify();
                }
            }
            "GROUP_DM_MESSAGE_CREATE" => {
                if let Ok(dto) =
                    serde_json::from_value::<crate::net::dto::GroupMessageDto>(data.clone())
                {
                    let group_id = dto.group_id.clone();
                    let mut message = hydrate::group_message_from(&dto);
                    let mine = dto.author.id == self.remote.me_id;
                    if mine {
                        message.author = "你";
                    }
                    let list = self.group_messages.entry(group_id.clone()).or_default();
                    merge_message(list, message);
                    hydrate::resolve_reply_refs(list);
                    if self.active_group.as_deref() == Some(group_id.as_str())
                        && self.view_mode == ViewMode::DirectMessage
                    {
                        if self.is_at_bottom() {
                            self.mark_group_read(group_id, cx);
                        }
                    } else {
                        self.refresh_group_summary(group_id, cx);
                    }
                    cx.notify();
                }
            }
            "GROUP_CALL_START" | "GROUP_CALL_UPDATE" | "GROUP_CALL_END" => {
                if let Ok(call) =
                    serde_json::from_value::<crate::net::dto::GroupCallDto>(data.clone())
                {
                    if self.active_group.as_deref() == Some(call.group_id.as_str()) {
                        if call.state == "active" {
                            if let Some(me) = call
                                .participants
                                .iter()
                                .find(|member| member.id == self.remote.me_id)
                                && me.muted
                                && self.mic_on
                            {
                                self.mic_on = false;
                                if let Some(handle) = &self.voice_handle {
                                    let _ = handle
                                        .commands
                                        .send_blocking(crate::voice::VoiceCommand::SetMic(false));
                                }
                            }
                            self.group_call = Some(call);
                        } else {
                            self.group_call = None;
                            if self.group_call_connected {
                                self.stop_group_voice();
                            }
                        }
                    } else if event == "GROUP_CALL_START"
                        && call.state == "active"
                        && call.started_by != self.remote.me_id
                        && self.group_dms.iter().any(|group| group.id == call.group_id)
                    {
                        let invite_id = call.id.clone();
                        self.group_call_invite = Some(call);
                        if self.group_invite_ring.is_none() && !self.dnd_active() {
                            self.group_invite_ring =
                                Some(crate::ui::sound::CallRing::start(0.7));
                        }
                        self.start_group_invite_countdown(invite_id, cx);
                    } else if event == "GROUP_CALL_UPDATE" {
                        if let Some(invite) = self.group_call_invite.as_mut()
                            && invite.id == call.id
                        {
                            *invite = call;
                        }
                    } else if event == "GROUP_CALL_END" {
                        if self
                            .group_call_invite
                            .as_ref()
                            .is_some_and(|invite| invite.id == call.id)
                        {
                            self.group_call_invite = None;
                            self.group_invite_ring = None;
                        }
                    }
                    cx.notify();
                }
            }
            "GROUP_CALL_KICKED" => {
                if data.get("user_id").and_then(|value| value.as_str())
                    == Some(self.remote.me_id.as_str())
                    && self.active_group.as_deref()
                        == data.get("group_id").and_then(|value| value.as_str())
                {
                    self.stop_group_voice();
                    self.group_call = None;
                    self.automod_notice = Some("你已被移出群通话".into());
                    cx.notify();
                }
            }
            "GROUP_DM_MESSAGE_UPDATE" => {
                if let Some(message) = data.get("message")
                    && let Ok(dto) = serde_json::from_value::<
                        crate::net::dto::GroupMessageDto,
                    >(message.clone())
                {
                    let group_id = dto.group_id.clone();
                    let mut converted = hydrate::group_message_from(&dto);
                    if dto.author.id == self.remote.me_id {
                        converted.author = "你";
                    }
                    if let Some(list) = self.group_messages.get_mut(&group_id)
                        && let Some(existing) =
                            list.iter_mut().find(|item| item.id == converted.id)
                    {
                        let previous = existing.text.clone();
                        converted.edit_history = existing.edit_history.clone();
                        if converted.edited
                            && previous != converted.text
                            && !converted
                                .edit_history
                                .iter()
                                .any(|revision| revision.text == previous)
                        {
                            converted.edit_history.push(EditRevision {
                                text: previous,
                                time: existing.time,
                            });
                        }
                        *existing = converted;
                    }
                    cx.notify();
                }
            }
            "GROUP_DM_MESSAGE_DELETE" => {
                if let Some(id) = data.get("id").and_then(|value| value.as_str()) {
                    for list in self.group_messages.values_mut() {
                        list.retain(|message| message.id != id);
                    }
                    cx.notify();
                }
            }
            "MESSAGE_UPDATE" => {
                if let Some(message) = data.get("message") {
                    if message.get("dm_id").is_some() {
                        if let Ok(dto) = serde_json::from_value::<crate::net::dto::DmMessageDto>(
                            message.clone(),
                        ) {
                            self.update_dm_message(&dto);
                        }
                    } else if let Ok(dto) =
                        serde_json::from_value::<MessageDto>(message.clone())
                    {
                        self.replace_message(&dto);
                    }
                }
            }
            "MESSAGE_DELETE" => {
                if let Some(id) = data.get("id").and_then(|value| value.as_str()) {
                    for messages in self.messages.values_mut() {
                        messages.retain(|message| message.id != id);
                    }
                    for messages in self.dm_messages.values_mut() {
                        messages.retain(|message| message.id != id);
                    }
                    self.close_thread_if_deleted(id);
                }
            }
            "MESSAGE_REACTION_ADD" | "MESSAGE_REACTION_REMOVE" => {
                let Some(message_id) = data.get("message_id").and_then(|value| value.as_str()) else {
                    return;
                };
                let Some(emoji) = data.get("emoji").and_then(|value| value.as_str()) else {
                    return;
                };
                let by_me = data
                    .get("user_id")
                    .and_then(|value| value.as_str())
                    .is_some_and(|user_id| user_id == self.remote.me_id);
                let add = event == "MESSAGE_REACTION_ADD";
                for messages in self.messages.values_mut() {
                    if let Some(message) = messages.iter_mut().find(|message| message.id == message_id) {
                        apply_reaction(message, emoji, add, by_me);
                    }
                }
                for messages in self.dm_messages.values_mut() {
                    if let Some(message) = messages.iter_mut().find(|message| message.id == message_id) {
                        apply_reaction(message, emoji, add, by_me);
                    }
                }
                for messages in self.group_messages.values_mut() {
                    if let Some(message) = messages.iter_mut().find(|message| message.id == message_id) {
                        apply_reaction(message, emoji, add, by_me);
                    }
                }
            }
            "TYPING_START" => {
                let channel_id = data.get("channel_id").and_then(|value| value.as_str());
                let dm_id = data.get("dm_id").and_then(|value| value.as_str());
                let group_id = data.get("group_id").and_then(|value| value.as_str());
                let active = self.remote.channels.get(&self.active_key()).map(String::as_str);
                let active_dm = self
                    .active_dm
                    .as_ref()
                    .and_then(|friend| self.remote.dms.get(friend))
                    .map(String::as_str);
                let in_channel = channel_id.is_some() && channel_id == active;
                let in_dm = dm_id.is_some() && dm_id == active_dm;
                let in_group =
                    group_id.is_some() && group_id == self.active_group.as_deref();
                if in_channel || in_dm || in_group {
                    let user_id = data.get("user_id").and_then(|value| value.as_str()).unwrap_or("");
                    if user_id == self.remote.me_id {
                        return;
                    }
                    let name = self
                        .members
                        .iter()
                        .find(|member| {
                            self.remote
                                .members
                                .get(&format!(
                                    "{}/{}",
                                    self.servers[self.active_server].name, member.name
                                ))
                                .map(String::as_str)
                                == Some(user_id)
                        })
                        .map(|member| member.display().to_string())
                        .or_else(|| {
                            data.get("name")
                                .and_then(|value| value.as_str())
                                .map(str::to_string)
                        })
                        .unwrap_or_else(|| "有人".into());
                    self.show_typing(name, cx);
                }
            }
            "CALL_RING" => {
                if let Some(call_id) = data.get("id").and_then(|value| value.as_str()) {
                    let caller = data.get("caller").cloned().unwrap_or_default();
                    let friend = caller
                        .get("display_name")
                        .and_then(|value| value.as_str())
                        .unwrap_or("来电")
                        .to_string();
                    let color = caller
                        .get("avatar_color")
                        .and_then(|value| value.as_u64())
                        .unwrap_or(0x5865f2) as u32;
                    let auto_accept =
                        std::env::var("DISCORD_DM_CALL_AUTO").ok().as_deref() == Some("answer");
                    self.call_ring = Some(crate::ui::sound::CallRing::start(0.7));
                    // Dock 图标跳动提示（不抢焦点）
                    let entity_id = cx.entity_id();
                    cx.with_window(entity_id, |window, _| window.request_attention());
                    self.dm_call = Some(DmCall {
                        friend,
                        color,
                        online: true,
                        incoming: true,
                        mode: if data.get("kind").and_then(|value| value.as_str()) == Some("video") {
                            CallMode::Video
                        } else {
                            CallMode::Voice
                        },
                        connected: false,
                        mic_on: self.mic_on,
                        camera_on: false,
                        screen_sharing: false,
                        call_id: Some(call_id.to_string()),
                    });
                    if auto_accept {
                        self.connect_dm_call(cx);
                    }
                }
            }
            "CALL_ACCEPT" => {
                self.call_ring = None;
                if let Some(call) = self.dm_call.as_mut()
                    && call.call_id.as_deref()
                        == data.get("id").and_then(|value| value.as_str())
                {
                    call.connected = true;
                }
            }
            "CALL_DECLINE" | "CALL_END" => {
                self.call_ring = None;
                if self.dm_call.as_ref().and_then(|call| call.call_id.as_deref())
                    == data.get("id").and_then(|value| value.as_str())
                {
                    let outcome = self
                        .dm_call
                        .as_ref()
                        .map(|call| {
                            if call.connected {
                                "connected"
                            } else if call.incoming {
                                "missed"
                            } else {
                                "cancelled"
                            }
                        })
                        .unwrap_or("cancelled");
                    if outcome == "missed"
                        && let Some(call) = &self.dm_call
                    {
                        self.automod_notice = Some(format!("未接来电：{}", call.friend));
                    }
                    self.record_call(outcome);
                }
                if self.dm_call.as_ref().and_then(|call| call.call_id.as_deref())
                    == data.get("id").and_then(|value| value.as_str())
                {
                    self.dm_call = None;
                    self.screen_paused = false;
                    self.screen_target_last = None;
                }
            }
            "NOTIFICATION_CREATE" | "NOTIFICATION_UPDATE" => {
                if let Some(net) = self.net.clone() {
                    cx.spawn(async move |this, cx| {
                        let result = net
                            .execute_as::<crate::net::dto::NotificationPageDto>(api::notifications(), true)
                            .await;
                        let _ = this.update(cx, |app, cx| {
                            if let Ok(page) = result {
                                app.notification_has_more = page.has_more;
                                app.ingest_backend_notifications(page.items);
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                }
            }
            "BOOKMARK_UPDATE" => {
                self.refresh_structure(cx);
            }
            "VOICE_STATE_UPDATE" => {
                let room = data.get("room").and_then(|value| value.as_str());
                if room.is_some() && room == self.voice_room.as_deref() {
                    let previous: HashMap<String, (bool, bool)> = self
                        .voice_participants
                        .iter()
                        .filter(|participant| !participant.user_id.is_empty())
                        .map(|participant| {
                            (
                                participant.user_id.clone(),
                                (participant.screen, participant.camera),
                            )
                        })
                        .collect();
                    let moderated_user = data
                        .pointer("/moderated/user_id")
                        .and_then(|value| value.as_str())
                        .unwrap_or("")
                        .to_string();
                    let moderated_action = data
                        .pointer("/moderated/action")
                        .and_then(|value| value.as_str())
                        .unwrap_or("")
                        .to_string();
                    if let Some(participants) = data.get("participants").and_then(|value| value.as_array()) {
                        self.voice_participants.clear();
                        let mut self_mic = None;
                        for participant in participants {
                            let name = participant
                                .get("name")
                                .and_then(|value| value.as_str())
                                .unwrap_or("成员");
                            let color = participant
                                .get("color")
                                .and_then(|value| value.as_u64())
                                .unwrap_or(0x808080) as u32;
                            let mic = participant.get("mic").and_then(|value| value.as_bool()).unwrap_or(true);
                            let user_id = participant
                                .get("user_id")
                                .and_then(|value| value.as_str())
                                .unwrap_or("")
                                .to_string();
                            let camera = participant
                                .get("camera")
                                .and_then(|value| value.as_bool())
                                .unwrap_or(false);
                            let screen = participant
                                .get("screen")
                                .and_then(|value| value.as_bool())
                                .unwrap_or(false);
                            if !self.remote.me_id.is_empty()
                                && user_id == self.remote.me_id
                            {
                                self_mic = Some(mic);
                            }
                            self.voice_participants.push(VoiceParticipant {
                                user_id,
                                name: crate::data::persist::leak(name.to_string()),
                                color,
                                muted: !mic,
                                camera,
                                screen,
                            });
                        }
                        if self_mic == Some(false) && self.mic_on {
                            self.mic_on = false;
                            if let Some(handle) = &self.voice_handle {
                                let _ = handle
                                    .commands
                                    .send_blocking(crate::voice::VoiceCommand::SetMic(false));
                            }
                        }
                        if !moderated_user.is_empty()
                            && moderated_user == self.remote.me_id
                        {
                            match moderated_action.as_str() {
                                "camera_off" => {
                                    self.voice_camera_on = false;
                                    if let Some(handle) = &self.voice_handle {
                                        let _ = handle.commands.send_blocking(
                                            crate::voice::VoiceCommand::SetCamera(false),
                                        );
                                    }
                                    self.video_frames
                                        .remove(&("你".to_string(), "camera".to_string()));
                                    self.voice_camera_actual = None;
                                    if self.video_focus.as_ref()
                                        == Some(&("你".to_string(), "camera".to_string()))
                                    {
                                        self.video_focus = None;
                                    }
                                }
                                "screen_off" => {
                                    if self.voice_screen_on || self.screen_paused {
                                        self.stop_screen_share(cx);
                                    }
                                }
                                "remove" => self.leave_voice(cx),
                                _ => {}
                            }
                        }
                        let mut share_started = None;
                        let mut share_stopped = None;
                        let mut camera_started = None;
                        for participant in &self.voice_participants {
                            if participant.user_id == self.remote.me_id {
                                continue;
                            }
                            let Some((was_screen, was_camera)) =
                                previous.get(&participant.user_id)
                            else {
                                continue;
                            };
                            if participant.screen && !was_screen {
                                share_started = Some(participant.name.to_string());
                            } else if !participant.screen && *was_screen {
                                share_stopped = Some(participant.name.to_string());
                            }
                            if participant.camera && !was_camera {
                                camera_started = Some(participant.name.to_string());
                            }
                        }
                        if let Some(name) = share_started {
                            self.voice_notice = Some(format!("{name} 开始共享屏幕"));
                            self.show_voice_room = true;
                        } else if let Some(name) = share_stopped {
                            self.voice_notice = Some(format!("{name} 停止了共享"));
                        } else if let Some(name) = camera_started {
                            self.voice_notice = Some(format!("{name} 开启了摄像头"));
                        }
                        cx.notify();
                    }
                }
            }
            "CHANNEL_READ" => {
                if let Some(channel_id) = data.get("channel_id").and_then(|value| value.as_str())
                    && let Some(key) = self.channel_key_for_id(channel_id)
                {
                    if let Some(last) = data.get("last_read_message_id").and_then(|value| value.as_str()) {
                        self.last_read_ids.insert(key.clone(), last.to_string());
                    }
                    self.clear_channel_unread(&key);
                    cx.notify();
                }
            }
            "READ_RECEIPT" => {
                if let (Some(channel_id), Some(user_id)) = (
                    data.get("channel_id").and_then(|value| value.as_str()),
                    data.get("user_id").and_then(|value| value.as_str()),
                ) && user_id != self.remote.me_id
                    && self.view_mode == ViewMode::Server
                    && self
                        .remote
                        .channels
                        .get(&self.active_key())
                        .map(String::as_str)
                        == Some(channel_id)
                {
                    self.refresh_channel_read_states(cx);
                }
            }
            "DM_READ_RECEIPT" => {
                if let (Some(dm_id), Some(user_id)) = (
                    data.get("dm_id").and_then(|value| value.as_str()),
                    data.get("user_id").and_then(|value| value.as_str()),
                ) && user_id != self.remote.me_id
                    && self.view_mode == ViewMode::DirectMessage
                    && self
                        .active_dm
                        .as_ref()
                        .and_then(|friend| self.remote.dms.get(friend))
                        .map(String::as_str)
                        == Some(dm_id)
                {
                    self.refresh_dm_read_states(cx);
                }
            }
            "DM_READ" => {
                if let Some(dm_id) = data.get("dm_id").and_then(|value| value.as_str()) {
                    // 优先用会话里的显示名，保证与 session_key（dm:显示名）一致。
                    let friend = self
                        .dm_conversations
                        .iter()
                        .find(|conversation| {
                            self.remote
                                .dms
                                .get(conversation.friend)
                                .map(String::as_str)
                                == Some(dm_id)
                        })
                        .map(|conversation| conversation.friend.to_string())
                        .or_else(|| {
                            self.remote
                                .dms
                                .iter()
                                .find(|(_, id)| id.as_str() == dm_id)
                                .map(|(name, _)| name.clone())
                        });
                    if let Some(friend) = friend {
                        if let Some(last) = data
                            .get("last_read_message_id")
                            .and_then(|value| value.as_str())
                        {
                            self.last_read_ids
                                .insert(format!("dm:{friend}"), last.to_string());
                        }
                        if let Some(conversation) = self
                            .dm_conversations
                            .iter_mut()
                            .find(|conversation| conversation.friend == friend)
                        {
                            conversation.unread = 0;
                        }
                        cx.notify();
                    }
                }
            }
            "DRAFT_UPDATE" => {
                let Some(scope) = data.get("scope").and_then(|value| value.as_str()) else {
                    return;
                };
                let Some(key) = self.session_key_for_scope(scope) else {
                    return;
                };
                if key == self.current_session {
                    return;
                }
                if data.get("cleared").and_then(|value| value.as_bool()) == Some(true) {
                    self.drafts.remove(&key);
                } else {
                    let text = data
                        .get("content")
                        .and_then(|value| value.as_str())
                        .unwrap_or("")
                        .to_string();
                    if text.trim().is_empty() {
                        self.drafts.remove(&key);
                    } else {
                        self.drafts.insert(
                            key,
                            MessageDraft {
                                text,
                                attachment: None,
                            },
                        );
                    }
                }
                cx.notify();
            }
            "POLL_UPDATE" => {
                let Some(poll_id) = data.get("id").and_then(|value| value.as_str()) else {
                    return;
                };
                for messages in self.messages.values_mut() {
                    if let Some(message) = messages
                        .iter_mut()
                        .find(|message| message.poll.as_ref().is_some_and(|poll| poll.id == poll_id))
                        && let Some(poll) = data.get("poll")
                    {
                        update_poll(message, poll);
                    }
                }
            }
            "THREAD_CREATE" | "THREAD_UPDATE" => {
                if let (Some(thread_id), Some(count)) = (
                    data.get("id").and_then(|value| value.as_str()),
                    data.get("reply_count").and_then(|value| value.as_u64()),
                ) {
                    for list in self.threads.values_mut() {
                        if let Some(thread) = list
                            .iter_mut()
                            .find(|thread| thread.id == thread_id)
                        {
                            thread.replies.resize(count as usize, ThreadReply::new("你", "刚刚", String::new(), 0x808080));
                        }
                    }
                }
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE" | "CHANNEL_DELETE"
            | "CATEGORY_CREATE" | "CATEGORY_UPDATE" | "CATEGORY_DELETE"
            | "SERVER_UPDATE" | "MEMBER_JOIN" | "MEMBER_LEAVE" | "MEMBER_UPDATE"
            | "ROLE_CREATE" | "ROLE_UPDATE" | "ROLE_DELETE" | "PERMISSIONS_UPDATE"
            | "FRIEND_REQUEST_CREATE" | "FRIEND_REQUEST_ACCEPT" | "FRIEND_REQUEST_REJECT"
            | "FRIEND_REQUEST_DELETE" | "FRIEND_GROUP_CREATE" | "FRIEND_GROUP_UPDATE"
            | "FRIEND_GROUP_DELETE" | "DM_CREATE" | "INVITE_CREATE" | "INVITE_DELETE"
            | "FORUM_POST_CREATE" | "FORUM_POST_UPDATE" | "FORUM_POST_DELETE"
            | "FORUM_REPLY_CREATE" | "FORUM_REPLY_DELETE"
            | "AUTOMOD_RULE_CREATE" | "AUTOMOD_RULE_UPDATE" | "AUTOMOD_RULE_DELETE" => {
                self.refresh_structure(cx);
            }
            "PRESENCE_UPDATE" => {
                if let Some(user_id) = data.get("user_id").and_then(|value| value.as_str()) {
                    let status = data
                        .get("status")
                        .and_then(|value| value.as_str())
                        .unwrap_or("offline");
                    let online = !matches!(status, "offline" | "invisible");
                    let server_name = self
                        .servers
                        .get(self.active_server)
                        .map(|server| server.name.clone())
                        .unwrap_or_default();
                    let custom_status = data
                        .get("custom_status")
                        .and_then(|value| value.as_str())
                        .unwrap_or("");
                    for member in &mut self.members {
                        let key = format!("{server_name}/{}", member.name);
                        if self.remote.members.get(&key).map(String::as_str) == Some(user_id) {
                            member.online = online;
                            member.custom_status =
                                crate::data::persist::leak(custom_status.to_string());
                        }
                    }
                    for friend in &mut self.friends {
                        if self.remote.friends.get(friend.name).map(String::as_str) == Some(user_id) {
                            friend.online = online;
                            friend.activity =
                                crate::data::persist::leak(custom_status.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn channel_key_for_id(&self, channel_id: &str) -> Option<String> {
        self.remote
            .channels
            .iter()
            .find(|(_, id)| id.as_str() == channel_id)
            .map(|(key, _)| key.clone())
    }

    fn insert_message(&mut self, key: &str, dto: &MessageDto) {
        let mut message = hydrate::message_from(dto);
        let mine = dto.author.id == self.remote.me_id;
        if mine {
            message.author = "你";
        }
        if !mine && self.should_alert(key, &dto.content, None) {
            if self.notification_sound {
                crate::ui::sound::play_message(self.output_volume as f32 / 100.0 * 0.7);
            }
            self.maybe_desktop_notify(
            &key.replace('/', " · "),
            &dto.msg_type,
            &dto.content,
            Some(&format!("channel:{}", dto.channel_id)),
        );
        }
        self.upsert_message(key, message);
    }

    /// 是否应该提醒这条消息：受免打扰、频道级别、当前会话影响（与音效开关无关）。
    fn should_alert(&self, key: &str, content: &str, dm_friend: Option<&str>) -> bool {
        if self.dnd_active() {
            return false;
        }
        if let Some(friend) = dm_friend {
            return !(self.view_mode == ViewMode::DirectMessage
                && self.active_dm.as_deref() == Some(friend));
        }
        if self.view_mode == ViewMode::Server && self.session_key() == key {
            return false;
        }
        let mentioned = content.contains(&format!("@{}", self.me.username))
            || content.contains(&format!("@{}", self.me.display_name));
        match self.channel_notify(key) {
            NotifyLevel::Nothing => false,
            NotifyLevel::Mentions => mentioned,
            NotifyLevel::All | NotifyLevel::Inherit => true,
        }
    }

    /// 系统通知：受「系统通知」「桌面通知」开关与免打扰控制。
    /// 有 terminal-notifier 时携带点击深链，点击后跳转到对应频道/私信。
    fn maybe_desktop_notify(
        &self,
        title: &str,
        msg_type: &str,
        content: &str,
        target: Option<&str>,
    ) {
        if !self.desktop_notifications || !self.notifications_on {
            return;
        }
        let body = notification_preview(msg_type, content);
        if let (Some(notifier), Some(helper), Some(target), Some(dir)) =
            (&self.notifier, &self.jump_helper, target, &self.jump_dir)
        {
            let command = format!(
                "\"{}\" \"{}\" \"{}\"",
                helper.display(),
                target,
                dir.display()
            );
            let _ = std::process::Command::new(notifier)
                .arg("-title")
                .arg(title)
                .arg("-message")
                .arg(&body)
                .arg("-group")
                .arg(target)
                .arg("-execute")
                .arg(command)
                .spawn();
            return;
        }
        send_desktop_notification(title, &body);
    }

    /// 频道通知级别（找不到时按 All）。
    fn channel_notify(&self, key: &str) -> NotifyLevel {
        let Some((server_name, channel_name)) = key.split_once('/') else {
            return NotifyLevel::All;
        };
        self.servers
            .iter()
            .find(|server| server.name == server_name)
            .and_then(|server| {
                server
                    .categories
                    .iter()
                    .flat_map(|category| category.channels.iter())
                    .find(|channel| channel.name == channel_name)
            })
            .map(|channel| channel.notify)
            .unwrap_or(NotifyLevel::All)
    }

    fn upsert_message(&mut self, key: &str, message: Message) {
        let at_bottom = self.is_at_bottom();
        let list = self.messages.entry(key.to_string()).or_default();
        merge_message(list, message);
        if trim_history(list, MESSAGE_HISTORY_CAP) && at_bottom {
            self.has_more_messages.insert(key.to_string(), true);
            self.chat_list.scroll_to_end();
        }
    }

    fn replace_message(&mut self, dto: &MessageDto) {
        let mut message = hydrate::message_from(dto);
        if dto.author.id == self.remote.me_id {
            message.author = "你";
        }
        let active = self.session_key();
        let searching = !self.search_query.trim().is_empty();
        for (key, list) in self.messages.iter_mut() {
            if let Some(index) = list.iter().position(|item| item.id == message.id) {
                list[index] = message;
                if key == &active && !searching {
                    self.chat_list.remeasure_items(index..index + 1);
                }
                return;
            }
        }
    }

    /// 私信消息更新（编辑 / 链接预览）：只替换已有列表项，不增加未读。
    fn update_dm_message(&mut self, dto: &crate::net::dto::DmMessageDto) {
        let Some(friend) = self
            .remote
            .dms
            .iter()
            .find(|(_, id)| id.as_str() == dto.dm_id)
            .map(|(name, _)| name.clone())
        else {
            return;
        };
        let Some(list) = self.dm_messages.get_mut(&friend) else {
            return;
        };
        let mut message = hydrate::dm_message_from(dto);
        if dto.author.id == self.remote.me_id {
            message.author = "你";
        }
        merge_message(list, message);
        if let Some(index) = list.iter().position(|item| item.id == dto.id)
            && self.search_query.trim().is_empty()
        {
            self.chat_list.remeasure_items(index..index + 1);
        }
    }

    fn insert_dm_message(&mut self, dm_id: &str, dto: &crate::net::dto::DmMessageDto) {
        let Some(friend) = self
            .remote
            .dms
            .iter()
            .find(|(_, id)| id.as_str() == dm_id)
            .map(|(name, _)| name.clone())
        else {
            if self.pending_dm_messages.len() < 50 {
                self.pending_dm_messages.push((dm_id.to_string(), dto.clone()));
            }
            return;
        };
        let mut message = hydrate::dm_message_from(dto);
        let mine = dto.author.id == self.remote.me_id;
        if mine {
            message.author = "你";
        } else if self.should_alert("", &dto.content, Some(friend.as_str())) {
            if self.notification_sound {
                crate::ui::sound::play_message(self.output_volume as f32 / 100.0 * 0.7);
            }
            self.maybe_desktop_notify(
                &format!("@{friend}"),
                &dto.msg_type,
                &dto.content,
                Some(&format!("dm:{dm_id}")),
            );
        }
        let at_bottom = self.is_at_bottom();
        let list = self.dm_messages.entry(friend.clone()).or_default();
        merge_message(list, message);
        if trim_history(list, MESSAGE_HISTORY_CAP) && at_bottom {
            self.dm_has_more.insert(friend.clone(), true);
            self.chat_list.scroll_to_end();
        }
        hydrate::resolve_reply_refs(list);
        if let Some(conversation) = self
            .dm_conversations
            .iter_mut()
            .find(|conversation| conversation.friend == friend)
        {
            conversation.preview = Box::leak(dto.content.clone().into_boxed_str());
            if self.active_dm.as_deref() != Some(friend.as_str()) && dto.author.id != self.remote.me_id {
                conversation.unread += 1;
            }
        }
    }

    fn close_thread_if_deleted(&mut self, _message_id: &str) {}

    fn ensure_dm_loaded(&mut self, friend: String, cx: &mut Context<Self>) {
        if !self.is_online() || self.loaded_dms.contains(&friend) {
            return;
        }
        let Some(dm_id) = self.remote.dms.get(&friend).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        self.loaded_dms.insert(friend.clone());
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<PageDto<crate::net::dto::DmMessageDto>>(
                    api::dm_messages(&dm_id, None, 50),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(page) => {
                    let mut messages: Vec<Message> = page
                        .items
                        .iter()
                        .map(|dto| {
                            let mut message = hydrate::dm_message_from(dto);
                            if dto.author.id == app.remote.me_id {
                                message.author = "你";
                            }
                            message
                        })
                        .collect();
                    messages.sort_by(|a, b| a.id.cmp(&b.id));
                    hydrate::resolve_reply_refs(&mut messages);
                    app.dm_has_more.insert(friend.clone(), page.has_more);
                    app.dm_messages.insert(friend.clone(), messages);
                    app.position_after_open(cx);
                    app.refresh_dm_read_states(cx);
                }
                Err(error) => {
                    app.loaded_dms.remove(&friend);
                    app.message_request_notice = Some(format!("加载私信失败：{}", error.user_message()));
                }
            });
        })
        .detach();
    }

    fn finish_dm_send(
        &mut self,
        friend: &str,
        nonce: &str,
        result: Result<serde_json::Value, NetError>,
    ) {
        match result {
            Ok(value) => {
                let Ok(dto) = serde_json::from_value::<crate::net::dto::DmMessageDto>(value) else {
                    return;
                };
                let mut message = hydrate::dm_message_from(&dto);
                if dto.author.id == self.remote.me_id {
                    message.author = "你";
                }
                if let Some(list) = self.dm_messages.get_mut(friend)
                    && let Some(existing) = list
                        .iter_mut()
                        .find(|item| item.client_nonce.as_deref() == Some(nonce))
                {
                    *existing = message;
                }
            }
            Err(error) => {
                if let Some(list) = self.dm_messages.get_mut(friend)
                    && let Some(existing) = list
                        .iter_mut()
                        .find(|item| item.client_nonce.as_deref() == Some(nonce))
                {
                    existing.delivery = DeliveryStatus::Failed;
                }
                self.automod_notice = Some(format!("发送失败：{}", error.user_message()));
            }
        }
    }

    fn finish_send(&mut self, key: &str, nonce: &str, result: Result<serde_json::Value, NetError>) {
        match result {
            Ok(value) => {
                let Ok(dto) = serde_json::from_value::<MessageDto>(value) else {
                    return;
                };
                self.failed_uploads.remove(nonce);
                let mut message = hydrate::message_from(&dto);
                if dto.author.id == self.remote.me_id {
                    message.author = "你";
                }
                if let Some(list) = self.messages.get_mut(key)
                    && let Some(existing) = list
                        .iter_mut()
                        .find(|item| item.client_nonce.as_deref() == Some(nonce))
                {
                    *existing = message;
                }
            }
            Err(error) => {
                if let Some(list) = self.messages.get_mut(key)
                    && let Some(existing) = list
                        .iter_mut()
                        .find(|item| item.client_nonce.as_deref() == Some(nonce))
                {
                    existing.delivery = DeliveryStatus::Failed;
                }
                self.automod_notice = Some(format!("发送失败：{}", error.user_message()));
            }
        }
    }

    /// 重试一条发送失败的消息：复用原 nonce，附件走原上传记录重传。
    pub(crate) fn retry_failed_message(&mut self, index: usize, _window: &mut Window, cx: &mut Context<Self>) {
        self.close_message_menu();
        let key = self.session_key();
        let Some(channel_id) = self.remote.channels.get(&key).cloned() else {
            return;
        };
        let Some(list) = self.messages.get_mut(&key) else {
            return;
        };
        let Some(message) = list.get_mut(index) else {
            return;
        };
        if message.delivery != DeliveryStatus::Failed {
            return;
        }
        let Some(nonce) = message.client_nonce.clone() else {
            return;
        };
        let text = message.text.clone();
        let sticker_id = message
            .sticker
            .as_ref()
            .map(|sticker| sticker.id.clone())
            .filter(|id| !id.is_empty());
        let gif_id = message
            .gif
            .as_ref()
            .map(|gif| gif.id.clone())
            .filter(|id| !id.is_empty());
        message.delivery = DeliveryStatus::Sending;
        let pending = self.failed_uploads.get(&nonce).cloned().unwrap_or_default();
        let tracks = if pending.is_empty() {
            Vec::new()
        } else {
            let jobs = upload_jobs_for(&pending);
            let tracks = upload_tracks(&jobs);
            self.upload_jobs = jobs;
            self.start_upload_ticker(cx);
            tracks
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = if !pending.is_empty() {
                match upload_all(&net, &pending, &tracks).await {
                    Ok(file_ids) => {
                        net.execute(
                            api::send_message_with_attachments(
                                &channel_id,
                                &text,
                                None,
                                Some(&nonce),
                                &file_ids,
                            ),
                            true,
                        )
                        .await
                    }
                    Err(error) => Err(error),
                }
            } else {
                match (sticker_id, gif_id) {
                    (Some(sticker_id), _) => {
                        net.execute(
                            api::send_sticker_message(&channel_id, &sticker_id, &nonce),
                            true,
                        )
                        .await
                    }
                    (None, Some(gif_id)) => {
                        net.execute(api::send_gif_message(&channel_id, &gif_id, &nonce), true)
                            .await
                    }
                    (None, None) => {
                        net.execute(api::send_message(&channel_id, &text, None, Some(&nonce)), true)
                            .await
                    }
                }
            };
            let _ = this.update(cx, |app, cx| {
                app.upload_jobs.clear();
                app.upload_ticker = false;
                app.finish_send(&key, &nonce, result);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn open_forgot_password(&mut self, cx: &mut Context<Self>) {
        self.login_mode = LoginMode::Forgot;
        self.login_error = None;
        self.login_notice = None;
        cx.notify();
    }

    pub(crate) fn send_password_reset(&mut self, cx: &mut Context<Self>) {
        let email = self.login_email.read(cx).value().trim().to_string();
        if email.is_empty() {
            self.login_error = Some("请先填写注册邮箱".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            self.login_error = Some("未配置后端地址".into());
            cx.notify();
            return;
        };
        self.login_busy = true;
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::forgot_password(&email), false).await;
            let _ = this.update(cx, |app, cx| {
                app.login_busy = false;
                app.login_notice = Some(match result {
                    Ok(_) => "如果邮箱存在，重置码已发送，请检查邮箱".into(),
                    Err(error) => format!("发送失败：{}", error.user_message()),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn submit_password_reset(&mut self, cx: &mut Context<Self>) {
        let token = self.login_reset_token.read(cx).value().trim().to_string();
        let password = self.login_new_password.read(cx).value().to_string();
        if token.is_empty() || password.len() < 8 {
            self.login_error = Some("请输入重置码与至少 8 位的新密码".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            self.login_error = Some("未配置后端地址".into());
            cx.notify();
            return;
        };
        self.login_busy = true;
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::reset_password(&token, &password), false)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.login_busy = false;
                match result {
                    Ok(_) => {
                        app.login_mode = LoginMode::Login;
                        app.login_notice = Some("密码已重置，请用新密码登录".into());
                    }
                    Err(error) => {
                        app.login_error = Some(error.user_message());
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn send_email_verification(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            self.email_verify_notice = Some("离线模式无法验证邮箱".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::send_email_verification(), true).await;
            let _ = this.update(cx, |app, cx| {
                app.email_verify_notice = Some(match result {
                    Ok(_) => "验证邮件已发送，请检查邮箱".into(),
                    Err(error) => format!("发送失败：{}", error.user_message()),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn verify_email_code(&mut self, cx: &mut Context<Self>) {
        let token = self.email_token_input.read(cx).value().trim().to_string();
        if token.is_empty() {
            self.email_verify_notice = Some("请输入邮件中的验证码".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::verify_email(&token), true).await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(_) => {
                        app.email_verified = true;
                        app.me.email_verified = true;
                        app.email_verify_notice = Some("邮箱已验证".into());
                    }
                    Err(error) => {
                        app.email_verify_notice = Some(format!("验证失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_login_mode(&mut self, cx: &mut Context<Self>) {
        self.login_mode = match self.login_mode {
            LoginMode::Login => LoginMode::Register,
            LoginMode::Register | LoginMode::Forgot => LoginMode::Login,
        };
        self.login_error = None;
        cx.notify();
    }

    pub(crate) fn fill_demo_account(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.login_mode = LoginMode::Login;
        self.login_email
            .update(cx, |input, cx| input.set_value("demo@example.com", window, cx));
        self.login_password
            .update(cx, |input, cx| input.set_value("password123", window, cx));
        self.login_error = None;
        cx.notify();
    }

    pub(crate) fn toggle_login_remember(&mut self, cx: &mut Context<Self>) {
        self.login_remember = !self.login_remember;
        cx.notify();
    }

    pub(crate) fn submit_auth(&mut self, cx: &mut Context<Self>) {
        if self.login_busy {
            return;
        }
        let email = self.login_email.read(cx).value().trim().to_string();
        let password = self.login_password.read(cx).value().to_string();
        let username = self.login_username.read(cx).value().trim().to_string();
        if email.is_empty() || password.is_empty() {
            self.login_error = Some("请输入邮箱和密码".into());
            cx.notify();
            return;
        }
        let mode = self.login_mode;
        if mode == LoginMode::Register && username.len() < 2 {
            self.login_error = Some("注册需要至少 2 个字符的用户名".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            self.login_error = Some("未配置后端地址".into());
            cx.notify();
            return;
        };
        let remember = self.login_remember;
        self.login_busy = true;
        self.login_error = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = if mode == LoginMode::Register {
                net.register(email, password, username, remember).await
            } else {
                net.login(email, password, remember).await
            };
            let _ = this.update(cx, |app, cx| {
                app.login_busy = false;
                match result {
                    Ok(_) => app.begin_boot(cx),
                    Err(error) => {
                        app.login_error = Some(error.user_message());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn begin_boot(&mut self, cx: &mut Context<Self>) {
        let Some(net) = self.net.clone() else {
            self.auth_status = AuthStatus::Demo;
            cx.notify();
            return;
        };
        self.auth_status = AuthStatus::Booting;
        self.boot_message = "正在同步服务器…".into();
        self.login_error = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = Self::fetch_boot(net).await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(data) => app.apply_hydrated(data, cx),
                Err(error) => {
                    app.auth_status = AuthStatus::Login;
                    app.login_error = Some(format!("首屏同步失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    async fn fetch_boot(net: Arc<NetClient>) -> Result<hydrate::Hydrated, NetError> {
        // 首屏四个独立请求并发：账号、服务器列表、通知与书签，减少启动串行 RTT。
        let (me, servers, notifications, bookmarks) = futures_util::try_join!(
            net.execute_as::<UserDto>(api::me(), true),
            net.execute_as::<Vec<ServerDto>>(api::servers(), true),
            net.execute_as::<crate::net::dto::NotificationPageDto>(api::notifications(), true),
            net.execute_as::<Vec<crate::net::dto::BookmarkDto>>(api::bookmarks(), true),
        )?;

        let mut trees = Vec::new();
        let mut members = Vec::new();
        let mut invites = Vec::new();
        let mut forum_posts = Vec::new();
        let mut events = Vec::new();
        let mut boosts = Vec::new();
        let mut welcomes = Vec::new();
        let mut automod_rules = Vec::new();
        let mut audit = Vec::new();
        let mut roles = Vec::new();
        let mut permissions = Vec::new();
        struct ServerBoot {
            tree: ServerTreeDto,
            members: Vec<MemberDto>,
            roles: Vec<RoleDto>,
            permissions: PermissionMatrixDto,
            invites: Vec<crate::net::dto::InviteDto>,
            events: Vec<crate::net::dto::ServerEventDto>,
            boost: Option<(String, crate::net::dto::BoostDto)>,
            welcome: Option<(String, crate::net::dto::WelcomeDto)>,
            automod: Option<(String, Vec<crate::net::dto::AutoModRuleDto>)>,
            audit: Option<(String, Vec<crate::net::dto::AuditDto>)>,
            forum_posts: Vec<crate::net::dto::ForumPostDto>,
        }

        // 每个服务器的结构、成员、角色、权限与可选配置并发拉取；服务器之间并行，
        // 单服务器内部保持顺序，失败语义与串行版本一致。
        let boots = futures_util::future::join_all(servers.iter().map(|server| {
            let net = net.clone();
            let server_id = server.id.clone();
            let server_name = server.name.clone();
            async move {
                let tree = net
                    .execute_as::<ServerTreeDto>(api::server_tree(&server_id), true)
                    .await?;
                let members = net
                    .execute_as::<Vec<MemberDto>>(api::server_members(&server_id), true)
                    .await?;
                let roles = net
                    .execute_as::<Vec<RoleDto>>(api::server_roles(&server_id), true)
                    .await?;
                let invites = net
                    .execute_as::<Vec<crate::net::dto::InviteDto>>(
                        api::server_invites(&server_id),
                        true,
                    )
                    .await
                    .unwrap_or_default();
                let events = net
                    .execute_as::<Vec<crate::net::dto::ServerEventDto>>(
                        api::server_events(&server_id),
                        true,
                    )
                    .await
                    .unwrap_or_default();
                let boost = net
                    .execute_as::<crate::net::dto::BoostDto>(
                        api::server_boosts(&server_id),
                        true,
                    )
                    .await
                    .ok()
                    .map(|row| (server_name.clone(), row));
                let welcome = net
                    .execute_as::<crate::net::dto::WelcomeDto>(
                        api::server_welcome(&server_id),
                        true,
                    )
                    .await
                    .ok()
                    .map(|row| (server_name.clone(), row));
                let automod = net
                    .execute_as::<Vec<crate::net::dto::AutoModRuleDto>>(
                        api::automod_rules(&server_id),
                        true,
                    )
                    .await
                    .ok()
                    .map(|rows| (server_name.clone(), rows));
                let audit = net
                    .execute_as::<crate::net::dto::AuditPageDto>(
                        api::server_audit(&server_id),
                        true,
                    )
                    .await
                    .ok()
                    .map(|page| (server_name.clone(), page.items));
                let mut forum_posts = Vec::new();
                for channel in tree.channels.iter().filter(|channel| channel.kind == "forum") {
                    if let Ok(page) = net
                        .execute_as::<crate::net::dto::ForumPostPageDto>(
                            api::forum_posts(&channel.id),
                            true,
                        )
                        .await
                    {
                        forum_posts.extend(page.items);
                    }
                }
                let permissions = match net
                    .execute_as::<PermissionMatrixDto>(
                        api::server_permissions(&server_id),
                        true,
                    )
                    .await
                {
                    Ok(matrix) => matrix,
                    Err(error) if error.status == Some(403) => PermissionMatrixDto {
                        permissions: Vec::new(),
                        items: Vec::new(),
                    },
                    Err(error) => return Err(error),
                };
                Ok::<_, NetError>(ServerBoot {
                    tree,
                    members,
                    roles,
                    permissions,
                    invites,
                    events,
                    boost,
                    welcome,
                    automod,
                    audit,
                    forum_posts,
                })
            }
        }))
        .await;

        for boot in boots {
            let boot = boot?;
            trees.push(boot.tree);
            members.push(boot.members);
            roles.push(boot.roles);
            permissions.push(boot.permissions);
            invites.extend(boot.invites);
            events.extend(boot.events);
            forum_posts.extend(boot.forum_posts);
            if let Some(row) = boot.boost {
                boosts.push(row);
            }
            if let Some(row) = boot.welcome {
                welcomes.push(row);
            }
            if let Some(row) = boot.automod {
                automod_rules.push(row);
            }
            if let Some(row) = boot.audit {
                audit.push(row);
            }
        }

        let friends: Vec<FriendDto> = net.execute_as(api::friends(), true).await?;
        let groups: Vec<FriendGroupDto> = net.execute_as(api::friend_groups(), true).await?;
        let request_page: crate::net::dto::FriendRequestPageDto =
            net.execute_as(api::friend_requests(), true).await?;
        let blocks: Vec<crate::net::dto::BlockDto> = net.execute_as(api::blocks(), true).await?;
        let requests: crate::net::dto::MessageRequestPageDto =
            net.execute_as(api::all_message_requests(), true).await?;
        let dms: Vec<DmDto> = net.execute_as(api::dms(), true).await?;
        let counts: UnreadCountsDto = net
            .execute_as(api::unread_counts(), true)
            .await
            .unwrap_or_default();

        let mut active_server_id = String::new();
        let mut active_channel_id = String::new();
        if let Some(server) = servers.first()
            && let Some(tree) = trees.first()
        {
            active_server_id = server.id.clone();
            active_channel_id = tree
                .channels
                .iter()
                .find(|channel| channel.kind == "text")
                .map(|channel| channel.id.clone())
                .unwrap_or_default();
        }
        let active_page = if active_channel_id.is_empty() {
            PageDto { items: Vec::new(), has_more: false }
        } else {
            net.execute_as::<PageDto<MessageDto>>(api::messages(&active_channel_id, None, 50), true)
                .await?
        };
        let active_messages = active_page.items;
        let active_has_more = active_page.has_more;

        Ok(hydrate::hydrate(hydrate::BootData {
            me,
            servers,
            trees,
            members,
            roles,
            permissions,
            friends,
            friend_requests: request_page.items.into_iter().chain(request_page.outgoing).collect(),
            blocks,
            message_requests: requests.items,
            invites,
            forum_posts,
            events,
            boosts,
            welcomes,
            notifications: notifications.items,
            bookmarks,
            automod_rules,
            audit,
            groups,
            dms,
            counts,
            active_messages,
            active_has_more,
            active_server_id,
            active_channel_id,
        }))
    }

    fn apply_hydrated(&mut self, data: hydrate::Hydrated, cx: &mut Context<Self>) {
        self.apply_hydrated_inner(data, false, true, cx);
    }

    fn apply_hydrated_inner(
        &mut self,
        data: hydrate::Hydrated,
        keep_view: bool,
        restart_gateway: bool,
        cx: &mut Context<Self>,
    ) {
        let previous_server = self.servers.get(self.active_server).map(|server| server.name.clone());
        let previous_channel = self.active_channel.clone();
        let previous_dm = self.active_dm.clone();
        let previous_messages = std::mem::take(&mut self.messages);

        self.email_verified = data.me.email_verified;
        self.me = data.me;
        self.remote = data.index;
        self.servers = data.servers;
        self.members_by_server = data.members_by_server;
        self.roles_by_server = data.roles_by_server;
        self.permissions_by_server = data.permissions_by_server;

        if self.servers.is_empty() {
            let (server, members) = hydrate::fallback_server(&self.me.display_name);
            let name = server.name.clone();
            self.members_by_server.insert(name.clone(), members);
            self.roles_by_server.insert(name.clone(), Vec::new());
            self.permissions_by_server.insert(name, Vec::new());
            self.servers = vec![server];
        }

        if let Some(server_id) = self.pending_server_id.take()
            && let Some(index) = self
                .servers
                .iter()
                .position(|server| self.remote.servers.get(&server.name) == Some(&server_id))
        {
            self.active_server = index;
        } else {
        self.active_server = if keep_view {
            previous_server
                .as_deref()
                .and_then(|name| self.servers.iter().position(|server| server.name == name))
                .unwrap_or(data.active_server.min(self.servers.len() - 1))
        } else {
            data.active_server.min(self.servers.len() - 1)
        };
        }
        if let Some(forum_post) = self.pending_forum_post.take()
            && self
                .forum_posts
                .iter()
                .any(|post| post.id == forum_post)
        {
            self.forum_open = Some(forum_post);
        }
        if let Some(channel) = self.pending_channel.take()
            && self.servers[self.active_server]
                .categories
                .iter()
                .flat_map(|category| category.channels.iter())
                .any(|candidate| candidate.name == channel)
        {
            self.active_channel = channel;
        }
        let server_name = self.servers[self.active_server].name.clone();
        let channel_exists = self.servers[self.active_server]
            .categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .any(|channel| channel.name == previous_channel);
        self.active_channel = if keep_view && channel_exists {
            previous_channel
        } else if data.active_channel.is_empty() {
            self.first_text_channel().unwrap_or_default()
        } else {
            data.active_channel
        };
        self.members = self
            .members_by_server
            .get(&server_name)
            .cloned()
            .unwrap_or_default();
        self.roles = self
            .roles_by_server
            .get(&server_name)
            .cloned()
            .unwrap_or_default();
        self.role_permissions = self
            .permissions_by_server
            .get(&server_name)
            .cloned()
            .unwrap_or_default();

        self.friends = data.friends;
        self.friend_groups = data.friend_groups;
        self.friend_requests = data.friend_requests;
        self.blocked_users = data.blocked_users;
        self.message_requests = data.message_requests;
        self.invites = data.invites;
        self.forum_posts = data.forum_posts;
        self.forum_open = None;
        self.events = data.events;
        self.boosts = data.boosts;
        self.welcome_screens = data.welcomes;
        self.welcome_joined = data.welcome_joined;
        self.backend_notifications = data.notifications;
        self.notification_has_more = self.backend_notifications.len() >= 30;
        self.notification_loading_more = false;
        self.last_read_ids = data.last_read;
        self.bookmarks = data.bookmarks;
        self.automod_by_server = data.automod_by_server;
        self.discovery_by_server = data.discovery_by_server;
        self.preview_channel_by_server = data.preview_channel_by_server;
        self.audit_by_server = data.audit_by_server;
        self.automod_rules = self
            .automod_by_server
            .get(&self.active_server_name())
            .cloned()
            .unwrap_or_default();
        self.audit = self
            .audit_by_server
            .get(&self.active_server_name())
            .cloned()
            .unwrap_or_default();
        self.dm_conversations = data.dm_conversations;
        self.active_dm = if keep_view
            && previous_dm
                .as_deref()
                .is_some_and(|name| self.dm_conversations.iter().any(|dm| dm.friend == name))
        {
            previous_dm
        } else {
            self.dm_conversations.first().map(|dm| dm.friend.to_string())
        };

        if keep_view {
            self.messages = previous_messages;
        } else {
            self.messages.clear();
            let key = self.active_key();
            self.loaded_channels.clear();
            self.loaded_channels.insert(key.clone());
            self.has_more_messages
                .insert(key.clone(), data.active_has_more);
            self.messages.insert(key, data.messages);
            self.dm_messages.clear();
            self.threads.clear();
            self.events.clear();
            self.audit.clear();
            self.bans.clear();
            self.automod_rules.clear();
            self.forum_posts.clear();
            self.forum_open = None;
                self.welcome_screens.clear();
            self.welcome_joined.clear();
            self.boosts.clear();
        }

        if !keep_view {
            self.view_mode = ViewMode::Server;
            self.show_settings = false;
            self.show_server_settings = false;
            self.show_search_center = false;
            self.show_help_center = false;
        }
        self.auth_status = AuthStatus::Ready;
        self.boot_message.clear();
        self.login_error = None;
        self.current_session = self.session_key();
        self.sync_invite_channel();
        self.sync_drafts_from_server(cx);
        self.maybe_autojoin_voice(cx);
        self.maybe_auto_dm_call(cx);
        if restart_gateway {
            self.start_gateway(cx);
        }
        if !keep_view {
            self.load_scroll_memory();
            self.load_notification_mutes();
            self.load_preferences();
            self.refresh_server_emojis(cx);
            self.refresh_catalog(cx);
            self.position_after_open(cx);
        }
        self.flush_pending_dm_messages();
        self.refresh_group_list(cx);
        if keep_view {
            for list in self.messages.values_mut() {
                dedupe_messages(list);
            }
            for list in self.dm_messages.values_mut() {
                dedupe_messages(list);
            }
        }
        self.structure_refreshing = false;
        cx.notify();
    }

    /// 刷新会话结构后，把之前不认识 dm_id 的消息补入。
    fn flush_pending_dm_messages(&mut self) {
        let pending = std::mem::take(&mut self.pending_dm_messages);
        for (dm_id, dto) in pending {
            self.insert_dm_message(&dm_id, &dto);
        }
    }

    fn refresh_structure(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || self.structure_refreshing {
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        self.structure_refreshing = true;
        cx.spawn(async move |this, cx| {
            let result = Self::fetch_boot(net).await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(data) => app.apply_hydrated_inner(data, true, false, cx),
                Err(_) => {
                    app.structure_refreshing = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn retry_boot(&mut self, cx: &mut Context<Self>) {
        if self.net.is_some() {
            self.begin_boot(cx);
        }
    }

    pub(crate) fn logout(&mut self, cx: &mut Context<Self>) {
        self.stop_gateway();
        self.gateway_retry_attempt = 0;
        self.gateway_retry_scheduled = false;
        self.saved_preferences_json.clear();
        self.pending_theme = None;
        let net = self.net.clone();
        self.auth_status = AuthStatus::Login;
        self.login_busy = false;
        self.login_error = None;
        self.show_settings = false;
        self.show_server_settings = false;
        self.show_search_center = false;
        self.servers.clear();
        self.messages.clear();
        self.dm_messages.clear();
        self.members.clear();
        self.roles.clear();
        self.role_permissions.clear();
        self.friends.clear();
        self.friend_groups.clear();
        self.dm_conversations.clear();
        self.active_dm = None;
        self.loaded_channels.clear();
        self.loaded_dms.clear();
        self.has_more_messages.clear();
        self.scroll_memory.clear();
        self.muted_notification_targets.clear();
        self.bookmarks.clear();
        self.notifications_on = true;
        cx.notify();
        if let Some(net) = net {
            cx.spawn(async move |_this, _cx| {
                let _ = net.logout().await;
            })
            .detach();
        }
    }

    // -----------------------------------------------------------------------
    // 本地持久化（快照 / 自动保存 / 恢复示例数据）
    // -----------------------------------------------------------------------

    /// 把当前内容状态打包成快照。只包含数据，不含浮层显隐与输入焦点。
    fn snapshot(&self) -> persist::Snapshot {
        persist::Snapshot {
            version: persist::VERSION,
            servers: self.servers.clone(),
            messages: self.messages.clone(),
            dm_conversations: self.dm_conversations.clone(),
            dm_messages: self.dm_messages.clone(),
            threads: self.threads.clone(),
            friends: self.friends.clone(),
            friend_groups: self.friend_groups.clone(),
            invites: Some(self.invites.clone()),
            audit: Some(self.audit.clone()),
            bans: Some(self.bans.clone()),
            members: Some(self.members.clone()),
            roles: Some(self.roles.clone()),
            permissions: Some(self.role_permissions.clone()),
            automod_rules: Some(self.automod_rules.clone()),
            events: Some(self.events.clone()),
            message_requests: Some(self.message_requests.clone()),
            forum_posts: Some(self.forum_posts.clone()),
            bookmarks: Some(self.bookmarks.clone()),
            welcome_screens: Some(self.welcome_screens.clone()),
            welcome_joined: self.welcome_joined.clone(),
            boosts: Some(self.boosts.clone()),
            friend_requests: self.friend_requests.clone(),
            blocked_users: self.blocked_users.clone(),
            call_history: self.call_history.clone(),
            me: self.me.clone(),
            active_server: self.active_server,
            active_channel: self.active_channel.clone(),
            active_dm: self.active_dm.clone(),
            notifications_on: self.notifications_on,
            notification_sound: self.notification_sound,
            my_status: self.my_status,
            theme: self.theme_choice.key().to_string(),
            show_members: self.show_members,
            collapsed: self.collapsed.clone(),
            collapsed_roles: self.collapsed_roles.clone(),
            read_notifications: self.read_notifications.clone(),
        }
    }

    /// 启动时尝试读回快照；任何字段与实际数据对不上都退回种子值。
    fn restore_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = persist::load() else {
            return;
        };
        if saved.servers.is_empty() {
            return;
        }

        self.servers = saved.servers;
        self.active_server = saved.active_server.min(self.servers.len() - 1);
        let channel_ok = self.servers[self.active_server]
            .categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .any(|channel| channel.name == saved.active_channel && channel.kind == ChannelKind::Text);
        self.active_channel = if channel_ok {
            saved.active_channel
        } else {
            self.first_text_channel().unwrap_or_default()
        };

        self.messages = saved.messages;
        for list in self.messages.values_mut() {
            dedupe_messages(list);
        }
        self.dm_conversations = saved.dm_conversations;
        self.dm_messages = saved.dm_messages;
        for list in self.dm_messages.values_mut() {
            dedupe_messages(list);
        }
        self.active_dm = saved
            .active_dm
            .filter(|name| self.dm_conversations.iter().any(|c| c.friend == name.as_str()))
            .or_else(|| self.dm_conversations.first().map(|c| c.friend.to_string()));
        self.threads = saved.threads;

        if !saved.friends.is_empty() {
            self.friends = saved.friends;
        }
        // 分组顺序以快照为准；旧快照没有这个字段时保留种子里的默认顺序。
        if !saved.friend_groups.is_empty() {
            self.friend_groups = saved.friend_groups;
        }
        self.friend_requests = saved.friend_requests;
        self.blocked_users = saved.blocked_users;
        if !saved.call_history.is_empty() {
            self.call_history = saved.call_history;
        }
        // 旧快照没有 invites 字段时保留种子邀请，而不是清空。
        if let Some(invites) = saved.invites {
            self.invites = invites;
        }
        // 审核日志：旧快照没有就保留种子日志。
        if let Some(audit) = saved.audit {
            self.audit = audit;
        }
        // 封禁列表：旧快照没有就保留种子数据。
        if let Some(bans) = saved.bans {
            self.bans = bans;
        }
        // 成员与角色：旧快照没有就保留种子；选中角色若已不存在则清空。
        if let Some(members) = saved.members {
            self.members = members;
        }
        if let Some(roles) = saved.roles {
            self.roles = roles;
        }
        // 权限：旧快照没有就保留种子；丢弃指向已不存在角色的脏记录。
        if let Some(permissions) = saved.permissions {
            self.role_permissions = permissions;
        }
        self.role_permissions
            .retain(|grant| self.roles.iter().any(|role| role.name == grant.role));
        // 自动审核：旧快照没有就保留种子；选中规则若已不存在则清空。
        if let Some(rules) = saved.automod_rules {
            self.automod_rules = rules;
        }
        // 日程：旧快照没有就保留种子；丢弃指向已不存在服务器的脏记录。
        if let Some(events) = saved.events {
            self.events = events;
        }
        self.events.retain(|event| {
            self.servers
                .iter()
                .any(|server| server.name == event.server)
        });
        // 私信请求：旧快照没有就保留种子。
        if let Some(requests) = saved.message_requests {
            self.message_requests = requests;
        }
        // 论坛帖子：旧快照没有就保留种子；丢弃指向已不存在频道/服务器的脏记录。
        if let Some(posts) = saved.forum_posts {
            self.forum_posts = posts;
        }
        self.forum_posts.retain(|post| {
            self.servers.iter().any(|server| {
                server.name == post.server
                    && server.categories.iter().any(|category| {
                        category.channels.iter().any(|channel| {
                            channel.name == post.channel && channel.kind == ChannelKind::Forum
                        })
                    })
            })
        });
        // 消息书签：旧快照没有就保留种子；丢弃指向已不存在的服务器 /
        // 私信好友的脏记录，避免点进去空跳。
        if let Some(markers) = saved.bookmarks {
            self.bookmarks = markers;
        }
        self.bookmarks.retain(|bookmark| {
            if bookmark.is_dm {
                self.friends.iter().any(|friend| friend.name == bookmark.channel)
            } else {
                self.servers.iter().any(|server| {
                    server.name == bookmark.server
                        && server
                            .categories
                            .iter()
                            .any(|category| {
                                category
                                    .channels
                                    .iter()
                                    .any(|channel| channel.name == bookmark.channel)
                            })
                })
            }
        });
        // 欢迎屏幕：旧快照没有就保留种子；丢弃服务器已不存在的配置与已完成记录。
        if let Some(screens) = saved.welcome_screens {
            self.welcome_screens = screens;
        }
        self.welcome_screens
            .retain(|welcome| self.servers.iter().any(|server| server.name == welcome.server));
        self.welcome_joined
            .retain(|name| self.servers.iter().any(|server| &server.name == name));
        // 加成记录同样按服务器名归属，丢弃已不存在的服务器。
        if let Some(boosts) = saved.boosts {
            self.boosts = boosts;
        }
        self.boosts
            .retain(|boost| self.servers.iter().any(|server| server.name == boost.server));
        if let Some(selected) = self.selected_automod.take() {
            self.selected_automod = self
                .automod_rules
                .iter()
                .any(|rule| rule.name == selected)
                .then_some(selected);
        }
        if let Some(selected) = self.selected_role.take() {
            self.selected_role = self
                .roles
                .iter()
                .any(|role| role.name == selected)
                .then_some(selected);
        }
        self.sync_invite_channel();
        if !saved.me.display_name.is_empty() {
            self.me = saved.me;
        }

        self.notifications_on = saved.notifications_on;
        self.notification_sound = saved.notification_sound;
        self.my_status = saved.my_status;
        self.show_members = saved.show_members;
        self.collapsed = saved.collapsed;
        self.collapsed_roles = saved.collapsed_roles;
        self.read_notifications = saved.read_notifications;

        // 主题：只在和当前不同的时候切，避免启动时多余的 Theme::change。
        let theme = ThemeChoice::from_key(&saved.theme);
        if theme != self.theme_choice {
            self.set_theme(theme, window, cx);
        }

        // 记录基线，避免刚启动就把同一份内容再写一遍。
        self.saved_json = serde_json::to_string(&self.snapshot()).unwrap_or_default();
    }

    /// 每帧调用：快照内容与上次落盘不同才写，避免无意义的磁盘 IO。
    fn autosave(&mut self) {
        if self.auth_status == AuthStatus::Ready {
            return;
        }
        let snapshot = self.snapshot();
        let Ok(json) = serde_json::to_string(&snapshot) else {
            return;
        };
        if json == self.saved_json {
            return;
        }
        if persist::save(&snapshot).is_ok() {
            self.saved_json = json;
        }
    }

    /// 数据页「立即保存」：立刻写盘并给出可见提示。
    pub(crate) fn persist_now(&mut self, cx: &mut Context<Self>) {
        let snapshot = self.snapshot();
        match persist::save(&snapshot) {
            Ok(_) => {
                self.saved_json = serde_json::to_string(&snapshot).unwrap_or_default();
                self.persist_note = Some("已写入本地快照");
            }
            Err(_) => {
                self.persist_note = Some("写入失败：请检查磁盘权限或剩余空间");
            }
        }
        cx.notify();
    }

    /// 数据页「恢复示例数据」：删掉快照并把内存状态重置回种子。
    pub(crate) fn reset_local_data(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let _ = persist::clear();
        self.servers = seed_servers();
        self.active_server = 0;
        self.active_channel = self.first_text_channel().unwrap_or_default();
        self.view_mode = ViewMode::Server;
        self.messages = seed_messages();
        self.dm_conversations = seed_dm_conversations();
        self.dm_messages = seed_dm_messages();
        self.active_dm = self.dm_conversations.first().map(|c| c.friend.to_string());
        self.friends = seed_friends();
        self.friend_groups = seed_friend_groups();
        self.roles = seed_roles();
        self.selected_role = None;
        self.role_notice = None;
        self.role_permissions = seed_permissions();
        self.permission_notice = None;
        self.automod_rules = seed_automod_rules();
        self.selected_automod = None;
        self.automod_notice = None;
        self.events = seed_events();
        self.show_events = false;
        self.event_filter = EventFilter::All;
        self.selected_event = None;
        self.event_notice = None;
        self.show_event_create = false;
        self.message_requests = seed_message_requests();
        self.show_message_requests = false;
        self.message_request_filter = MessageRequestFilter::Pending;
        self.message_request_notice = None;
        self.forum_posts = seed_forum_posts();
        self.forum_open = None;
        self.forum_sort = ForumSort::Recent;
        self.forum_query.clear();
        self.forum_search
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.show_forum_composer = false;
        self.forum_tags_draft.clear();
        self.forum_notice = None;
        self.bookmarks = seed_bookmarks();
        self.show_bookmarks = false;
        self.bookmark_query.clear();
        self.bookmark_search
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.bookmark_notice = None;
        self.welcome_screens = seed_welcome_screens();
        self.welcome_target = None;
        self.welcome_rule_agreed = false;
        self.welcome_selected.clear();
        self.welcome_joined.clear();
        self.boosts = seed_boosts();
        self.boost_notice = None;
        self.invites = seed_invites();
        self.invite_copied_code = None;
        self.audit = seed_audit();
        self.audit_filter = None;
        self.bans = seed_bans();
        self.member_filter = MemberFilter::All;
        self.show_member_nick = false;
        self.member_nick_target.clear();
        self.sync_invite_channel();
        self.collapsed_groups.clear();
        self.friend_requests = seed_friend_requests();
        self.blocked_users.clear();
        self.me = seed_me();
        self.threads = seed_threads();
        self.read_notifications.clear();
        self.drafts.clear();
        self.saved_json.clear();
        self.persist_note = Some("已恢复示例数据，下次改动会重新写入快照");
        self.reset_session(window, cx);
        cx.notify();
    }

    /// 数据页展示用：快照文件路径（找不到 HOME 时退化为相对路径）。
    pub(crate) fn snapshot_path(&self) -> String {
        persist::state_path().display().to_string()
    }

    /// 当前可导出的偏好快照。
    fn current_preferences(&self) -> persist::Preferences {
        persist::Preferences {
            version: 1,
            theme: Some(self.theme_choice.key().to_string()),
            language: Some(self.language.key().to_string()),
            compact_messages: Some(self.compact_messages),
            show_timestamps: Some(self.show_timestamps),
            show_emoji: Some(self.show_emoji),
            notifications_on: Some(self.notifications_on),
            notification_sound: Some(self.notification_sound),
            mention_pings: Some(self.mention_pings),
            desktop_notifications: Some(self.desktop_notifications),
            dnd_schedule: None,
            dnd_enabled: Some(self.dnd_enabled),
            dnd_start_hour: Some(self.dnd_start_hour),
            dnd_end_hour: Some(self.dnd_end_hour),
            dnd_days: Some(self.dnd_days),
            mic_on: Some(self.mic_on),
            push_to_talk: Some(self.push_to_talk),
            noise_suppression: Some(self.noise_suppression),
            echo_cancellation: Some(self.echo_cancellation),
            auto_gain_control: Some(self.auto_gain_control),
            headphones_on: Some(self.headphones_on),
            show_members: Some(self.show_members),
            input_volume: Some(self.input_volume),
            output_volume: Some(self.output_volume),
            camera_device_id: self.voice_camera_device.clone(),
            camera_quality: Some(self.voice_camera_quality.key().to_string()),
            voice_playback_rate: Some((self.voice_playback_rate * 100.0).round() as u16),
        }
    }

    /// 导出账号数据（资料、服务器、消息、附件元数据），保存为 JSON 文件。
    pub(crate) fn export_my_data(&mut self, cx: &mut Context<Self>) {
        self.privacy_notice = None;
        if !self.is_online() {
            self.privacy_notice = Some("离线模式无法导出账号数据".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::data_export(), true).await;
            let _ = this.update(cx, |app, cx| {
                let value = match result {
                    Ok(value) => value,
                    Err(error) => {
                        app.privacy_notice =
                            Some(format!("导出失败：{}", error.user_message()));
                        cx.notify();
                        return;
                    }
                };
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_file_name("discord-gpui-data-export.json")
                    .save_file()
                else {
                    return;
                };
                let json = serde_json::to_string_pretty(&value).unwrap_or_default();
                app.privacy_notice = Some(match std::fs::write(&path, json) {
                    Ok(_) => format!("已导出账号数据：{}", path.display()),
                    Err(error) => format!("写入失败：{error}"),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 打开举报消息弹层；只允许对已有服务端 id 的消息举报。
    pub(crate) fn open_report_message(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(message) = self.current_messages_slice().get(index) else {
            return;
        };
        if message.id.is_empty() {
            return;
        }
        self.report_message_id = message.id.clone();
        self.report_server_id = self.remote.servers.get(&self.active_server_name()).cloned();
        self.report_notice = None;
        self.show_report_message = true;
        self.report_reason_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.report_detail_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.close_message_menu();
        cx.notify();
    }

    pub(crate) fn close_report_message(&mut self, cx: &mut Context<Self>) {
        self.show_report_message = false;
        self.report_notice = None;
        cx.notify();
    }

    pub(crate) fn submit_report(&mut self, cx: &mut Context<Self>) {
        let reason = self.report_reason_input.read(cx).value().trim().to_string();
        if reason.chars().count() < 2 {
            self.report_notice = Some("举报原因至少需要 2 个字".into());
            cx.notify();
            return;
        }
        let detail = self.report_detail_input.read(cx).value().trim().to_string();
        let message_id = self.report_message_id.clone();
        if message_id.is_empty() {
            return;
        }
        let server_id = self.report_server_id.clone();
        let Some(net) = self.net.clone() else {
            self.report_notice = Some("离线模式无法提交举报".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::create_report(
                        "message",
                        &message_id,
                        &reason,
                        &detail,
                        server_id.as_deref(),
                    ),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(_) => {
                    app.show_report_message = false;
                    app.report_notice = None;
                    app.automod_notice = Some("举报已提交，管理员会尽快处理".into());
                    cx.notify();
                }
                Err(error) => {
                    app.report_notice = Some(format!("提交失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// 拉取当前服务器的举报队列。
    pub(crate) fn refresh_server_reports(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || self.view_mode != ViewMode::Server {
            return;
        }
        let Some(server_id) = self.remote.servers.get(&self.active_server_name()).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let filter = self.reports_filter.clone();
        cx.spawn(async move |this, cx| {
            let result = net
                .execute_as::<Vec<crate::net::dto::ReportDto>>(
                    api::server_reports(&server_id, &filter),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(rows) => {
                        app.server_reports = rows;
                        app.reports_notice = None;
                    }
                    Err(error) => {
                        app.reports_notice = Some(format!("加载举报失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn set_reports_filter(&mut self, filter: &str, cx: &mut Context<Self>) {
        self.reports_filter = filter.to_string();
        self.refresh_server_reports(cx);
    }

    /// 处置举报：resolve / reject / escalate；消息举报可选择同时删除内容。
    pub(crate) fn act_on_report(
        &mut self,
        report_id: String,
        action: &'static str,
        delete_content: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::report_action(&report_id, action, "", delete_content), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.reports_notice = Some(match result {
                    Ok(_) => "举报已处置".into(),
                    Err(error) => format!("处置失败：{}", error.user_message()),
                });
                app.refresh_server_reports(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 拉取保留策略与法务持有。
    pub(crate) fn refresh_retention(&mut self, cx: &mut Context<Self>) {
        if !self.is_online() || self.view_mode != ViewMode::Server {
            return;
        }
        let Some(server_id) = self.remote.servers.get(&self.active_server_name()).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let retention = net
                .execute_as::<crate::net::dto::RetentionDto>(api::retention(&server_id), true)
                .await;
            let holds = net
                .execute_as::<Vec<crate::net::dto::LegalHoldDto>>(
                    api::legal_holds(&server_id),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                match retention {
                    Ok(rule) => {
                        app.retention_message_days = rule.message_days;
                        app.retention_attachment_days = rule.attachment_days;
                        app.retention_audit_days = rule.audit_days;
                    }
                    Err(error) => {
                        app.retention_notice =
                            Some(format!("加载保留策略失败：{}", error.user_message()));
                    }
                }
                match holds {
                    Ok(rows) => {
                        app.legal_holds = rows;
                        if app.retention_notice.is_none() {
                            app.retention_notice = None;
                        }
                    }
                    Err(error) => {
                        app.retention_notice =
                            Some(format!("加载法务持有失败：{}", error.user_message()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn bump_retention(&mut self, field: &str, delta: i32) {
        let adjust = |value: u32| -> u32 {
            (value as i32 + delta).clamp(0, 3650) as u32
        };
        match field {
            "message" => self.retention_message_days = adjust(self.retention_message_days),
            "attachment" => {
                self.retention_attachment_days = adjust(self.retention_attachment_days)
            }
            "audit" => self.retention_audit_days = adjust(self.retention_audit_days),
            _ => {}
        }
    }

    pub(crate) fn save_retention(&mut self, cx: &mut Context<Self>) {
        let Some(server_id) = self.remote.servers.get(&self.active_server_name()).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        let (message_days, attachment_days, audit_days) = (
            self.retention_message_days,
            self.retention_attachment_days,
            self.retention_audit_days,
        );
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::set_retention(&server_id, message_days, attachment_days, audit_days),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.retention_notice = Some(match result {
                    Ok(_) => "保留策略已保存".into(),
                    Err(error) => format!("保存失败：{}", error.user_message()),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn set_hold_kind(&mut self, kind: &str, cx: &mut Context<Self>) {
        self.hold_kind = kind.to_string();
        cx.notify();
    }

    pub(crate) fn create_legal_hold(&mut self, cx: &mut Context<Self>) {
        let target_id = self.hold_target_input.read(cx).value().trim().to_string();
        if target_id.is_empty() {
            self.retention_notice = Some("请填写目标 id".into());
            cx.notify();
            return;
        }
        let note = self.hold_note_input.read(cx).value().trim().to_string();
        let kind = self.hold_kind.clone();
        let Some(server_id) = self.remote.servers.get(&self.active_server_name()).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(
                    api::create_legal_hold(&server_id, &kind, &target_id, &note),
                    true,
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.retention_notice = Some(match result {
                    Ok(_) => "法务持有已添加".into(),
                    Err(error) => format!("添加失败：{}", error.user_message()),
                });
                app.refresh_retention(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn delete_legal_hold(&mut self, hold_id: String, cx: &mut Context<Self>) {
        let Some(server_id) = self.remote.servers.get(&self.active_server_name()).cloned() else {
            return;
        };
        let Some(net) = self.net.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net
                .execute(api::delete_legal_hold(&server_id, &hold_id), true)
                .await;
            let _ = this.update(cx, |app, cx| {
                app.retention_notice = Some(match result {
                    Ok(_) => "法务持有已解除".into(),
                    Err(error) => format!("解除失败：{}", error.user_message()),
                });
                app.refresh_retention(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 打开/关闭删除账号确认。
    pub(crate) fn toggle_delete_account(&mut self, cx: &mut Context<Self>) {
        self.show_delete_account = !self.show_delete_account;
        self.privacy_notice = None;
        cx.notify();
    }

    /// 确认删除账号：校验密码后注销并清空本地快照。
    pub(crate) fn confirm_delete_account(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let password = self.delete_password_input.read(cx).value().to_string();
        if password.is_empty() {
            self.privacy_notice = Some("请输入当前密码".into());
            cx.notify();
            return;
        }
        let Some(net) = self.net.clone() else {
            self.privacy_notice = Some("离线模式无法删除账号".into());
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = net.execute(api::delete_account(&password), true).await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(_) => {
                    let _ = crate::data::persist::clear();
                    app.show_delete_account = false;
                    app.logout(cx);
                }
                Err(error) => {
                    app.privacy_notice =
                        Some(format!("删除失败：{}", error.user_message()));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// 导出偏好到用户选择的 JSON 文件（不含消息/服务器内容）。
    pub(crate) fn export_preferences(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .set_file_name("discord-gpui-preferences.json")
            .save_file()
        else {
            return;
        };
        let json = match serde_json::to_string_pretty(&self.current_preferences()) {
            Ok(json) => json,
            Err(error) => {
                self.preferences_notice = Some(format!("导出失败：{error}"));
                cx.notify();
                return;
            }
        };
        self.preferences_notice = Some(match std::fs::write(&path, json) {
            Ok(_) => format!("已导出偏好：{}", path.display()),
            Err(error) => format!("导出失败：{error}"),
        });
        cx.notify();
    }

    /// 从 JSON 文件导入偏好；只覆盖文件里出现的字段。
    pub(crate) fn import_preferences(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        let prefs = match std::fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|raw| serde_json::from_slice::<persist::Preferences>(&raw).map_err(|error| error.to_string()))
        {
            Ok(prefs) => prefs,
            Err(error) => {
                self.preferences_notice = Some(format!("导入失败：{error}"));
                cx.notify();
                return;
            }
        };
        let (applied, theme) = self.apply_preferences_fields(&prefs);
        if let Some(choice) = theme
            && choice != self.theme_choice
        {
            self.set_theme(choice, window, cx);
        }
        self.preferences_notice = Some(format!(
            "已导入 {applied} 项偏好（版本 {}）：{}",
            prefs.version,
            path.display()
        ));
        cx.notify();
    }

    /// 数据页展示用：浏览位置文件路径；离线模式不持久化。
    pub(crate) fn scroll_memory_path_display(&self) -> String {
        self.scroll_memory_path()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "仅在线模式保存".to_string())
    }

    /// 数据页展示用：已记忆的会话数。
    pub(crate) fn scroll_memory_count(&self) -> usize {
        self.scroll_memory.len()
    }

    /// 清除浏览位置：内存与磁盘文件一起删除。
    pub(crate) fn clear_scroll_memory(&mut self, cx: &mut Context<Self>) {
        self.scroll_memory.clear();
        let removed = self
            .scroll_memory_path()
            .map(|path| std::fs::remove_file(&path).is_ok() || !path.exists())
            .unwrap_or(false);
        self.persist_note = Some(if removed {
            "浏览位置已清除"
        } else {
            "浏览位置已清空（文件不存在）"
        });
        cx.notify();
    }

    /// 数据页展示用：当前快照包含的消息条数与频道数。
    pub(crate) fn snapshot_size(&self) -> (usize, usize) {
        let messages: usize = self.messages.values().map(Vec::len).sum::<usize>()
            + self.dm_messages.values().map(Vec::len).sum::<usize>();
        let channels: usize = self
            .servers
            .iter()
            .flat_map(|server| server.categories.iter())
            .map(|category| category.channels.len())
            .sum();
        (messages, channels)
    }

    /// 读窗口当前外观：浅色 / 浅色增强都按浅色处理。
    fn window_is_light(window: &Window) -> bool {
        matches!(
            window.appearance(),
            WindowAppearance::Light | WindowAppearance::VibrantLight
        )
    }

    pub(crate) fn toggle_compact_messages(&mut self) {
        self.compact_messages = !self.compact_messages;
    }

    pub(crate) fn toggle_show_timestamps(&mut self) {
        self.show_timestamps = !self.show_timestamps;
    }

    pub(crate) fn toggle_notification_sound(&mut self) {
        self.notification_sound = !self.notification_sound;
    }

    pub(crate) fn toggle_desktop_notifications(&mut self) {
        self.desktop_notifications = !self.desktop_notifications;
    }

    pub(crate) fn toggle_mention_pings(&mut self) {
        self.mention_pings = !self.mention_pings;
    }

    /// 当前是否处于免打扰时段。
    pub(crate) fn dnd_active(&self) -> bool {
        self.dnd_enabled
            && dnd_active_on(
                self.dnd_start_hour,
                self.dnd_end_hour,
                local_hour(),
                self.dnd_days,
                local_weekday(),
            )
    }

    pub(crate) fn dnd_range_label(&self) -> String {
        format!("{:02}:00–{:02}:00", self.dnd_start_hour, self.dnd_end_hour)
    }

    /// 生效日期的中文摘要。
    pub(crate) fn dnd_days_label(&self) -> String {
        const LABELS: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];
        match self.dnd_days {
            0 => "未选日期".into(),
            0b111_1111 => "每天".into(),
            0b001_1111 => "工作日".into(),
            0b110_0000 => "周末".into(),
            days => {
                let names: Vec<String> = (0..7)
                    .filter(|index| days & (1 << index) != 0)
                    .map(|index| format!("周{}", LABELS[index as usize]))
                    .collect();
                names.join(" · ")
            }
        }
    }

    pub(crate) fn dnd_day_selected(&self, day: u8) -> bool {
        self.dnd_days & (1 << (day % 7)) != 0
    }

    pub(crate) fn toggle_dnd_day(&mut self, day: u8) {
        self.dnd_days ^= 1 << (day % 7);
        if self.dnd_days != 0 {
            self.dnd_enabled = true;
        }
    }

    /// 预设按钮是否对应当前设置（关闭只看 enabled）。
    pub(crate) fn dnd_preset_active(&self, preset: DndSchedule) -> bool {
        match preset.hours() {
            None => !self.dnd_enabled,
            Some((start, end)) => {
                self.dnd_enabled && self.dnd_start_hour == start && self.dnd_end_hour == end
            }
        }
    }

    pub(crate) fn set_dnd_preset(&mut self, preset: DndSchedule) {
        match preset.hours() {
            Some((start, end)) => {
                self.dnd_enabled = true;
                self.dnd_start_hour = start;
                self.dnd_end_hour = end;
            }
            None => self.dnd_enabled = false,
        }
    }

    pub(crate) fn adjust_dnd_start(&mut self, delta: i16) {
        self.dnd_start_hour = shift_hour(self.dnd_start_hour, delta);
        self.dnd_enabled = true;
    }

    pub(crate) fn adjust_dnd_end(&mut self, delta: i16) {
        self.dnd_end_hour = shift_hour(self.dnd_end_hour, delta);
        self.dnd_enabled = true;
    }

    pub(crate) fn toggle_show_emoji(&mut self) {
        self.show_emoji = !self.show_emoji;
    }

    pub(crate) fn adjust_input_volume(&mut self, delta: i8) {
        self.input_volume = Self::clamp_volume(self.input_volume as i16 + delta as i16);
    }

    pub(crate) fn adjust_output_volume(&mut self, delta: i8) {
        self.output_volume = Self::clamp_volume(self.output_volume as i16 + delta as i16);
    }

    /// 把设置项恢复为初始值。
    pub(crate) fn reset_settings(&mut self) {
        self.theme_choice = ThemeChoice::Dark;
        palette::set_light(false);
        self.compact_messages = false;
        self.show_timestamps = true;
        self.notification_sound = true;
        self.mention_pings = true;
        self.desktop_notifications = true;
        self.show_emoji = true;
        self.input_volume = 80;
        self.output_volume = 100;
        self.notifications_on = true;
    }

    fn clamp_volume(value: i16) -> u8 {
        value.clamp(0, 100) as u8
    }

    // -----------------------------------------------------------------------
    // 开关
    // -----------------------------------------------------------------------

    /// 展开/折叠频道分类。
    pub(crate) fn toggle_category(&mut self, key: String) {
        if let Some(pos) = self.collapsed.iter().position(|k| k == &key) {
            self.collapsed.remove(pos);
        } else {
            self.collapsed.push(key);
        }
    }

    pub(crate) fn toggle_members(&mut self) {
        self.show_members = !self.show_members;
    }

    pub(crate) fn toggle_mic(&mut self, cx: &mut Context<Self>) {
        self.mic_on = !self.mic_on;
        self.sync_voice_state(cx);
        self.sync_group_call_state(cx);
    }

    pub(crate) fn set_noise_suppression(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.noise_suppression = enabled;
        self.push_audio_processing();
        cx.notify();
    }

    pub(crate) fn set_echo_cancellation(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.echo_cancellation = enabled;
        self.push_audio_processing();
        cx.notify();
    }

    pub(crate) fn set_auto_gain_control(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.auto_gain_control = enabled;
        self.push_audio_processing();
        cx.notify();
    }

    /// 把三项音频处理开关一起下发给语音引擎。
    fn push_audio_processing(&self) {
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetAudioProcessing(
                    crate::voice::AudioProcessing {
                        echo_cancellation: self.echo_cancellation,
                        noise_suppression: self.noise_suppression,
                        auto_gain_control: self.auto_gain_control,
                    },
                ));
        }
    }

    pub(crate) fn set_push_to_talk(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.push_to_talk = enabled;
        self.ptt_active = false;
        if enabled {
            self.mic_on = false;
            if let Some(handle) = &self.voice_handle {
                let _ = handle
                    .commands
                    .send_blocking(crate::voice::VoiceCommand::SetMic(false));
            }
        }
        cx.notify();
    }

    /// 把远端视频帧转成 GPUI 图像并记录首帧状态（仅 voice-livekit 构建）。
    #[cfg(feature = "voice-livekit")]
    fn apply_remote_video(&mut self, frame: crate::voice::VideoFrameData, _cx: &mut Context<Self>) {
        use image::{ImageBuffer, Rgba};

        // 引擎已输出 BGRA；RenderImage 直接按 BGRA 解释，这里只借用 RGBA 的类型布局
        let Some(buffer) = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(
            frame.width,
            frame.height,
            frame.bgra.as_ref().clone(),
        ) else {
            return;
        };
        let render = std::sync::Arc::new(gpui_kit::RenderImage::new([image::Frame::new(buffer)]));
        let key = (frame.identity.clone(), frame.kind.clone());
        let first = !self.video_frames.contains_key(&key);
        let seq = self
            .video_frames
            .values()
            .map(|(_, seq)| *seq)
            .max()
            .unwrap_or(0)
            + 1;
        self.video_frames.insert(key, (render, seq));
        if first {
            eprintln!(
                "[video] first {} {} frame from {} ({}x{})",
                if frame.local { "local" } else { "remote" },
                frame.kind,
                frame.identity,
                frame.width,
                frame.height
            );
            if !frame.local {
                self.remote_video_status = Some(format!("正在接收 {} 画面", frame.identity));
                if frame.kind == "screen"
                    && self.is_group()
                    && self.group_call_connected
                    && self.video_focus.is_none()
                {
                    self.video_focus = Some((frame.identity.clone(), frame.kind.clone()));
                }
            }
        }
    }

    /// 视频平铺列表：屏幕共享优先、最近更新在前，最多 `limit` 路。
    /// 返回 `(tiles, remaining)`。
    pub(crate) fn video_tiles(&self, limit: usize) -> (Vec<VideoTile>, usize) {
        let mut items: Vec<VideoTile> = self
            .video_frames
            .iter()
            .map(|((identity, kind), (frame, seq))| VideoTile {
                identity: identity.clone(),
                kind: kind.clone(),
                local: identity == "你",
                speaking: self.active_speakers.contains(identity),
                frame: frame.clone(),
                seq: *seq,
            })
            .collect();
        items.sort_by(|a, b| {
            tile_rank(a.speaking, &a.kind)
                .cmp(&tile_rank(b.speaking, &b.kind))
                .then_with(|| b.seq.cmp(&a.seq))
        });
        let remaining = items.len().saturating_sub(limit);
        items.truncate(limit);
        (items, remaining)
    }

    /// 清掉某参与者的所有视频帧（离开/关闭摄像头）。
    pub(crate) fn drop_video_frames(&mut self, identity: &str) {
        self.video_frames.retain(|(who, _), _| who != identity);
        if let Some((focused, _)) = &self.video_focus
            && focused == identity
        {
            self.video_focus = None;
        }
    }

    /// 拖动后更新预览小窗位置（归一化并 clamp）。
    pub(crate) fn set_pip_position(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        self.pip_position = clamp_pip_position(x, y);
        cx.notify();
    }

    /// 聚焦/还原某一路画面。
    pub(crate) fn toggle_video_focus(&mut self, identity: &str, kind: &str, cx: &mut Context<Self>) {
        let key = (identity.to_string(), kind.to_string());
        if self.video_focus.as_ref() == Some(&key) {
            self.video_focus = None;
        } else {
            self.video_focus = Some(key);
        }
        cx.notify();
    }

    /// 聚焦的平铺项；目标已不存在时返回 None。
    pub(crate) fn focused_video_tile(&self) -> Option<VideoTile> {
        let focus = self.video_focus.clone()?;
        let keys: Vec<(String, String)> = self.video_frames.keys().cloned().collect();
        let (identity, kind) = resolve_focus_key(&Some(focus), &keys)?;
        self.video_frames
            .get(&(identity.clone(), kind.clone()))
            .map(|(frame, seq)| {
                let local = identity == "你";
                let speaking = self.active_speakers.contains(&identity);
                VideoTile {
                    identity,
                    kind,
                    local,
                    speaking,
                    frame: frame.clone(),
                    seq: *seq,
                }
            })
    }

    /// 拉取当前引擎的输入/输出设备列表（仅连接语音后可用）。
    pub(crate) fn refresh_voice_devices(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = &self.voice_handle else {
            self.voice_devices = None;
            self.voice_device_note = Some("加入语音频道后可切换设备".into());
            return;
        };
        let (tx, rx) = async_channel::bounded(1);
        if handle
            .commands
            .send_blocking(crate::voice::VoiceCommand::ListDevices { reply: tx })
            .is_err()
        {
            return;
        }
        cx.spawn(async move |this, cx| {
            if let Ok(list) = rx.recv().await {
                let _ = this.update(cx, |app, cx| {
                    if app.voice_input_device.is_none() {
                        app.voice_input_device = list.recording.first().cloned();
                    }
                    if app.voice_output_device.is_none() {
                        app.voice_output_device = list.playout.first().cloned();
                    }
                    if list.recording.is_empty() {
                        app.voice_device_note =
                            Some("没有检测到麦克风，请检查系统权限与设备连接".into());
                    } else {
                        app.voice_device_note = None;
                    }
                    app.voice_devices = Some(list);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// 拉取摄像头列表（仅连接语音后可用，macOS 原生采集）。
    pub(crate) fn refresh_voice_cameras(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = &self.voice_handle else {
            self.voice_cameras = None;
            return;
        };
        let (tx, rx) = async_channel::bounded(1);
        if handle
            .commands
            .send_blocking(crate::voice::VoiceCommand::ListCameras { reply: tx })
            .is_err()
        {
            return;
        }
        cx.spawn(async move |this, cx| {
            if let Ok(result) = rx.recv().await {
                let _ = this.update(cx, |app, cx| {
                    match result {
                        Ok(list) => {
                            if list.is_empty() {
                                app.voice_cameras = Some(Vec::new());
                                app.voice_camera_note =
                                    Some("未检测到摄像头，请检查系统权限与设备连接".into());
                            } else {
                                if app.voice_camera_device.as_ref().map_or(true, |id| {
                                    !list.iter().any(|(device, _)| device == id)
                                }) {
                                    app.voice_camera_device = Some(list[0].0.clone());
                                }
                                app.voice_cameras = Some(list);
                                app.voice_camera_note = None;
                            }
                        }
                        Err(reason) => {
                            app.voice_cameras = None;
                            app.voice_camera_note = Some(reason);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// 当前摄像头显示名：优先已选设备，其次第一台，最后回退系统默认。
    pub(crate) fn camera_device_label(&self) -> String {
        if let (Some(list), Some(id)) = (self.voice_cameras.as_ref(), self.voice_camera_device.as_deref())
            && let Some((_, name)) = list.iter().find(|(device, _)| device == id)
        {
            return name.clone();
        }
        self.voice_cameras
            .as_ref()
            .and_then(|list| list.first())
            .map(|(_, name)| name.clone())
            .unwrap_or_else(|| "系统默认摄像头".into())
    }

    pub(crate) fn cycle_camera_device(&mut self, cx: &mut Context<Self>) {
        let Some(list) = self.voice_cameras.clone() else {
            self.refresh_voice_cameras(cx);
            return;
        };
        if list.is_empty() {
            return;
        }
        let current = self
            .voice_camera_device
            .as_ref()
            .and_then(|id| list.iter().find(|(device, _)| device == id))
            .cloned();
        let next = next_device(&list, current.as_ref());
        self.voice_camera_device = Some(next.0.clone());
        self.voice_camera_note = None;
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetCameraDevice(next.0));
        }
        cx.notify();
    }

    pub(crate) fn cycle_camera_quality(&mut self, cx: &mut Context<Self>) {
        self.voice_camera_quality = self.voice_camera_quality.next();
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetCameraQuality(
                    self.voice_camera_quality,
                ));
        }
        cx.notify();
    }

    /// 在可用设备间循环切换（设置页与语音面板共用）。
    pub(crate) fn cycle_input_device(&mut self, cx: &mut Context<Self>) {
        let Some(list) = self.voice_devices.clone() else {
            self.refresh_voice_devices(cx);
            return;
        };
        if list.recording.is_empty() {
            return;
        }
        let next = next_device(&list.recording, self.voice_input_device.as_ref());
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetRecordingDevice(next.0.clone()));
        }
        self.voice_input_device = Some(next);
        cx.notify();
    }

    pub(crate) fn cycle_output_device(&mut self, cx: &mut Context<Self>) {
        let Some(list) = self.voice_devices.clone() else {
            self.refresh_voice_devices(cx);
            return;
        };
        if list.playout.is_empty() {
            return;
        }
        let next = next_device(&list.playout, self.voice_output_device.as_ref());
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetPlayoutDevice(next.0.clone()));
        }
        self.voice_output_device = Some(next);
        cx.notify();
    }

    /// 频道语音：切换摄像头（发布/取消 Camera 轨道并同步状态）。
    pub(crate) fn toggle_voice_camera(&mut self, cx: &mut Context<Self>) {
        self.voice_camera_on = !self.voice_camera_on;
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetCamera(self.voice_camera_on));
        }
        if !self.voice_camera_on {
            self.video_frames
                .remove(&("你".to_string(), "camera".to_string()));
            self.voice_camera_actual = None;
            if self.video_focus.as_ref() == Some(&("你".to_string(), "camera".to_string())) {
                self.video_focus = None;
            }
        }
        self.sync_voice_state(cx);
        cx.notify();
    }

    /// 频道语音：打开屏幕共享选择器（已在共享则停止）。
    pub(crate) fn toggle_voice_screen(&mut self, cx: &mut Context<Self>) {
        self.request_screen_share(cx);
    }

    /// 当前是否正在共享屏幕（私信通话或频道语音）。
    fn screen_sharing(&self) -> bool {
        self.screen_paused
            || self.voice_screen_on
            || self
                .dm_call
                .as_ref()
                .is_some_and(|call| call.screen_sharing)
    }

    /// 请求开始屏幕共享：先拉取可共享的窗口/显示器供选择。
    pub(crate) fn request_screen_share(&mut self, cx: &mut Context<Self>) {
        if self.screen_sharing() {
            self.stop_screen_share(cx);
            return;
        }
        let Some(handle) = &self.voice_handle else {
            // 无引擎（Demo/离线）：保持旧的本地状态行为
            self.set_screen_shared(true, cx);
            return;
        };
        let (reply_tx, reply_rx) = async_channel::bounded(1);
        if handle
            .commands
            .send_blocking(crate::voice::VoiceCommand::ListScreenTargets { reply: reply_tx })
            .is_err()
        {
            self.screen_picker_note = Some("语音未连接，无法枚举共享目标".into());
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = reply_rx.recv().await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(Ok(targets)) if !targets.is_empty() => {
                        eprintln!(
                            "[screen] targets={} displays={} windows={}",
                            targets.len(),
                            targets.iter().filter(|t| t.kind == "display").count(),
                            targets.iter().filter(|t| t.kind == "window").count()
                        );
                        app.screen_targets = targets;
                        app.screen_picker_note = None;
                        app.screen_picker_open = true;
                    }
                    Ok(Ok(_)) => {
                        app.screen_picker_note = Some("没有找到可共享的窗口或显示器".into());
                    }
                    Ok(Err(reason)) => app.screen_picker_note = Some(reason),
                    Err(_) => app.screen_picker_note = Some("语音连接已断开".into()),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// 用户从选择器里选中一个目标。
    pub(crate) fn start_screen_share(
        &mut self,
        target: crate::voice::ScreenTarget,
        cx: &mut Context<Self>,
    ) {
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetScreenTarget(target.clone()));
        }
        self.screen_target_last = Some(target);
        self.screen_paused = false;
        self.screen_picker_open = false;
        self.set_screen_shared(true, cx);
    }

    /// 停止共享。
    pub(crate) fn stop_screen_share(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetScreen(false));
        }
        self.screen_picker_open = false;
        self.set_screen_shared(false, cx);
    }

    pub(crate) fn cancel_screen_picker(&mut self, cx: &mut Context<Self>) {
        self.screen_picker_open = false;
        cx.notify();
    }

    /// 调试/e2e：枚举目标后直接共享第一个显示器。
    pub(crate) fn share_first_display(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = &self.voice_handle else {
            return;
        };
        let (reply_tx, reply_rx) = async_channel::bounded(1);
        if handle
            .commands
            .send_blocking(crate::voice::VoiceCommand::ListScreenTargets { reply: reply_tx })
            .is_err()
        {
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = reply_rx.recv().await;
            let _ = this.update(cx, |app, cx| {
                if let Ok(Ok(targets)) = result {
                    eprintln!("[screen] targets={} (auto-share first display)", targets.len());
                    if let Some(target) = targets.into_iter().find(|t| t.kind == "display") {
                        app.start_screen_share(target, cx);
                    }
                }
            });
        })
        .detach();
    }

    /// 调试/e2e：直接整屏共享（跳过选择器）。
    pub(crate) fn force_full_screen_share(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetScreen(true));
        }
        self.screen_target_last = None;
        self.screen_paused = false;
        self.set_screen_shared(true, cx);
    }

    /// 更新共享状态（区分私信通话与频道语音）并做清理。
    fn set_screen_shared(&mut self, shared: bool, cx: &mut Context<Self>) {
        let in_dm = self.dm_call.is_some();
        if in_dm {
            if let Some(call) = self.dm_call.as_mut() {
                call.screen_sharing = shared;
            }
            self.sync_dm_call_state(cx);
        } else {
            self.voice_screen_on = shared;
            self.sync_voice_state(cx);
            self.sync_group_call_state(cx);
        }
        if !shared {
            self.screen_paused = false;
            self.screen_target_last = None;
            self.video_frames
                .remove(&("你".to_string(), "screen".to_string()));
            if self.video_focus.as_ref() == Some(&("你".to_string(), "screen".to_string())) {
                self.video_focus = None;
            }
        }
        cx.notify();
    }

    /// 群通话中把本端麦克风/摄像头/共享状态写回服务端，供参与者列表展示。
    fn sync_group_call_state(&mut self, cx: &mut Context<Self>) {
        if !self.group_call_connected || self.group_call.is_none() {
            return;
        }
        let (Some(group_id), Some(net)) = (self.active_group.clone(), self.net.clone()) else {
            return;
        };
        let mic = self.mic_on;
        let camera = self.voice_camera_on;
        let screen = self.voice_screen_on && !self.screen_paused;
        cx.spawn(async move |_, _| {
            let _ = net
                .execute(api::set_group_call_state(&group_id, mic, camera, screen), true)
                .await;
        })
        .detach();
    }

    /// 把本端麦克风/摄像头/共享状态写回服务端，供其他端展示。
    fn sync_voice_state(&mut self, cx: &mut Context<Self>) {
        // 先驱动本地引擎，再广播状态
        if let Some(handle) = &self.voice_handle {
            let _ = handle
                .commands
                .send_blocking(crate::voice::VoiceCommand::SetMic(self.mic_on));
        }
        let (Some(room), Some(net)) = (self.voice_room.clone(), self.net.clone()) else {
            return;
        };
        if !self.is_online() {
            return;
        }
        let mic = self.mic_on;
        let camera = self.voice_camera_on;
        let screen = self.voice_screen_on && !self.screen_paused;
        cx.spawn(async move |_, _| {
            let _ = net
                .execute(api::voice_set_state(&room, mic, camera, screen), true)
                .await;
        })
        .detach();
    }

    pub(crate) fn toggle_headphones(&mut self) {
        self.headphones_on = !self.headphones_on;
    }

    pub(crate) fn toggle_notifications(&mut self) {
        self.notifications_on = !self.notifications_on;
    }
}

impl DiscordApp {
    /// 主界面骨架（设置页打开时不渲染）。
    fn render_main(&mut self, cx: &mut Context<Self>) -> Div {
        let view_mode = self.view_mode;

        // 话题面板只在服务器 / 私信聊天区有意义，探索页不渲染。
        let show_thread = self.show_thread
            && self.thread_root.is_some()
            && matches!(view_mode, ViewMode::Server | ViewMode::DirectMessage);

        // 探索页是独立整屏页面：只保留服务器栏，其余区域由 discover 自行组织。
        if view_mode == ViewMode::Discover {
            return div()
                .size_full()
                .relative()
                .flex()
                .bg(rgb(palette::bg_chat()))
                .text_color(rgb(palette::text_message()))
                .text_size(px(14.))
                .child(server_rail::render(self, cx))
                .child(discover::render(self, cx))
                .when(self.show_voice_room && self.voice_channel.is_some(), |el| {
                    el.child(voice_room::render(self, cx))
                })
                .when(self.show_quick_switcher, |el| {
                    el.child(chat::quick_switcher::render(self, cx))
                })
                .child(voice_status::render(self, cx));
        }

        let show_members = self.show_members && view_mode == ViewMode::Server;

        let side = match view_mode {
            ViewMode::Server => channel_sidebar::render(self, cx).into_any_element(),
            ViewMode::DirectMessage | ViewMode::Friends | ViewMode::Discover => {
                dm_sidebar::render(self, cx).into_any_element()
            }
        };

        // 搜索中心接管聊天主区域（服务器栏与侧栏保留，便于边搜边切）。
        let search_open = self.show_search_center
            && matches!(view_mode, ViewMode::Server | ViewMode::DirectMessage);
        // 论坛频道接管聊天主区域（本身是一张独立的帖子列表页）。
        let forum_open = self.is_forum_view();
        let stage_open = self.is_stage_view();

        let main = if search_open {
            search_center::render(self, cx).into_any_element()
        } else {
            match view_mode {
                ViewMode::Friends => friends::render(self, cx).into_any_element(),
                ViewMode::Server if forum_open => forum::render(self, cx).into_any_element(),
                ViewMode::Server if stage_open => stage::render(self, cx).into_any_element(),
                ViewMode::Server | ViewMode::DirectMessage | ViewMode::Discover => v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .bg(rgb(palette::bg_chat()))
                    .child(chat::header::render(self, cx))
                    .child(chat::messages::render(self, cx))
                    .child(chat::composer::render(self, cx))
                    .into_any_element(),
            }
        };

        div()
            .size_full()
            .relative()
            .flex()
            .bg(rgb(palette::bg_chat()))
            .text_color(rgb(palette::text_message()))
            .text_size(px(14.))
            .child(server_rail::render(self, cx))
            .child(side)
            .child(main)
            .when(show_members, |el| el.child(member_list::render(self, cx)))
            .when(self.profile_target.is_some(), |el| {
                el.child(profile_card::render(self, cx))
            })
            .when(self.show_pins && view_mode != ViewMode::Friends, |el| {
                el.child(chat::pinned_panel::render(self, cx))
            })
            .when(self.show_bookmarks && view_mode != ViewMode::Friends, |el| {
                el.child(chat::bookmarks_panel::render(self, cx))
            })
            .when(show_thread, |el| {
                el.child(chat::thread_panel::render(self, cx))
            })
            .when(self.show_inbox, |el| {
                el.child(chat::inbox_panel::render(self, cx))
            })
            .when(self.show_events && view_mode != ViewMode::Friends, |el| {
                el.child(events_panel::render(self, cx))
            })
            .when(self.show_message_requests, |el| {
                el.child(message_requests_panel::render(self, cx))
            })
            .when(self.member_menu.is_some(), |el| {
                el.child(member_menu::render(self, cx))
            })
            .when(self.menu_message_point.is_some(), |el| {
                el.child(chat::message_menu::render_floating(self, cx))
            })
            .when(self.read_receipts.is_some(), |el| {
                el.child(chat::read_receipts::render_floating(self, cx))
            })
            .when(self.edit_history.is_some(), |el| {
                el.child(chat::edit_history::render_floating(self, cx))
            })
            .when(self.reminder_target.is_some(), |el| {
                el.child(chat::reminder_panel::render(self, cx))
            })
            .when(self.channel_menu.is_some(), |el| {
                el.child(channel_menu::render(self, cx))
            })
            .when(self.category_menu.is_some(), |el| {
                el.child(category_menu::render(self, cx))
            })
            .when(self.show_rename_category || self.show_create_category, |el| {
                el.child(category_dialog::render(self, cx))
            })
            .when(self.show_create_group || self.show_rename_group, |el| {
                el.child(friend_group_dialog::render(self, cx))
            })
            .when(self.show_member_nick, |el| {
                el.child(member_nick_dialog::render(self, cx))
            })
            .when(self.friend_group_menu.is_some(), |el| {
                el.child(friend_group_menu::render(self, cx))
            })
            .when(self.friend_group_picker.is_some(), |el| {
                el.child(friend_group_menu::render_picker(self, cx))
            })
            .when(self.show_edit_topic, |el| {
                el.child(topic_dialog::render(self, cx))
            })
            .when(self.show_appeal, |el| {
                el.child(chat::appeal_dialog::render(self, cx))
            })
            .when(self.show_member_perms, |el| {
                el.child(chat::member_permissions::render(self, cx))
            })
            .when(self.show_channel_perms, |el| {
                el.child(chat::channel_permissions::render(self, cx))
            })
            .when(self.show_server_menu, |el| {
                el.child(server_menu::render(self, cx))
            })
            .when(self.show_invite, |el| {
                el.child(invite_dialog::render(self, cx))
            })
            .when(self.show_status_menu, |el| {
                el.child(status_menu::render(self, cx))
            })
            .when(self.show_create_server, |el| {
                el.child(create_dialog::render_server(self, cx))
            })
            .when(self.show_create_channel, |el| {
                el.child(create_dialog::render_channel(self, cx))
            })
            .when(self.show_forward, |el| {
                el.child(chat::forward_dialog::render(self, cx))
            })
            .when(self.attachment_preview.is_some(), |el| {
                el.child(chat::attachment_preview::render(self, cx))
                    .child(chat::report_dialog::render(self, cx))
                    .child(chat::group_create::render(self, cx))
                    .child(chat::group_info::render(self, cx))
            })
            .when(self.show_voice_room && self.voice_channel.is_some(), |el| {
                el.child(voice_room::render(self, cx))
            })
            .when(self.screen_picker_open, |el| {
                el.child(screen_picker::render(self, cx))
            })
            .when(self.show_call_history, |el| {
                el.child(call_history_panel::render(self, cx))
            })
            .when(self.show_help_center, |el| {
                el.child(help_center::render(self, cx))
            })
            .when(self.show_quick_switcher, |el| {
                el.child(chat::quick_switcher::render(self, cx))
            })
            // 欢迎屏幕是顶层模态，放在最后保证盖住菜单与面板。
            .when(self.welcome_target.is_some(), |el| {
                el.child(welcome::render(self, cx))
            })
            .child(voice_status::render(self, cx))
    }
}

impl Render for DiscordApp {
    #[allow(refining_impl_trait)]
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if let Some(group_id) = self.pending_group_open.take() {
            self.open_group(group_id, window, cx);
        }
        // 系统通知点击：深链在下一帧应用（需要 Window 完成会话重置与聚焦）。
        if let Some(target) = self.jump_request.clone()
            && self.apply_deep_link(&target, window, cx)
        {
            self.jump_request = None;
        }
        // 启动时读到的主题需要 Window 才能切换到 gpui-component 主题。
        if let Some(theme) = self.pending_theme.take()
            && theme != self.theme_choice
        {
            self.set_theme(theme, window, cx);
        }
        // 内容有变化就顺手落盘；没有变化时这里只是序列化一次做比较。
        self.autosave();
        self.autosave_preferences();
        if !matches!(self.auth_status, AuthStatus::Ready | AuthStatus::Demo) {
            return login::render(self, cx).into_any_element();
        }
        // 键盘入口挂在元素树的根上（window.on_key_event 只能在 paint 阶段调用，Render 里会 panic）。
        // 根元素持有焦点，输入框聚焦时按键也会从焦点元素冒泡到这里。
        let content: AnyElement = if self.show_server_settings {
            server_settings::render(self, cx).into_any_element()
        } else if self.show_settings {
            settings::render(self, cx).into_any_element()
        } else {
            self.render_main(cx).into_any_element()
        };

        let root_focus = self.root_focus.clone();
        div()
            .size_full()
            .relative()
            .id("app-key-root")
            .track_focus(&root_focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_shortcut(event, window, cx);
            }))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _, cx| {
                this.handle_key_up(event, cx);
            }))
            .child(content)
            // 通话浮窗挂在根层：切频道、开设置/探索页时仍保持可见。
            .when(self.dm_call.is_some(), |el| {
                el.child(dm_call_panel::render(self, cx))
            })
            .when(self.group_call.is_some(), |el| {
                el.child(chat::group_call_panel::render(self, cx))
            })
            .when(self.group_call_invite.is_some(), |el| {
                el.child(crate::ui::group_call_invite::render(self, cx))
            })
            .when(self.auth_status == AuthStatus::Demo, |el| {
                el.child(
                    div()
                        .absolute()
                        .right(px(12.))
                        .bottom(px(64.))
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_footer()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_muted()))
                        .id("demo-mode-badge")
                        .child("离线演示"),
                )
            })
            .into_any_element()
    }
}


#[cfg(test)]
mod tests {
    use super::resolve_focus_key;

    fn key(identity: &str, kind: &str) -> (String, String) {
        (identity.to_string(), kind.to_string())
    }

    #[test]
    fn bounded_cache_evicts_oldest() {
        let mut cache = super::BoundedCache::new(2);
        cache.insert("a".into(), 1);
        cache.insert("b".into(), 2);
        cache.insert("c".into(), 3);
        assert!(cache.get("a").is_none());
        assert_eq!(cache.get("b").copied(), Some(2));
        assert_eq!(cache.get("c").copied(), Some(3));
    }

    #[test]
    fn bounded_cache_replaces_without_growing_order() {
        let mut cache = super::BoundedCache::new(2);
        cache.insert("a".into(), 1);
        cache.insert("a".into(), 9);
        cache.insert("b".into(), 2);
        assert_eq!(cache.get("a").copied(), Some(9));
        assert_eq!(cache.get("b").copied(), Some(2));
    }

    #[test]
    fn trim_history_drops_oldest_only() {
        use crate::data::Message;

        let mut list: Vec<Message> = (0..5)
            .map(|index| {
                let mut message = Message::new("你", "刚刚", "hi", 0x5865f2);
                message.id = index.to_string();
                message
            })
            .collect();
        assert!(super::trim_history(&mut list, 3));
        let ids: Vec<&str> = list.iter().map(|message| message.id.as_str()).collect();
        assert_eq!(ids, vec!["2", "3", "4"]);
        assert!(!super::trim_history(&mut list, 3));
    }

    #[test]
    fn merge_recent_window_replaces_deleted_and_keeps_optimistic() {
        use crate::data::Message;

        let make = |id: &str| {
            let mut message = Message::new("你", "刚刚", id, 0x5865f2);
            message.id = id.into();
            message
        };
        let mut list = vec![make("1"), make("105")];
        let mut optimistic = Message::new("你", "刚刚", "sending", 0x5865f2);
        optimistic.client_nonce = Some("c1".into());
        list.push(optimistic);
        super::merge_recent_messages(&mut list, vec![make("100"), make("101")]);

        let ids: Vec<&str> = list.iter().map(|message| message.id.as_str()).collect();
        assert_eq!(ids, vec!["1", "100", "101", ""]);
    }

    #[test]
    fn dedupe_prefers_message_with_server_id() {
        use crate::data::Message;

        let mut optimistic = Message::new("你", "刚刚", "hi", 0x5865f2);
        optimistic.client_nonce = Some("c1".into());
        let mut server = Message::new("你", "刚刚", "hi", 0x5865f2);
        server.id = "m1".into();
        server.client_nonce = Some("c1".into());
        let mut list = vec![optimistic, server];
        super::dedupe_messages(&mut list);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "m1");
    }

    #[test]
    fn merge_message_dedupes_optimistic_and_echo() {
        use crate::data::Message;

        let mut list = Vec::new();
        let mut optimistic = Message::new("你", "刚刚", "hi", 0x5865f2);
        optimistic.client_nonce = Some("c1".into());
        super::merge_message(&mut list, optimistic);

        let mut echo = Message::new("你", "刚刚", "hi", 0x5865f2);
        echo.id = "m1".into();
        echo.client_nonce = Some("c1".into());
        super::merge_message(&mut list, echo);

        let mut response = Message::new("你", "刚刚", "hi", 0x5865f2);
        response.id = "m1".into();
        response.client_nonce = Some("c1".into());
        super::merge_message(&mut list, response);

        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "m1");
    }

    #[test]
    fn jump_helper_script_is_executable() {
        use std::os::unix::fs::PermissionsExt as _;

        let dir = std::env::temp_dir().join(format!("dgpui-jump-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let script = super::setup_jump_helper(&dir).expect("write helper");
        let text = std::fs::read_to_string(&script).expect("read helper");
        assert!(text.contains("jump-request"));
        assert!(text.contains("discord-gpui"));
        let mode = std::fs::metadata(&script).expect("stat helper").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn divider_uses_last_read_message_id() {
        use super::divider_position;
        let ids = ["1", "2", "3", "4", "5"];
        assert_eq!(divider_position(&ids, 2, Some("3")), Some((3, 2)));
        assert_eq!(divider_position(&ids, 9, Some("3")), Some((3, 2)));
        // 最后已读就是最后一条：没有新消息。
        assert_eq!(divider_position(&ids, 1, Some("5")), None);
    }

    #[test]
    fn divider_handles_window_older_than_last_read() {
        use super::divider_position;
        let ids = ["100", "101", "102"];
        // 最后已读比整个窗口都早：窗口全部未读。
        assert_eq!(divider_position(&ids, 3, Some("099")), Some((0, 3)));
        // 最后已读比整个窗口都新（已读过）：不插分隔线。
        assert_eq!(divider_position(&ids, 3, Some("200")), None);
    }

    #[test]
    fn divider_falls_back_to_unread_count() {
        use super::divider_position;
        let ids = ["1", "2", "3", "4", "5"];
        assert_eq!(divider_position(&ids, 2, None), Some((3, 2)));
        assert_eq!(divider_position(&ids, 5, None), None);
        assert_eq!(divider_position(&ids, 0, None), None);
    }

    #[test]
    fn gateway_retry_backoff_caps_at_thirty_seconds() {
        use super::gateway_retry_delay_secs;
        assert_eq!(gateway_retry_delay_secs(0), 1);
        assert_eq!(gateway_retry_delay_secs(1), 2);
        assert_eq!(gateway_retry_delay_secs(2), 4);
        assert_eq!(gateway_retry_delay_secs(3), 8);
        assert_eq!(gateway_retry_delay_secs(4), 16);
        assert_eq!(gateway_retry_delay_secs(5), 30);
        assert_eq!(gateway_retry_delay_secs(9), 30);
    }

    #[test]
    fn refresh_errors_only_logout_on_auth_failures() {
        use super::NetError;
        use super::should_logout_on_refresh_error;

        assert!(!should_logout_on_refresh_error(&NetError::network("offline")));
        assert!(!should_logout_on_refresh_error(&NetError::timeout()));
        assert!(!should_logout_on_refresh_error(&NetError::from_response(
            500,
            "{}"
        )));
        assert!(should_logout_on_refresh_error(&NetError::from_response(
            401,
            "{}"
        )));
        assert!(should_logout_on_refresh_error(&NetError::from_response(
            403,
            "{}"
        )));
    }

    #[test]
    fn notification_search_matches_title_body_case_insensitively() {
        use super::notification_matches_query;
        assert!(notification_matches_query("阿岚 提到了你", "部署完成", ""));
        assert!(notification_matches_query("阿岚 提到了你", "部署完成", "部署"));
        assert!(notification_matches_query("DeployBot", "构建成功", "deploybot"));
        assert!(!notification_matches_query("小雅 发来私信", "晚点聊", "部署"));
    }

    #[test]
    fn dnd_schedule_crosses_midnight() {
        use super::dnd_active_at;

        assert!(dnd_active_at(22, 8, 22));
        assert!(dnd_active_at(22, 8, 4));
        assert!(!dnd_active_at(22, 8, 8));
        assert!(!dnd_active_at(22, 8, 12));

        assert!(dnd_active_at(23, 7, 23));
        assert!(dnd_active_at(23, 7, 0));
        assert!(dnd_active_at(23, 7, 6));
        assert!(!dnd_active_at(23, 7, 7));

        assert!(dnd_active_at(0, 9, 0));
        assert!(dnd_active_at(0, 9, 8));
        assert!(!dnd_active_at(0, 9, 9));

        // 开始与结束相同表示全天
        assert!(dnd_active_at(10, 10, 3));
        assert!(dnd_active_at(10, 10, 15));

        // 旧偏好 key → 起止
        assert_eq!(
            super::DndSchedule::from_key("23-7").hours(),
            Some((23, 7))
        );
        assert_eq!(super::DndSchedule::Off.hours(), None);

        // 星期位掩码：bit0=周一 … bit6=周日
        assert!(super::dnd_active_on(22, 8, 23, 0b111_1111, 0));
        assert!(super::dnd_active_on(22, 8, 23, 0b000_0001, 0));
        assert!(!super::dnd_active_on(22, 8, 23, 0b000_0001, 1));
        assert!(super::dnd_active_on(22, 8, 23, 0b001_1111, 4));
        assert!(super::dnd_active_on(22, 8, 23, 0b110_0000, 5));
        assert!(!super::dnd_active_on(22, 8, 23, 0, 0));
    }

    #[test]
    fn preferences_file_roundtrip() {
        use super::load_preferences_file;
        use super::preferences_file;
        use super::save_preferences_file;
        use crate::data::persist::Preferences;

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("dgpui-prefs-{stamp}"));
        let path = preferences_file(&dir.join("session.json"), "user-3");
        assert!(path.ends_with("preferences-user-3.json"));
        let prefs = Preferences {
            version: 1,
            theme: Some("light".into()),
            input_volume: Some(80),
            notification_sound: Some(false),
            dnd_schedule: Some("23-7".into()),
            dnd_enabled: Some(true),
            dnd_start_hour: Some(23),
            dnd_end_hour: Some(7),
            dnd_days: Some(0b001_1111),
            ..Default::default()
        };
        save_preferences_file(&path, &prefs).unwrap();
        assert_eq!(load_preferences_file(&path), Some(prefs));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn notification_mutes_file_roundtrip() {
        use super::load_notification_mutes_file;
        use super::notification_mutes_file;
        use super::save_notification_mutes_file;

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("dgpui-mutes-{stamp}"));
        let session = dir.join("session.json");
        let path = notification_mutes_file(&session, "user-2");
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("notification-mutes-user-2.json")
        );
        let muted = vec!["channel:Demo 服务器:一般".to_string(), "dm:阿岚".to_string()];
        save_notification_mutes_file(&path, &muted).unwrap();
        assert_eq!(load_notification_mutes_file(&path), muted);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scroll_memory_file_roundtrip() {
        use super::load_scroll_memory_file;
        use super::save_scroll_memory_file;
        use super::scroll_memory_file;
        use std::collections::HashMap;

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("dgpui-scroll-{stamp}"));
        let session = dir.join("session.json");
        let path = scroll_memory_file(&session, "user/1");
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("scroll-memory-user_1.json")
        );
        let mut memory = HashMap::new();
        memory.insert("通话测试/一般".to_string(), "m1".to_string());
        save_scroll_memory_file(&path, &memory).unwrap();
        assert_eq!(load_scroll_memory_file(&path), memory);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scroll_item_maps_back_to_message_index() {
        use super::scroll_item_message_index;
        let authors = ["a", "a", "b"];
        assert_eq!(scroll_item_message_index(&authors, false, None, 0), Some(0));
        assert_eq!(scroll_item_message_index(&authors, false, None, 1), Some(0));
        assert_eq!(scroll_item_message_index(&authors, false, None, 2), Some(1));
        assert_eq!(scroll_item_message_index(&authors, false, None, 3), Some(2));
        assert_eq!(scroll_item_message_index(&authors, false, None, 99), Some(2));
        // 「加载更早」按钮占第 0 个位置
        assert_eq!(scroll_item_message_index(&authors, true, None, 0), Some(0));
        assert_eq!(scroll_item_message_index(&authors, true, None, 2), Some(0));
        // 分隔线插在首条消息之前
        assert_eq!(scroll_item_message_index(&authors, false, Some(0), 0), Some(0));
        assert_eq!(scroll_item_message_index(&authors, false, Some(0), 2), Some(0));
        // 分隔线插在第 2 条之前
        assert_eq!(scroll_item_message_index(&authors, false, Some(1), 2), Some(1));
    }

    #[test]
    fn notification_day_labels_use_today_and_yesterday() {
        use super::notification_day_label;
        assert_eq!(
            notification_day_label("1970-01-01T10:00:00Z", 0),
            "今天"
        );
        assert_eq!(
            notification_day_label("1969-12-31T23:00:00Z", 0),
            "昨天"
        );
        assert_eq!(
            notification_day_label("1970-01-02T00:00:00Z", 0),
            "1月2日"
        );
        assert_eq!(
            notification_day_label("2026-11-26T00:00:00Z", 0),
            "2026年11月26日"
        );
        assert_eq!(notification_day_label("", 0), "最近");
    }

    #[test]
    fn notification_server_filter_matches_channels_only() {
        use super::NotificationTarget;
        use super::target_matches_server;

        let channel = NotificationTarget::Channel {
            server: 1,
            channel: "一般".into(),
        };
        assert!(target_matches_server(&channel, None));
        assert!(target_matches_server(&channel, Some(1)));
        assert!(!target_matches_server(&channel, Some(0)));
        assert!(!target_matches_server(&NotificationTarget::Friends, Some(1)));
        assert!(target_matches_server(&NotificationTarget::Friends, None));
        assert!(!target_matches_server(
            &NotificationTarget::Dm("阿岚".into()),
            Some(1)
        ));
    }

    #[test]
    fn mention_positions_match_handles_and_broadcast() {
        use super::mention_positions;
        let texts = [
            "普通消息",
            "@Demo 看这里",
            "@everyone 开会",
            "@demo，谢谢",
            "@demolition 不是提及",
            "@demo你好",
        ];
        assert_eq!(mention_positions(&texts, "demo", "Demo"), vec![1, 2, 3, 5]);
        assert!(mention_positions(&["@here 集合"], "", "").contains(&0));
        assert!(mention_positions(&["普通消息"], "demo", "Demo").is_empty());
    }

    #[test]
    fn focus_resolves_only_when_target_present() {
        let keys = vec![key("你", "camera"), key("alice", "screen")];
        assert_eq!(
            resolve_focus_key(&Some(key("alice", "screen")), &keys),
            Some(key("alice", "screen"))
        );
        assert_eq!(resolve_focus_key(&Some(key("alice", "camera")), &keys), None);
        assert_eq!(resolve_focus_key(&None, &keys), None);
    }

    #[test]
    fn parses_slash_commands() {
        use super::DiscordApp;
        assert_eq!(
            DiscordApp::parse_slash_command("/help"),
            Some(("help".into(), "".into()))
        );
        assert_eq!(
            DiscordApp::parse_slash_command("/deploy prod now"),
            Some(("deploy".into(), "prod now".into()))
        );
        assert_eq!(DiscordApp::parse_slash_command("/"), None);
        assert_eq!(DiscordApp::parse_slash_command("hello"), None);
        assert_eq!(DiscordApp::parse_slash_command("/bad name!"), Some(("bad".into(), "name!".into())));
    }

    #[test]
    fn validates_command_names() {
        assert!(super::valid_command_name("deploy"));
        assert!(super::valid_command_name("roll-dice2"));
        assert!(!super::valid_command_name(""));
        assert!(!super::valid_command_name("Deploy"));
        assert!(!super::valid_command_name("-bad"));
        assert!(!super::valid_command_name("has space"));
    }

    #[test]
    fn tile_rank_prefers_speaker_then_screen() {
        assert!(super::tile_rank(true, "camera") < super::tile_rank(false, "screen"));
        assert!(super::tile_rank(false, "screen") < super::tile_rank(false, "camera"));
    }

    #[test]
    fn pip_position_is_clamped() {
        assert_eq!(super::clamp_pip_position(-1.0, 2.0), (0.08, 0.90));
        assert_eq!(super::clamp_pip_position(0.5, 0.5), (0.5, 0.5));
    }

    #[test]
    fn focus_falls_back_when_participant_leaves() {
        let keys = vec![key("alice", "camera")];
        assert_eq!(
            resolve_focus_key(&Some(key("bob", "camera")), &keys),
            None
        );
    }

    #[test]
    fn notification_filters_match_kinds() {
        use super::DiscordApp;
        use super::NotificationFilter;
        use super::NotificationKind;

        assert!(NotificationFilter::All.matches_kind(NotificationKind::System));
        assert!(NotificationFilter::Unread.matches_kind(NotificationKind::Dm));
        assert!(NotificationFilter::Dm.matches_kind(NotificationKind::Dm));
        assert!(!NotificationFilter::Dm.matches_kind(NotificationKind::UnreadChannel));
        assert!(NotificationFilter::UnreadChannel.matches_kind(NotificationKind::UnreadChannel));
        assert!(NotificationFilter::System.matches_kind(NotificationKind::System));
        assert!(!NotificationFilter::Mention.matches_kind(NotificationKind::FriendRequest));

        assert_eq!(
            DiscordApp::backend_notification_kind("mention"),
            NotificationKind::Mention
        );
        assert_eq!(
            DiscordApp::backend_notification_kind("report"),
            NotificationKind::System
        );
        assert_eq!(
            DiscordApp::backend_notification_kind("unknown"),
            NotificationKind::UnreadChannel
        );
    }
}
