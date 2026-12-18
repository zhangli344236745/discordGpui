use gpui_kit::{rgb, Rgba};
use serde::{Deserialize, Serialize};

/// 单条消息上的表情回应。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::ReactionOwned")]
pub struct Reaction {
    #[serde(with = "crate::data::persist::leaked_str")]
    pub emoji: &'static str,
    pub count: usize,
    pub mine: bool,
}

/// 附件展示形态：图片给缩略图，其他文件给文件卡。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachmentKind {
    Image,
    File,
}

/// 消息附件：文件名、大小文案与真实图片地址（图片附件可直接预览）。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::AttachmentOwned")]
pub struct Attachment {
    pub name: String,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub size: &'static str,
    pub kind: AttachmentKind,
    /// 服务端原始文件 URL；本地草稿为空。
    #[serde(default)]
    pub url: String,
    /// 图片缩略图 URL；非图片为空。
    #[serde(default)]
    pub thumbnail_url: Option<String>,
}

impl Attachment {
    pub fn image(name: impl Into<String>, size: &'static str) -> Self {
        Self {
            name: name.into(),
            size,
            kind: AttachmentKind::Image,
            url: String::new(),
            thumbnail_url: None,
        }
    }

    pub fn file(name: impl Into<String>, size: &'static str) -> Self {
        Self {
            name: name.into(),
            size,
            kind: AttachmentKind::File,
            url: String::new(),
            thumbnail_url: None,
        }
    }

    /// 绑定服务端地址；图片优先使用缩略图。
    pub fn with_url(mut self, url: String, thumbnail_url: Option<String>) -> Self {
        self.url = url;
        self.thumbnail_url = thumbnail_url;
        self
    }

    /// 卡片应加载的图片地址：图片附件优先缩略图。
    pub fn preview_url(&self) -> Option<&str> {
        if !self.is_image() {
            return None;
        }
        self.thumbnail_url
            .as_deref()
            .filter(|url| !url.is_empty())
            .or_else(|| (!self.url.is_empty()).then_some(self.url.as_str()))
    }

    pub fn is_image(&self) -> bool {
        self.kind == AttachmentKind::Image
    }
}

/// 链接预览（服务端抓取的 OpenGraph 元数据）。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::LinkPreviewOwned")]
pub struct LinkPreview {
    pub url: String,
    pub title: String,
    pub description: String,
    /// 预览图 URL；为空表示无图。
    pub image: String,
    pub site_name: String,
    pub color: u32,
}

/// 贴纸：emoji 字形作为降级占位，`url` 指向真实贴纸图片，按 pack 分组展示。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::StickerOwned")]
pub struct Sticker {
    /// 服务端目录 id；演示数据为空。
    #[serde(default)]
    pub id: String,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub emoji: &'static str,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub label: &'static str,
    /// 所属贴纸包，同时也是弹层里的分类名。
    #[serde(with = "crate::data::persist::leaked_str")]
    pub pack: &'static str,
    /// 真实贴纸图 URL；为空时回退到 emoji 字形。
    #[serde(default)]
    pub url: String,
}

impl Sticker {
    pub fn new(emoji: &'static str, label: &'static str, pack: &'static str) -> Self {
        Self {
            id: String::new(),
            emoji,
            label,
            pack,
            url: String::new(),
        }
    }

    /// 绑定服务端目录 id 与图片地址。
    pub fn with_asset(mut self, id: String, url: String) -> Self {
        self.id = id;
        self.url = url;
        self
    }
}

/// GIF：`url` 指向真实动图，色块 + emoji 字形作为降级占位，按分类分组、按标签搜索。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::GifOwned")]
pub struct Gif {
    /// 服务端目录 id；演示数据为空。
    #[serde(default)]
    pub id: String,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub title: &'static str,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub emoji: &'static str,
    pub color: u32,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub category: &'static str,
    /// 空格分隔的搜索关键词，搜索框按子串匹配标题或标签。
    #[serde(with = "crate::data::persist::leaked_str")]
    pub tags: &'static str,
    /// 真实动图 URL；为空时回退到色块 + emoji。
    #[serde(default)]
    pub url: String,
}

impl Gif {
    pub fn new(
        title: &'static str,
        emoji: &'static str,
        color: u32,
        category: &'static str,
        tags: &'static str,
    ) -> Self {
        Self {
            id: String::new(),
            title,
            emoji,
            color,
            category,
            tags,
            url: String::new(),
        }
    }

    /// 绑定服务端目录 id 与动图地址。
    pub fn with_asset(mut self, id: String, url: String) -> Self {
        self.id = id;
        self.url = url;
        self
    }
}

/// 语音消息：音频地址与时长。
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct VoiceMessage {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub duration_ms: u32,
    /// 0-100 的波形采样，32 段左右。
    #[serde(default)]
    pub waveform: Vec<u8>,
    /// STT 转录文本；空表示未转写。
    #[serde(default)]
    pub transcript: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// 消息的一次历史版本：保存编辑前的正文与编辑时间。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::EditRevisionOwned")]
pub struct EditRevision {
    pub text: String,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub time: &'static str,
}

/// 转发来源：记录消息从哪个频道/私信转发而来，供正文上方的小字与点击跳转使用。
#[derive(Clone, Serialize, Deserialize)]
pub struct ForwardOrigin {
    /// 展示文案，如「#闲聊」「@Nova」。
    pub label: String,
    pub is_dm: bool,
    /// 频道所属服务器；私信为 None。
    pub server: Option<String>,
    /// 频道名或好友名，跳转时使用。
    pub channel: String,
}

impl ForwardOrigin {
    pub fn channel(server: impl Into<String>, channel: impl Into<String>) -> Self {
        let channel = channel.into();
        Self {
            label: format!("#{channel}"),
            is_dm: false,
            server: Some(server.into()),
            channel,
        }
    }

    pub fn dm(friend: impl Into<String>) -> Self {
        let friend = friend.into();
        Self {
            label: format!("@{friend}"),
            is_dm: true,
            server: None,
            channel: friend,
        }
    }
}

/// 转发弹层里的一个可选目标：某个文字频道或某条私信。
#[derive(Clone, Serialize, Deserialize)]
pub struct ForwardTarget {
    /// 频道所属服务器名；私信为「私信」。
    pub server: String,
    /// 频道名或好友名。
    pub channel: String,
    pub is_dm: bool,
    /// 行首图标/文字的高亮色。
    pub color: u32,
}

impl ForwardTarget {
    pub fn channel(server: impl Into<String>, channel: impl Into<String>, color: u32) -> Self {
        Self {
            server: server.into(),
            channel: channel.into(),
            is_dm: false,
            color,
        }
    }

    pub fn dm(friend: impl Into<String>, color: u32) -> Self {
        Self {
            server: "私信".into(),
            channel: friend.into(),
            is_dm: true,
            color,
        }
    }

    /// 目标标题：「#闲聊」或「@Nova」。
    pub fn label(&self) -> String {
        if self.is_dm {
            format!("@{}", self.channel)
        } else {
            format!("#{}", self.channel)
        }
    }

    /// 目标归属：「开发者社区」或「私信」。
    pub fn scope(&self) -> String {
        if self.is_dm {
            "私信".into()
        } else {
            self.server.clone()
        }
    }
}

/// 消息回复引用：作者 + 原消息摘要，点击可跳回原消息。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::ReplyRefOwned")]
pub struct ReplyRef {
    #[serde(with = "crate::data::persist::leaked_str")]
    pub author: &'static str,
    pub excerpt: String,
    /// 被回复消息的 id（在线发送时回传给后端；旧快照可为空）。
    #[serde(default)]
    pub message_id: Option<String>,
}

/// 通话记录：本地保存最近若干条，随快照持久化。
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CallRecord {
    pub friend: String,
    pub color: u32,
    pub video: bool,
    pub incoming: bool,
    /// connected / missed / cancelled / declined
    pub outcome: String,
    /// 发起时间（Unix 秒），用于展示相对时间。
    pub at: u64,
    /// `dm` 或 `group`；旧记录缺省按私信处理。
    #[serde(default)]
    pub kind: String,
    /// 通话/参与时长（秒）。
    #[serde(default)]
    pub duration_secs: u64,
    /// 群组通话的群组 ID（用于点击记录跳转）。
    #[serde(default)]
    pub group_id: Option<String>,
}

/// 语音频道会话记录：随账号快照持久化。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VoiceHistoryRecord {
    pub server: String,
    pub channel: String,
    /// 加入时间（Unix 秒）。
    pub joined_at: u64,
    pub duration_secs: u64,
}

impl CallRecord {
    pub fn outcome_label(&self) -> &'static str {
        if crate::i18n::is_en() {
            return match self.outcome.as_str() {
                "connected" => "Connected",
                "missed" => "Missed",
                "declined" => "Declined",
                "cancelled" => "Cancelled",
                _ => "Call",
            };
        }
        match self.outcome.as_str() {
            "connected" => "已接通",
            "missed" => "未接来电",
            "declined" => "已拒绝",
            "cancelled" => "已取消",
            _ => "通话",
        }
    }
}

/// 自己发出的消息的送达状态：已发送 → 已送达 → 已读。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveryStatus {
    Sending,
    Sent,
    Delivered,
    Read,
    Failed,
}

/// 已读回执中的一位读者（Demo 用静态名与时间，不接后端）。
#[derive(Clone, Copy, Serialize)]
#[serde(from = "crate::data::persist::ReadReceiptOwned")]
pub struct ReadReceipt {
    #[serde(with = "crate::data::persist::leaked_str")]
    pub name: &'static str,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub time: &'static str,
    pub color: u32,
}

impl ReadReceipt {
    pub const fn new(name: &'static str, time: &'static str, color: u32) -> Self {
        Self { name, time, color }
    }
}

/// 话题里的一条回复：复用消息的最小展示字段，不参与主消息列表。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::ThreadReplyOwned")]
pub struct ThreadReply {
    #[serde(with = "crate::data::persist::leaked_str")]
    pub author: &'static str,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub time: &'static str,
    pub text: String,
    #[serde(with = "crate::data::persist::rgba_u32")]
    pub color: Rgba,
}

impl ThreadReply {
    pub fn new(
        author: &'static str,
        time: &'static str,
        text: impl Into<String>,
        color: u32,
    ) -> Self {
        Self {
            author,
            time,
            text: text.into(),
            color: rgb(color),
        }
    }
}

/// 挂在某条主消息上的话题：root_index 是它在当前会话消息列表里的下标。
#[derive(Clone, Serialize, Deserialize)]
pub struct ChatThread {
    #[serde(default)]
    pub id: String,
    pub root_index: usize,
    pub title: String,
    pub replies: Vec<ThreadReply>,
}

impl ChatThread {
    pub fn new(
        root_index: usize,
        title: impl Into<String>,
        replies: Vec<ThreadReply>,
    ) -> Self {
        Self {
            id: String::new(),
            root_index,
            title: title.into(),
            replies,
        }
    }
}

/// 聊天消息。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::MessageOwned")]
pub struct Message {
    /// 后端消息 id；本地乐观消息为空，成功后替换。
    #[serde(default)]
    pub id: String,
    /// 幂等重试用的客户端 nonce；仅本地乐观消息使用。
    #[serde(default)]
    pub client_nonce: Option<String>,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub author: &'static str,
    /// 作者是机器人 / Webhook 消息，用于「BOT」徽标。
    #[serde(default)]
    pub is_bot: bool,
    /// Webhook 名称（payload.webhook_name），非空时显示「via 名称」。
    #[serde(default)]
    pub webhook_name: String,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub time: &'static str,
    pub text: String,
    #[serde(default)]
    pub translation: String,
    #[serde(default)]
    pub translation_lang: String,
    #[serde(with = "crate::data::persist::rgba_u32")]
    pub color: Rgba,
    pub grouped: bool,
    pub reactions: Vec<Reaction>,
    pub pinned: bool,
    pub attachment: Option<Attachment>,
    /// 全部附件（服务端可能一条消息带多个）；旧快照为空时回退到 `attachment`。
    pub attachments: Vec<Attachment>,
    /// 贴纸消息：正文通常为空，只渲染贴纸卡。
    pub sticker: Option<Sticker>,
    /// GIF 消息：正文通常为空，只渲染 GIF 卡（Demo 为色块占位）。
    pub gif: Option<Gif>,
    /// 链接预览；服务端异步抓取后通过 MESSAGE_UPDATE 补上。
    pub link_preview: Option<LinkPreview>,
    /// 语音消息：音频地址与时长。
    #[serde(default)]
    pub voice: Option<VoiceMessage>,
    /// 编辑历史：每次成功编辑前把旧正文存一份；非空即显示「已编辑」。
    pub edit_history: Vec<EditRevision>,
    /// 服务端标记曾经编辑过；历史按需拉取，避免列表首屏过大。
    #[serde(default)]
    pub edited: bool,
    /// 转发来源；Some 时正文上方显示「转发自 …」。
    pub forwarded: Option<ForwardOrigin>,
    /// 回复引用；Some 时正文上方显示「回复 @作者：摘要」。
    pub reply_to: Option<ReplyRef>,
    /// 自己发出的消息的送达状态；他人消息保持默认的「已发送」但不渲染。
    pub delivery: DeliveryStatus,
    /// 已读者列表，非空时状态行可点开详情。
    pub readers: Vec<ReadReceipt>,
    /// 投票消息：正文可作为投票标题，另渲染投票卡。
    pub poll: Option<Poll>,
    /// 通话摘要卡片：来自服务端 `type=call` 消息。
    #[serde(default)]
    pub call: Option<CallSummary>,
}

/// 通话摘要卡片。
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CallSummary {
    #[serde(default)]
    pub call_id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub outcome: String,
    #[serde(default)]
    pub duration_secs: u64,
    #[serde(default)]
    pub participants: Vec<CallSummaryParticipant>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CallSummaryParticipant {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: u32,
    /// 参与者本次通话的停留时长（秒）；未接通为 0。
    #[serde(default)]
    pub duration_secs: u64,
}

impl Message {
    pub fn new(author: &'static str, time: &'static str, text: impl Into<String>, color: u32) -> Self {
        Self {
            id: String::new(),
            client_nonce: None,
            author,
            is_bot: false,
            webhook_name: String::new(),
            time,
            text: text.into(),
            translation: String::new(),
            translation_lang: String::new(),
            color: rgb(color),
            grouped: false,
            reactions: Vec::new(),
            pinned: false,
            attachment: None,
            attachments: Vec::new(),
            sticker: None,
            gif: None,
            link_preview: None,
            voice: None,
            edit_history: Vec::new(),
            edited: false,
            forwarded: None,
            reply_to: None,
            delivery: DeliveryStatus::Sent,
            readers: Vec::new(),
            poll: None,
            call: None,
        }
    }

    pub fn grouped(mut self) -> Self {
        self.grouped = true;
        self
    }

    pub fn pinned(mut self) -> Self {
        self.pinned = true;
        self
    }

    pub fn reaction(mut self, emoji: &'static str, count: usize) -> Self {
        self.reactions.push(Reaction {
            emoji,
            count,
            mine: false,
        });
        self
    }

    /// 挂一张贴纸（消息正文可为空）。
    pub fn sticker(mut self, sticker: Sticker) -> Self {
        self.sticker = Some(sticker);
        self
    }

    /// 挂一个 GIF（消息正文可为空）。
    pub fn gif(mut self, gif: Gif) -> Self {
        self.gif = Some(gif);
        self
    }

    /// 挂一张投票卡（正文可作为投票说明）。
    pub fn poll(mut self, poll: Poll) -> Self {
        self.poll = Some(poll);
        self
    }

    /// 追加一个编辑前的历史版本。
    pub fn revised(mut self, text: impl Into<String>, time: &'static str) -> Self {
        self.edit_history.push(EditRevision {
            text: text.into(),
            time,
        });
        self
    }

    /// 是否编辑过（有历史版本即视为编辑过）。
    pub fn is_edited(&self) -> bool {
        self.edited || !self.edit_history.is_empty()
    }

    pub fn attachment(mut self, attachment: Attachment) -> Self {
        self.attachments = vec![attachment.clone()];
        self.attachment = Some(attachment);
        self
    }

    /// 标记为转发消息，并记录来源。
    pub fn forwarded(mut self, origin: ForwardOrigin) -> Self {
        self.forwarded = Some(origin);
        self
    }

    /// 标记为回复消息，记录被回复作者与摘要。
    pub fn replying_to(mut self, author: &'static str, excerpt: impl Into<String>) -> Self {
        self.reply_to = Some(ReplyRef {
            author,
            excerpt: excerpt.into(),
            message_id: None,
        });
        self
    }

    /// 标记为已送达（尚未有人读）。
    pub fn delivered(mut self) -> Self {
        self.delivery = DeliveryStatus::Delivered;
        self
    }

    /// 标记为已读并记录读者；空列表按「已送达」处理。
    pub fn read_by(mut self, readers: Vec<ReadReceipt>) -> Self {
        self.delivery = if readers.is_empty() {
            DeliveryStatus::Delivered
        } else {
            DeliveryStatus::Read
        };
        self.readers = readers;
        self
    }
}

/// 用户在线状态：影响头像状态点与底部状态文字。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserStatus {
    Online,
    Idle,
    Dnd,
    Invisible,
}

impl Default for UserStatus {
    fn default() -> Self {
        UserStatus::Online
    }
}

impl UserStatus {
    pub fn label(self) -> &'static str {
        match self {
            UserStatus::Online => "在线",
            UserStatus::Idle => "闲置",
            UserStatus::Dnd => "请勿打扰",
            UserStatus::Invisible => "隐身",
        }
    }

    /// Discord 标准状态色。
    pub fn color(self) -> u32 {
        match self {
            UserStatus::Online => 0x23a55a,
            UserStatus::Idle => 0xf0b232,
            UserStatus::Dnd => 0xf23f43,
            UserStatus::Invisible => 0x80848e,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChannelKind {
    Text,
    Voice,
    /// 论坛频道：不承载聊天消息，而是展示可按标签/热度排序的帖子列表。
    Forum,
    /// Stage 频道：语音房间 + 发言者/听众。
    Stage,
}

/// 频道通知级别。`Inherit` 表示跟随服务器默认，其余三级各自生效。
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum NotifyLevel {
    #[default]
    Inherit,
    All,
    Mentions,
    Nothing,
}

impl NotifyLevel {
    /// 单选项标题。
    pub fn label(self) -> &'static str {
        match self {
            NotifyLevel::Inherit => "使用服务器默认",
            NotifyLevel::All => "全部消息",
            NotifyLevel::Mentions => "仅 @提及",
            NotifyLevel::Nothing => "关闭通知",
        }
    }

    /// 单选项副标题，解释该级别具体会推什么。
    pub fn hint(self) -> &'static str {
        match self {
            NotifyLevel::Inherit => "跟随时通知设置，不做单独覆盖",
            NotifyLevel::All => "每条新消息都提醒",
            NotifyLevel::Mentions => "只有提到你或 @所有人 时提醒",
            NotifyLevel::Nothing => "不提醒，侧栏仅显示灰点",
        }
    }

    /// 菜单里的一行摘要（「通知设置 · 仅 @提及」）。
    pub fn short(self) -> &'static str {
        match self {
            NotifyLevel::Inherit => "跟随服务器",
            NotifyLevel::All => "全部消息",
            NotifyLevel::Mentions => "仅 @提及",
            NotifyLevel::Nothing => "已静音",
        }
    }

    /// 是否算静音：静音频道在侧栏显示铃铛斜线、未读角标置灰。
    pub fn is_muted(self) -> bool {
        self == NotifyLevel::Nothing
    }

    /// 稳定的索引，供单选项遍历与回调传值。
    pub fn index(self) -> usize {
        match self {
            NotifyLevel::Inherit => 0,
            NotifyLevel::All => 1,
            NotifyLevel::Mentions => 2,
            NotifyLevel::Nothing => 3,
        }
    }
}

/// 频道（文字或语音）。
#[derive(Clone, Serialize, Deserialize)]
pub struct Channel {
    pub name: String,
    pub kind: ChannelKind,
    pub unread: usize,
    pub topic: String,
    pub notify: NotifyLevel,
    /// 语音/Stage 频道人数上限；0 表示不限。
    pub user_limit: u8,
    /// 语音/Stage 频道状态文本；空表示未设置。
    pub voice_status: String,
}

impl Channel {
    pub fn text(name: &str, topic: &str) -> Self {
        Self {
            name: name.into(),
            kind: ChannelKind::Text,
            unread: 0,
            topic: topic.into(),
            notify: NotifyLevel::Inherit,
            user_limit: 0,
            voice_status: String::new(),
        }
    }

    pub fn voice(name: &str) -> Self {
        Self {
            name: name.into(),
            kind: ChannelKind::Voice,
            unread: 0,
            topic: String::new(),
            notify: NotifyLevel::Inherit,
            user_limit: 0,
            voice_status: String::new(),
        }
    }

    pub fn stage(name: &str) -> Self {
        Self {
            name: name.into(),
            kind: ChannelKind::Stage,
            unread: 0,
            topic: String::new(),
            notify: NotifyLevel::Inherit,
            user_limit: 0,
            voice_status: String::new(),
        }
    }

    pub fn forum(name: &str, topic: &str) -> Self {
        Self {
            name: name.into(),
            kind: ChannelKind::Forum,
            unread: 0,
            topic: topic.into(),
            notify: NotifyLevel::Inherit,
            user_limit: 0,
            voice_status: String::new(),
        }
    }

    /// 种子数据里给某频道预设通知级别，用来演示静音态。
    pub fn notify(mut self, level: NotifyLevel) -> Self {
        self.notify = level;
        self
    }

    pub fn unread(mut self, count: usize) -> Self {
        self.unread = count;
        self
    }
}

/// 频道分类。名称用 String，支持运行时重命名。
#[derive(Clone, Serialize, Deserialize)]
pub struct Category {
    pub name: String,
    pub channels: Vec<Channel>,
}

impl Category {
    pub fn new(name: impl Into<String>, channels: Vec<Channel>) -> Self {
        Self {
            name: name.into(),
            channels,
        }
    }
}

fn default_true() -> bool {
    true
}

/// 服务器。名称与徽标用 String，支持运行时新建。
#[derive(Clone, Serialize, Deserialize)]
pub struct Server {
    pub name: String,
    pub badge: String,
    pub color: u32,
    /// 上传的服务器图标 URL；空时使用首字符徽标。
    #[serde(default)]
    pub icon_url: String,
    #[serde(default)]
    pub banner_url: String,
    /// 服务器默认通知级别：频道选「跟随服务器」时继承这个值；`Nothing` 等同服务器静音。
    pub notify: NotifyLevel,
    /// 服务器简介，在服务器设置「概览」里展示与编辑。
    pub description: String,
    /// 发言验证等级：0 无 / 1 邮箱 / 2 邮箱+5 分钟 / 3 邮箱+10 分钟。
    #[serde(default)]
    pub verification_level: u8,
    /// 发现页加入是否需要管理员审批。
    #[serde(default)]
    pub join_approval: bool,
    /// 入群问题（可选，最多 200 字）。
    #[serde(default)]
    pub join_question: String,
    /// 多个入群问题（最多 3 个）；旧数据可能只有 `join_question`。
    #[serde(default)]
    pub join_questions: Vec<String>,
    /// 新成员加入时是否通知所有者。
    #[serde(default = "default_true")]
    pub join_notify: bool,
    /// 新成员加入时自动分配的角色 ID。
    #[serde(default)]
    pub join_role_ids: Vec<String>,
    /// 成员可自行领取的角色 ID。
    #[serde(default)]
    pub self_role_ids: Vec<String>,
    /// 新成员欢迎消息落地频道；None 表示关闭。
    #[serde(default)]
    pub welcome_channel_id: Option<String>,
    /// 欢迎语模板；空字符串使用默认文案。
    #[serde(default)]
    pub welcome_message_template: String,
    pub categories: Vec<Category>,
}

impl Server {
    /// 用名称首字符作为徽标创建一个带默认文字频道的新服务器。
    pub fn new(name: impl Into<String>, color: u32) -> Self {
        let name = name.into();
        let badge = name.chars().next().unwrap_or('?').to_string();
        Self {
            name,
            badge,
            color,
            icon_url: String::new(),
            banner_url: String::new(),
            notify: NotifyLevel::All,
            description: "刚创建的新服务器，快去邀请朋友吧。".into(),
            verification_level: 0,
            join_approval: false,
            join_question: String::new(),
            join_questions: Vec::new(),
            join_notify: true,
            join_role_ids: Vec::new(),
            self_role_ids: Vec::new(),
            welcome_channel_id: None,
            welcome_message_template: String::new(),
            categories: vec![Category::new(
                "文字频道",
                vec![Channel::text("闲聊", "欢迎来到新服务器")],
            )],
        }
    }
}

/// 邀请链接的有效期选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InviteExpiry {
    ThirtyMinutes,
    OneHour,
    SixHours,
    TwelveHours,
    OneDay,
    SevenDays,
    Never,
}

impl InviteExpiry {
    /// 表单里按顺序展示的全部选项。
    pub const ALL: [InviteExpiry; 7] = [
        InviteExpiry::ThirtyMinutes,
        InviteExpiry::OneHour,
        InviteExpiry::SixHours,
        InviteExpiry::TwelveHours,
        InviteExpiry::OneDay,
        InviteExpiry::SevenDays,
        InviteExpiry::Never,
    ];

    pub fn label(self) -> &'static str {
        match self {
            InviteExpiry::ThirtyMinutes => "30 分钟",
            InviteExpiry::OneHour => "1 小时",
            InviteExpiry::SixHours => "6 小时",
            InviteExpiry::TwelveHours => "12 小时",
            InviteExpiry::OneDay => "1 天",
            InviteExpiry::SevenDays => "7 天",
            InviteExpiry::Never => "永不",
        }
    }

    /// 有效期分钟数；0 表示永不过期。
    pub fn minutes(self) -> u32 {
        match self {
            InviteExpiry::ThirtyMinutes => 30,
            InviteExpiry::OneHour => 60,
            InviteExpiry::SixHours => 6 * 60,
            InviteExpiry::TwelveHours => 12 * 60,
            InviteExpiry::OneDay => 24 * 60,
            InviteExpiry::SevenDays => 7 * 24 * 60,
            InviteExpiry::Never => 0,
        }
    }
}

/// 一条服务器邀请。Demo 里只在本机生成与撤销，不真正走后端。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::InviteOwned")]
pub struct Invite {
    /// 邀请码，链接即 `discord.gg/{code}`。
    pub code: String,
    /// 所属服务器名；与消息键一致，按名称归属。
    pub server: String,
    /// 邀请着陆的文字频道名。
    pub channel: String,
    /// 创建者显示名。
    #[serde(with = "crate::data::persist::leaked_str")]
    pub inviter: &'static str,
    /// 已被使用次数。
    pub uses: u32,
    /// 最大使用次数；0 表示不限。
    pub max_uses: u32,
    pub expiry: InviteExpiry,
    /// 创建于多少分钟前（演示值是静态的，新建的从 0 开始）。
    pub created_minutes: u32,
}

impl Invite {
    pub fn link(&self) -> String {
        format!("discord.gg/{}", self.code)
    }

    /// 次数已用满（不限次数时永远为 false）。
    pub fn used_up(&self) -> bool {
        self.max_uses > 0 && self.uses >= self.max_uses
    }

    pub fn expired(&self) -> bool {
        let total = self.expiry.minutes();
        total > 0 && self.created_minutes >= total
    }

    /// 失效状态标签；仍有效时返回 None。
    pub fn status(&self) -> Option<&'static str> {
        if self.expired() {
            Some("已过期")
        } else if self.used_up() {
            Some("已用完")
        } else {
            None
        }
    }

    /// 使用次数文案：`3 / 10` 或 `3 / 不限`。
    pub fn uses_label(&self) -> String {
        if self.max_uses == 0 {
            format!("{} / 不限", self.uses)
        } else {
            format!("{} / {}", self.uses, self.max_uses)
        }
    }

    /// 有效期文案：剩余时间 / 已过期 / 永不过期。
    pub fn expiry_label(&self) -> String {
        let total = self.expiry.minutes();
        if total == 0 {
            return "永不过期".into();
        }
        if self.created_minutes >= total {
            return "已过期".into();
        }
        let left = total - self.created_minutes;
        if left < 60 {
            format!("{left} 分钟后过期")
        } else if left < 24 * 60 {
            format!("{} 小时后过期", left / 60)
        } else {
            format!("{} 天后过期", left / (24 * 60))
        }
    }
}

/// 审核日志的类别：决定筛选条、图标与配色。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum AuditKind {
    Server,
    Channel,
    Role,
    Member,
    Invite,
    Emoji,
}

impl AuditKind {
    /// 全部类别，顺序即筛选条的展示顺序。
    pub const ALL: [AuditKind; 6] = [
        AuditKind::Server,
        AuditKind::Channel,
        AuditKind::Role,
        AuditKind::Member,
        AuditKind::Invite,
        AuditKind::Emoji,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AuditKind::Server => "服务器",
            AuditKind::Channel => "频道",
            AuditKind::Role => "角色",
            AuditKind::Member => "成员",
            AuditKind::Invite => "邀请",
            AuditKind::Emoji => "表情",
        }
    }

    /// 行首图标的底色。
    pub fn color(self) -> u32 {
        match self {
            AuditKind::Server => 0x5865f2,
            AuditKind::Channel => 0x00a8fc,
            AuditKind::Role => 0xfaa61c,
            AuditKind::Member => 0xf23f43,
            AuditKind::Invite => 0x57f287,
            AuditKind::Emoji => 0xeb459e,
        }
    }
}

/// 一条审核日志。全部字段都是自有 String，可直接派发 serde，无需 `*Owned` 镜像。
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct AuditEntry {
    /// 服务端条目 ID，用于分页游标；本地演示为空。
    #[serde(default)]
    pub id: String,
    /// 全局递增序号：越大越新，同时用来推算「多久以前」。
    pub seq: u32,
    pub kind: AuditKind,
    /// 操作者显示名。
    pub actor: String,
    /// 做了什么，如「更新了服务器名称」。
    pub action: String,
    /// 具体内容，如「开发者社区 → Dev Community」；允许为空。
    pub detail: String,
    /// 关联目标 ID（成员/角色/频道）；可为空。
    #[serde(default)]
    pub target: String,
    /// 服务端创建时间（ISO）；本地演示日志为空。
    #[serde(default)]
    pub created_at: String,
    /// 距创建时间的分钟数，用于时间范围筛选。
    #[serde(default)]
    pub minutes_ago: u32,
}

impl AuditEntry {
    pub fn new(
        seq: u32,
        kind: AuditKind,
        actor: impl Into<String>,
        action: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            id: String::new(),
            seq,
            kind,
            actor: actor.into(),
            action: action.into(),
            detail: detail.into(),
            target: String::new(),
            created_at: String::new(),
            minutes_ago: 0,
        }
    }

    /// 展示时间：有真实创建时间时显示 MM-DD HH:MM，否则回退序号相对时间。
    pub fn display_time(&self, newest: u32) -> String {
        if self.created_at.len() >= 16 {
            return self
                .created_at
                .get(5..16)
                .unwrap_or("")
                .replace('T', " ");
        }
        self.time_label(newest)
    }

    /// 相对时间文案：最新一条是「刚刚」，其余按序号差推分钟 / 小时 / 天。
    /// 序号差当作「中间隔了几次操作」，每次操作按一分钟计。
    pub fn time_label(&self, newest: u32) -> String {
        let diff = newest.saturating_sub(self.seq);
        match diff {
            0 => "刚刚".into(),
            1..=59 => format!("{diff} 分钟前"),
            60..=1439 => format!("{} 小时前", diff / 60),
            _ => format!("{} 天前", diff / (24 * 60)),
        }
    }
}

/// 全量搜索的一条命中结果（跨频道 / 私信）。
#[derive(Clone)]
pub struct SearchHit {
    /// 命中消息 id（用于跳转定位）。
    pub message_id: String,
    /// 频道所属服务器名；私信结果固定为「私信」。
    pub server: String,
    /// 频道名；私信结果为好友名。
    pub channel: String,
    pub is_dm: bool,
    pub author: &'static str,
    pub time: &'static str,
    pub text: String,
    pub color: Rgba,
}

impl SearchHit {
    /// 结果行的归属标签：服务器频道用「服务器 ▸ #频道」，私信用「私信 ▸ 好友」。
    pub fn scope_label(&self) -> String {
        if self.is_dm {
            format!("私信 ▸ {}", self.channel)
        } else {
            format!("{} ▸ #{}", self.server, self.channel)
        }
    }
}

fn default_folder_color() -> u32 {
    0x5865F2
}

/// 可分享的服务器结构模板（分类/频道，不含成员与消息）。
#[derive(Clone)]
pub struct SavedServerTemplate {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: String,
    pub usage_count: u32,
    pub categories: u32,
    pub channels: u32,
}

/// 模板结构预览：分类与频道（只用于新建前展示）。
#[derive(Clone)]
pub struct TemplatePreviewChannel {
    pub name: String,
    pub kind: String,
}

#[derive(Clone)]
pub struct TemplatePreviewCategory {
    pub name: String,
    pub channels: Vec<TemplatePreviewChannel>,
}

/// 成员审核备注：仅对具备审核权限的成员可见。
#[derive(Clone)]
pub struct MemberNote {
    pub id: String,
    pub content: String,
    pub created_at: String,
    pub author_id: String,
    pub author_name: String,
    pub author_color: u32,
    pub can_delete: bool,
    pub archived: bool,
}

/// 用户自定义的服务器文件夹；`server_names` 是本地展示用的服务器名，
/// `server_ids` 是服务端同步用的稳定标识。
#[derive(Clone, Serialize, Deserialize)]
pub struct ServerFolder {
    pub id: String,
    pub name: String,
    #[serde(default = "default_folder_color")]
    pub color: u32,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub position: i32,
    #[serde(default)]
    pub server_ids: Vec<String>,
    #[serde(default)]
    pub server_names: Vec<String>,
}

/// 探索页里的公开服务器卡片。joined 表示是否已加入（加入后会进入服务器栏）。
#[derive(Clone)]
pub struct DiscoverServer {
    pub id: String,
    pub name: String,
    pub badge: String,
    pub color: u32,
    pub icon_url: String,
    pub category: &'static str,
    pub members: usize,
    pub description: String,
    pub tags: Vec<String>,
    pub joined: bool,
    pub reason: String,
    pub join_approval: bool,
    pub join_question: String,
    pub join_questions: Vec<String>,
}

impl DiscoverServer {
    pub fn new(
        name: &str,
        color: u32,
        category: &'static str,
        members: usize,
        description: &str,
    ) -> Self {
        Self {
            id: String::new(),
            name: name.into(),
            badge: name.chars().next().unwrap_or('?').to_string(),
            color,
            icon_url: String::new(),
            category,
            members,
            description: description.into(),
            tags: Vec::new(),
            joined: false,
            join_approval: false,
            join_question: String::new(),
            join_questions: Vec::new(),
            reason: String::new(),
        }
    }
}

/// 服务器角色：名称 + 颜色。成员按**角色名**归属，改名时由 app 层同步所有成员。
#[derive(Clone, Serialize, Deserialize)]
pub struct Role {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub color: u32,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub is_everyone: bool,
}

impl Role {
    pub fn new(name: impl Into<String>, color: u32) -> Self {
        Self {
            id: String::new(),
            name: name.into(),
            color,
            icon: String::new(),
            is_everyone: false,
        }
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }
}

/// 角色权限的三态。`Unset` 表示继承服务器默认，`Allow` / `Deny` 为显式覆盖。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum PermissionState {
    #[default]
    Unset,
    Allow,
    Deny,
}

impl PermissionState {
    /// 按钮/单元格文案。
    pub fn label(self) -> &'static str {
        match self {
            PermissionState::Unset => "继承",
            PermissionState::Allow => "允许",
            PermissionState::Deny => "拒绝",
        }
    }

    /// 服务端覆盖值。
    pub fn api_value(self) -> &'static str {
        match self {
            PermissionState::Unset => "inherit",
            PermissionState::Allow => "allow",
            PermissionState::Deny => "deny",
        }
    }

    /// 从服务端覆盖值解析。
    pub fn from_api(value: &str) -> Self {
        match value {
            "allow" => PermissionState::Allow,
            "deny" => PermissionState::Deny,
            _ => PermissionState::Unset,
        }
    }

    /// 点击时在 继承 → 允许 → 拒绝 → 继承 之间循环。
    pub fn next(self) -> Self {
        match self {
            PermissionState::Unset => PermissionState::Allow,
            PermissionState::Allow => PermissionState::Deny,
            PermissionState::Deny => PermissionState::Unset,
        }
    }
}

/// 频道权限向导展示的高频权限。
pub const CHANNEL_PERMISSIONS: [(&str, &str); 6] = [
    ("VIEW_CHANNEL", "查看频道"),
    ("SEND_MESSAGES", "发送消息"),
    ("ADD_REACTIONS", "添加反应"),
    ("ATTACH_FILES", "附加文件"),
    ("MANAGE_MESSAGES", "管理消息"),
    ("CONNECT", "连接语音"),
];

/// 权限分组：决定权限矩阵里的分组标题与顺序。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PermissionGroup {
    General,
    Text,
    Voice,
    Advanced,
}

impl PermissionGroup {
    /// 全部分组，顺序即矩阵展示顺序。
    pub const ALL: [PermissionGroup; 4] = [
        PermissionGroup::General,
        PermissionGroup::Text,
        PermissionGroup::Voice,
        PermissionGroup::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PermissionGroup::General => "通用权限",
            PermissionGroup::Text => "文字频道",
            PermissionGroup::Voice => "语音频道",
            PermissionGroup::Advanced => "高级权限",
        }
    }
}

/// 一条权限位的静态定义。`key` 是持久化用的稳定键，改动会破坏旧快照里的设置。
#[derive(Clone, Copy)]
pub struct PermissionDef {
    pub key: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub group: PermissionGroup,
}

/// 权限清单：键位与 `server/app/services/permissions.py` 的 `PERMISSIONS` 完全一致。
pub const PERMISSIONS: &[PermissionDef] = &[
    PermissionDef {
        key: "VIEW_CHANNEL",
        label: "查看频道",
        hint: "在服务器栏看到并进入频道",
        group: PermissionGroup::General,
    },
    PermissionDef {
        key: "CREATE_INVITE",
        label: "创建邀请",
        hint: "生成邀请链接并邀请他人加入",
        group: PermissionGroup::General,
    },
    PermissionDef {
        key: "SEND_MESSAGES",
        label: "发送消息",
        hint: "在文字频道发送消息与附件",
        group: PermissionGroup::Text,
    },
    PermissionDef {
        key: "MENTION_EVERYONE",
        label: "提及所有人",
        hint: "使用 @everyone 与 @here",
        group: PermissionGroup::Text,
    },
    PermissionDef {
        key: "CONNECT_VOICE",
        label: "连接语音",
        hint: "加入语音频道",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "SPEAK",
        label: "语音发言",
        hint: "在语音频道中说话",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "REQUEST_TO_SPEAK",
        label: "请求发言",
        hint: "在 Stage 申请上麦发言",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "USE_SOUNDBOARD",
        label: "使用音板",
        hint: "在语音频道播放服务器音板音效",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "MUTE_MEMBERS",
        label: "静音成员",
        hint: "服务器静音成员并关闭其摄像头或共享",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "DEAFEN_MEMBERS",
        label: "Deafen 成员",
        hint: "让成员无法听到语音中的其他人",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "MOVE_MEMBERS",
        label: "移动成员",
        hint: "把成员移到其他语音频道或移出语音",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "SET_VOICE_CHANNEL_STATUS",
        label: "设置语音频道状态",
        hint: "在语音频道下方设置状态文本",
        group: PermissionGroup::Voice,
    },
    PermissionDef {
        key: "MANAGE_MESSAGES",
        label: "管理消息",
        hint: "删除他人消息与置顶消息",
        group: PermissionGroup::Advanced,
    },
    PermissionDef {
        key: "MANAGE_CHANNELS",
        label: "管理频道",
        hint: "创建、编辑与删除频道",
        group: PermissionGroup::Advanced,
    },
    PermissionDef {
        key: "MANAGE_ROLES",
        label: "管理角色",
        hint: "创建、修改和分配角色",
        group: PermissionGroup::Advanced,
    },
    PermissionDef {
        key: "MANAGE_SERVER",
        label: "管理服务器",
        hint: "修改服务器名称、图标与设置",
        group: PermissionGroup::Advanced,
    },
    PermissionDef {
        key: "KICK_MEMBERS",
        label: "移出成员",
        hint: "把成员移出服务器",
        group: PermissionGroup::Advanced,
    },
    PermissionDef {
        key: "BAN_MEMBERS",
        label: "封禁成员",
        hint: "封禁成员并阻止其重新加入",
        group: PermissionGroup::Advanced,
    },
    PermissionDef {
        key: "ADMINISTRATOR",
        label: "管理员",
        hint: "拥有全部权限，仅授予可信成员",
        group: PermissionGroup::Advanced,
    },
];

#[cfg(test)]
mod permission_tests {
    use super::PERMISSIONS;

    #[test]
    fn permission_keys_match_server_contract() {
        let keys: Vec<&str> = PERMISSIONS.iter().map(|item| item.key).collect();
        assert_eq!(
            keys,
            vec![
                "VIEW_CHANNEL",
                "CREATE_INVITE",
                "SEND_MESSAGES",
                "MENTION_EVERYONE",
                "CONNECT_VOICE",
                "SPEAK",
                "REQUEST_TO_SPEAK",
                "USE_SOUNDBOARD",
                "MUTE_MEMBERS",
                "DEAFEN_MEMBERS",
                "MOVE_MEMBERS",
                "SET_VOICE_CHANNEL_STATUS",
                "MANAGE_MESSAGES",
                "MANAGE_CHANNELS",
                "MANAGE_ROLES",
                "MANAGE_SERVER",
                "KICK_MEMBERS",
                "BAN_MEMBERS",
                "ADMINISTRATOR",
            ]
        );
    }
}

/// 一个角色对一条权限的设置。只保存非默认项；查不到的键一律按 `Unset` 处理。
#[derive(Clone, Serialize, Deserialize)]
pub struct PermissionGrant {
    pub role: String,
    pub permission: String,
    pub state: PermissionState,
}

impl PermissionGrant {
    pub fn new(role: impl Into<String>, permission: impl Into<String>, state: PermissionState) -> Self {
        Self {
            role: role.into(),
            permission: permission.into(),
            state,
        }
    }
}

/// 自动审核规则命中关键词后的处理方式。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AutoModAction {
    /// 拦截：消息不会被发送，原文保留在输入框。
    Block,
    /// 警告：消息照常发送，同时给一条提示。
    Warn,
}

impl AutoModAction {
    pub fn label(self) -> &'static str {
        match self {
            AutoModAction::Block => "拦截消息",
            AutoModAction::Warn => "发出警告",
        }
    }
}

/// 一条自动审核规则：名字 + 说明 + 关键词清单 + 处理方式 + 是否启用。
/// 全部字段自有，serde 直接派生，无需 `*Owned` 镜像。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AutoModRule {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub description: String,
    pub keywords: Vec<String>,
    pub action: AutoModAction,
    #[serde(default = "default_automod_enabled")]
    pub enabled: bool,
    #[serde(default = "default_automod_trigger")]
    pub trigger: String,
    #[serde(default)]
    pub allow_domains: Vec<String>,
    #[serde(default)]
    pub max_links: u32,
    #[serde(default = "default_mention_limit")]
    pub mention_limit: u32,
    #[serde(default = "default_rate_limit")]
    pub rate_limit: u32,
    #[serde(default = "default_rate_window")]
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
    #[serde(default = "default_holiday_mode")]
    pub holiday_mode: String,
}

fn default_holiday_mode() -> String {
    "normal".into()
}

fn default_automod_trigger() -> String {
    "keyword".into()
}

fn default_mention_limit() -> u32 {
    5
}

fn default_rate_limit() -> u32 {
    10
}

fn default_rate_window() -> u32 {
    10
}

fn default_automod_enabled() -> bool {
    true
}

impl AutoModRule {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        keywords: &[&str],
        action: AutoModAction,
        enabled: bool,
    ) -> Self {
        Self {
            id: String::new(),
            name: name.into(),
            description: description.into(),
            keywords: keywords.iter().map(|key| (*key).to_string()).collect(),
            action,
            enabled,
            trigger: "keyword".into(),
            allow_domains: Vec::new(),
            max_links: 0,
            mention_limit: 5,
            rate_limit: 10,
            rate_window_seconds: 10,
            exempt_role_ids: Vec::new(),
            exempt_channel_ids: Vec::new(),
            exempt_category_ids: Vec::new(),
            active_from: String::new(),
            active_until: String::new(),
            daily_from: String::new(),
            daily_until: String::new(),
            daily_days: Vec::new(),
            holiday_mode: "normal".into(),
        }
    }

    /// 触发条件的中文名。
    pub fn trigger_label(&self) -> &'static str {
        match self.trigger.as_str() {
            "link" => "链接",
            "mention_spam" => "提及刷屏",
            "rate" => "消息频率",
            _ => "关键词",
        }
    }

    /// 文本是否命中任一关键词（大小写不敏感）；返回命中的原始关键词。
    pub fn matched_keyword(&self, text: &str) -> Option<&str> {
        let lower = text.to_lowercase();
        self.keywords
            .iter()
            .find(|keyword| !keyword.is_empty() && lower.contains(&keyword.to_lowercase()))
            .map(|keyword| keyword.as_str())
    }
}

/// 投票的单个选项：`voters` 存投票者身份键（"你"表示本机用户），
/// 用名单而非纯计数，既能显示票数也能判断"我是否已投 / 投了哪项"。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PollOption {
    #[serde(default)]
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub voters: Vec<String>,
}

impl PollOption {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            label: label.into(),
            voters: Vec::new(),
        }
    }
}

/// 一条投票：问题 + 选项 + 是否多选 + 是否已结束。
/// 全部字段自有，serde 直接派生，无需 `*Owned` 镜像。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Poll {
    #[serde(default)]
    pub id: String,
    pub question: String,
    pub options: Vec<PollOption>,
    #[serde(default)]
    pub multiple: bool,
    #[serde(default)]
    pub closed: bool,
}

impl Poll {
    pub fn new(question: impl Into<String>, labels: &[&str], multiple: bool) -> Self {
        Self {
            id: String::new(),
            question: question.into(),
            options: labels.iter().map(|label| PollOption::new(*label)).collect(),
            multiple,
            closed: false,
        }
    }

    /// 总票数（含重复投票者在不同选项上的票）。
    pub fn total_votes(&self) -> usize {
        self.options.iter().map(|option| option.voters.len()).sum()
    }

    pub fn option_votes(&self, index: usize) -> usize {
        self.options
            .get(index)
            .map(|option| option.voters.len())
            .unwrap_or(0)
    }

    /// 某选项的得票百分比（总票为 0 时返回 0）。
    pub fn percent(&self, index: usize) -> usize {
        let total = self.total_votes();
        if total == 0 {
            0
        } else {
            self.option_votes(index) * 100 / total
        }
    }

    /// 某个投票者投了哪些选项的下标。
    pub fn voted_options(&self, voter: &str) -> Vec<usize> {
        self.options
            .iter()
            .enumerate()
            .filter(|(_, option)| option.voters.iter().any(|name| name == voter))
            .map(|(index, _)| index)
            .collect()
    }

    /// 当前领先选项的下标集合（并列可能多个；无人投票时为空）。
    pub fn leading_options(&self) -> Vec<usize> {
        let max = self.options.iter().map(|option| option.voters.len()).max().unwrap_or(0);
        if max == 0 {
            return Vec::new();
        }
        self.options
            .iter()
            .enumerate()
            .filter(|(_, option)| option.voters.len() == max)
            .map(|(index, _)| index)
            .collect()
    }
}

/// 服务器活动分类：决定卡片图标与配色。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EventCategory {
    Game,
    Voice,
    Community,
    Other,
}

impl EventCategory {
    pub const ALL: [EventCategory; 4] = [
        EventCategory::Game,
        EventCategory::Voice,
        EventCategory::Community,
        EventCategory::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EventCategory::Game => "游戏",
            EventCategory::Voice => "语音",
            EventCategory::Community => "社区",
            EventCategory::Other => "其他",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            EventCategory::Game => 0x5865f2,
            EventCategory::Voice => 0x57f287,
            EventCategory::Community => 0xeb459e,
            EventCategory::Other => 0xfaa61c,
        }
    }
}

/// 活动状态：由开始时间相对当前分钟的位置推算（见 `ServerEvent::status`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ServerEventStatus {
    Upcoming,
    Live,
    Ended,
}

impl ServerEventStatus {
    pub fn label(self) -> &'static str {
        match self {
            ServerEventStatus::Upcoming => "即将开始",
            ServerEventStatus::Live => "进行中",
            ServerEventStatus::Ended => "已结束",
        }
    }
}

/// 一条服务器活动（Discord Scheduled Event 的本地演示）。
/// 时间用「距现在多少分钟」的相对值，和审核日志一样不依赖真实时钟；
/// 全部字段自有，serde 直接派生。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServerEvent {
    pub id: String,
    /// 归属服务器名（与 `Server.name` 对应）。
    pub server: String,
    pub title: String,
    pub description: String,
    /// 活动落地语音/文字频道名，用于展示与兜底匹配。
    pub channel: String,
    /// 活动绑定的服务端频道 ID；本地演示活动或旧快照为空。
    #[serde(default)]
    pub channel_id: Option<String>,
    /// 发起人身份键。
    pub host: String,
    /// 报名者身份键名单（"你"表示本机用户）。
    pub attendees: Vec<String>,
    /// 距开始的分钟数：正数=多久后开始，负数=已开始多久。
    pub starts_in_minutes: i32,
    /// 持续分钟数。
    pub duration_minutes: u32,
    /// 活动开始前提醒分钟数；0 表示不提醒。
    pub reminder_minutes: u32,
    /// 当前用户是否已签到。
    pub checked_in: bool,
    /// 签到人数。
    pub checked_in_count: u32,
    pub category: EventCategory,
}

impl ServerEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        server: impl Into<String>,
        title: impl Into<String>,
        channel: impl Into<String>,
        host: impl Into<String>,
        starts_in_minutes: i32,
        duration_minutes: u32,
        category: EventCategory,
    ) -> Self {
        Self {
            id: id.into(),
            server: server.into(),
            title: title.into(),
            description: String::new(),
            channel: channel.into(),
            channel_id: None,
            host: host.into(),
            attendees: Vec::new(),
            starts_in_minutes,
            duration_minutes,
            reminder_minutes: 15,
            checked_in: false,
            checked_in_count: 0,
            category,
        }
    }

    /// 相对状态：未到开始时间=即将开始；开始后仍在时长内=进行中；否则已结束。
    pub fn status(&self) -> ServerEventStatus {
        if self.starts_in_minutes > 0 {
            ServerEventStatus::Upcoming
        } else if self.starts_in_minutes + self.duration_minutes as i32 > 0 {
            ServerEventStatus::Live
        } else {
            ServerEventStatus::Ended
        }
    }

    /// 人类可读的开始时间（相对现在）。
    pub fn time_label(&self) -> String {
        let minutes = self.starts_in_minutes;
        match self.status() {
            ServerEventStatus::Upcoming => {
                if minutes < 60 {
                    format!("{minutes} 分钟后开始")
                } else {
                    format!("{} 小时后开始", minutes / 60)
                }
            }
            ServerEventStatus::Live => format!("已开始 {} 分钟", -minutes),
            ServerEventStatus::Ended => {
                let ended = (-minutes) - self.duration_minutes as i32;
                if ended < 60 {
                    format!("{ended} 分钟前结束")
                } else {
                    format!("{} 小时前结束", ended / 60)
                }
            }
        }
    }

    pub fn attendee_count(&self) -> usize {
        self.attendees.len()
    }

    pub fn is_attending(&self, name: &str) -> bool {
        self.attendees.iter().any(|person| person == name)
    }
}

/// 成员条目。`role` 存角色名，None 表示无角色（归入在线 / 离线兜底组）；
/// `nick` 是服务器昵称，只影响展示，`name` 始终是身份键。
#[derive(Clone, Copy, Serialize)]
#[serde(from = "crate::data::persist::MemberOwned")]
pub struct Member {
    #[serde(with = "crate::data::persist::leaked_str")]
    pub name: &'static str,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub custom_status: &'static str,
    pub color: u32,
    pub online: bool,
    #[serde(with = "crate::data::persist::opt_leaked_str")]
    pub role: Option<&'static str>,
    /// 成员的全部角色名（服务端 role_ids 解析）。
    pub roles: &'static [&'static str],
    #[serde(with = "crate::data::persist::opt_leaked_str")]
    pub nick: Option<&'static str>,
    /// 加入于多少分钟前（演示值是静态的）。
    pub joined_minutes: u32,
    /// 禁言到期时间；None 表示未禁言。
    #[serde(default)]
    pub timeout_until: Option<&'static str>,
    #[serde(default)]
    pub timeout_reason: &'static str,
    /// 加入顺序：0 为最早，服务端成员列表按 joined_at 升序。
    #[serde(default)]
    pub joined_rank: usize,
}

fn csv_escape(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// 成员列表 CSV：身份名、展示名、昵称、角色、在线、禁言与加入分钟。
pub fn members_csv(members: &[Member]) -> String {
    let mut csv = String::from("name,display,nickname,role,online,timeout_reason,joined_minutes\n");
    for member in members {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            csv_escape(member.name),
            csv_escape(member.display()),
            csv_escape(member.nick.unwrap_or("")),
            csv_escape(member.role.unwrap_or("")),
            if member.online { "yes" } else { "no" },
            csv_escape(member.timeout_reason),
            member.joined_minutes
        ));
    }
    csv
}

impl Member {
    /// 展示名：设置过昵称就用昵称。
    pub fn display(&self) -> &'static str {
        self.nick.unwrap_or(self.name)
    }

    /// 加入时间文案：刚刚 / 分钟 / 小时 / 天。
    pub fn joined_label(&self) -> String {
        let minutes = self.joined_minutes;
        if crate::i18n::is_en() {
            return if minutes == 0 {
                "joined just now".into()
            } else if minutes < 60 {
                format!("joined {minutes} min ago")
            } else if minutes < 24 * 60 {
                format!("joined {} h ago", minutes / 60)
            } else {
                format!("joined {} d ago", minutes / (24 * 60))
            };
        }
        if minutes == 0 {
            "刚刚加入".into()
        } else if minutes < 60 {
            format!("{minutes} 分钟前加入")
        } else if minutes < 24 * 60 {
            format!("{} 小时前加入", minutes / 60)
        } else {
            format!("{} 天前加入", minutes / (24 * 60))
        }
    }
}

/// 被封禁的用户。Demo 里只在本机列表留存，不连任何后端。
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct BannedUser {
    pub name: String,
    /// 封禁原因，空串按「未填写原因」展示。
    pub reason: String,
    /// 封禁于多少分钟前。
    pub minutes: u32,
    /// 操作人显示名。
    pub by: String,
}

impl BannedUser {
    pub fn reason_label(&self) -> &str {
        if self.reason.trim().is_empty() {
            "未填写原因"
        } else {
            &self.reason
        }
    }

    pub fn time_label(&self) -> String {
        let minutes = self.minutes;
        if minutes == 0 {
            "刚刚封禁".into()
        } else if minutes < 60 {
            format!("{minutes} 分钟前封禁")
        } else if minutes < 24 * 60 {
            format!("{} 小时前封禁", minutes / 60)
        } else {
            format!("{} 天前封禁", minutes / (24 * 60))
        }
    }
}

/// 语音房间里的其他参与者（Demo：连接语音时从在线成员里抽几位）。
#[derive(Clone)]
pub struct VoiceParticipant {
    /// 服务端用户 id；空表示本地演示数据，不展示管理操作。
    pub user_id: String,
    pub name: &'static str,
    pub color: u32,
    /// 是否被服务器静音（点击可切换）。
    pub muted: bool,
    pub camera: bool,
    pub screen: bool,
    /// 服务端已 Deafen（关闭全部远端声音）；本地开关只读展示。
    pub deaf: bool,
    /// 管理员对该成员启用服务器 Deafen；本人无法自行解除。
    pub server_deaf: bool,
    /// 管理员对该成员启用服务器静音；本人无法自行解除。
    pub server_muted: bool,
}

/// 成员栏角色分组：由 app 层按角色聚合成员后供视图渲染。
pub struct MemberGroup {
    /// 分组标题（角色名 / 在线 / 离线）。
    pub title: String,
    /// 标题与人数 badge 的颜色。
    pub color: u32,
    /// 角色图标；在线/离线分组为空。
    pub icon: String,
    /// 折叠状态用的稳定 key。
    pub key: String,
    /// 该组成员在 app.members 中的索引。
    pub member_indices: Vec<usize>,
}

/// 好友列表条目。
#[derive(Clone, Serialize)]
#[serde(from = "crate::data::persist::FriendOwned")]
pub struct Friend {
    #[serde(with = "crate::data::persist::leaked_str")]
    pub name: &'static str,
    pub color: u32,
    pub online: bool,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub activity: &'static str,
    /// 所属好友分组名；空字符串表示「未分组」。分组顺序记录在 app 层。
    pub group: String,
}

/// 好友请求：incoming 为收到的请求，否则为发出的请求。
#[derive(Clone, Serialize, Deserialize)]
pub struct FriendRequest {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub color: u32,
    pub incoming: bool,
}

/// 消息请求的处理状态。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MessageRequestState {
    /// 待处理（新请求，计入侧栏角标）。
    Pending,
    /// 已接受（转为正常私信会话）。
    Accepted,
    /// 已忽略（保留记录但不再提醒）。
    Ignored,
}

impl MessageRequestState {
    pub fn label(self) -> &'static str {
        match self {
            MessageRequestState::Pending => "待处理",
            MessageRequestState::Accepted => "已接受",
            MessageRequestState::Ignored => "已忽略",
        }
    }
}

/// 陌生人发来的私信请求。接受后转为正常私信会话，忽略后仅保留记录。
#[derive(Clone, Serialize, Deserialize)]
pub struct MessageRequest {
    #[serde(default)]
    pub id: String,
    pub sender: String,
    pub color: u32,
    /// 首条消息预览。
    pub preview: String,
    /// 收到距今的分钟数（用于相对时间标签）。
    pub minutes_ago: u32,
    pub state: MessageRequestState,
    /// 是否还在请求箱里展示（删除后为 false）。
    pub visible: bool,
}

impl MessageRequest {
    pub fn new(sender: impl Into<String>, color: u32, preview: impl Into<String>, minutes_ago: u32) -> Self {
        Self {
            id: String::new(),
            sender: sender.into(),
            color,
            preview: preview.into(),
            minutes_ago,
            state: MessageRequestState::Pending,
            visible: true,
        }
    }

    /// 相对时间标签：分钟 / 小时 / 天。
    pub fn time_label(&self) -> String {
        match self.minutes_ago {
            0..=1 => "刚刚".into(),
            2..=59 => format!("{} 分钟前", self.minutes_ago),
            60..=1439 => format!("{} 小时前", self.minutes_ago / 60),
            _ => format!("{} 天前", self.minutes_ago / 1440),
        }
    }

    pub fn is_pending(&self) -> bool {
        self.state == MessageRequestState::Pending && self.visible
    }
}

/// 好友页标签。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FriendTab {
    Online,
    Pending,
    All,
    Blocked,
    AddFriend,
}

/// 私信会话列表条目。
#[derive(Clone, Copy, Serialize)]
#[serde(from = "crate::data::persist::DmConversationOwned")]
pub struct DmConversation {
    #[serde(with = "crate::data::persist::leaked_str")]
    pub friend: &'static str,
    pub color: u32,
    pub online: bool,
    pub unread: usize,
    #[serde(with = "crate::data::persist::leaked_str")]
    pub preview: &'static str,
}

/// 通知来源类型，决定图标与文案。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotificationKind {
    Mention,
    UnreadChannel,
    Dm,
    FriendRequest,
    /// 举报处理结果等系统通知。
    System,
    /// 消息提醒到期。
    Reminder,
    /// 活动提醒 / 开始 / 回顾。
    Event,
    /// 加入申请/审批结果。
    JoinRequest,
}

/// 通知跳转目标。
#[derive(Clone)]
pub enum NotificationTarget {
    Channel { server: usize, channel: String },
    /// 本地聚合生成的活动通知：定位到服务器/频道与具体活动。
    Event {
        server: usize,
        channel: String,
        event_id: String,
    },
    Dm(String),
    Group { id: String },
    Friends,
    /// 切换到指定服务器。
    Server(usize),
    /// 打开指定服务器的「加入申请」页。
    ServerJoinRequests(usize),
}

/// 收件箱通知条目：来自服务端 `/notifications`，或由 app 层从未读数据聚合而来。
#[derive(Clone)]
pub struct Notification {
    /// 服务端通知 ID；本地聚合的通知为空字符串。
    pub id: String,
    pub kind: NotificationKind,
    pub title: String,
    pub body: String,
    pub time: &'static str,
    /// 服务端创建时间（ISO）；本地聚合通知为空，按「最近」分组。
    pub created_at: String,
    pub color: u32,
    /// 服务端已读状态；本地聚合通知恒为 false，改由已读集合判定。
    pub read: bool,
    /// 提醒通知关联的原消息 ID；用于点击后定位高亮。
    pub message_id: Option<String>,
    pub target: NotificationTarget,
}

/// 帮助中心的一篇文档：分类 + 标题 + 摘要 + 正文段落 + 要点提示。
#[derive(Clone, Copy)]
pub struct HelpArticle {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub body: &'static [&'static str],
    pub tips: &'static [&'static str],
}

impl HelpArticle {
    pub const fn new(
        id: &'static str,
        category: &'static str,
        title: &'static str,
        summary: &'static str,
        body: &'static [&'static str],
        tips: &'static [&'static str],
    ) -> Self {
        Self {
            id,
            category,
            title,
            summary,
            body,
            tips,
        }
    }

    /// 搜索匹配：标题、摘要、正文与要点都参与（query 已转小写）。
    pub fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        self.title.to_lowercase().contains(query)
            || self.summary.to_lowercase().contains(query)
            || self.category.to_lowercase().contains(query)
            || self.body.iter().any(|p| p.to_lowercase().contains(query))
            || self.tips.iter().any(|t| t.to_lowercase().contains(query))
    }
}

/// 当前登录用户（本地演示资料）：账户页可编辑，底部用户栏与资料预览共用。
#[derive(Clone, Serialize, Deserialize)]
pub struct MyProfile {
    pub display_name: String,
    pub username: String,
    pub email: String,
    #[serde(default)]
    pub email_verified: bool,
    pub bio: String,
    pub custom_status: String,
    #[serde(default)]
    pub custom_status_expires_at: Option<String>,
    pub color: u32,
    #[serde(default)]
    pub platform_admin: bool,
}

impl Default for MyProfile {
    fn default() -> Self {
        Self {
            display_name: "Riven".into(),
            username: "riven".into(),
            email: String::new(),
            email_verified: false,
            bio: String::new(),
            custom_status: String::new(),
            custom_status_expires_at: None,
            color: 0x5865f2,
            platform_admin: false,
        }
    }
}

impl MyProfile {
    pub fn new(
        display_name: impl Into<String>,
        username: impl Into<String>,
        email: impl Into<String>,
        bio: impl Into<String>,
        color: u32,
    ) -> Self {
        Self {
            display_name: display_name.into(),
            username: username.into(),
            email: email.into(),
            email_verified: false,
            bio: bio.into(),
            custom_status: String::new(),
            custom_status_expires_at: None,
            color,
            platform_admin: false,
        }
    }

    /// 头像上的首字：取显示名第一个字符，空名退化为 'R'。
    pub fn initial(&self) -> char {
        self.display_name
            .chars()
            .next()
            .and_then(|c| c.to_uppercase().next())
            .unwrap_or('R')
    }
}

/// 论坛帖子的排序方式。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ForumSort {
    /// 最近活动优先（按最后一条回帖时间）。
    Recent,
    /// 最多回应优先。
    Popular,
    /// 只看还没有回应的帖子。
    Unanswered,
}

impl ForumSort {
    pub fn label(self) -> &'static str {
        match self {
            ForumSort::Recent => "最新",
            ForumSort::Popular => "最热",
            ForumSort::Unanswered => "未回应",
        }
    }
}

/// 论坛帖子的一条回帖（纯 Demo，作者用自有字符串，不走 leak 镜像）。
#[derive(Clone, Serialize, Deserialize)]
pub struct ForumReply {
    pub author: String,
    pub color: u32,
    pub body: String,
    /// 回帖距今分钟数，用于相对时间与「最后活动」排序。
    pub minutes_ago: u32,
}

impl ForumReply {
    pub fn new(author: impl Into<String>, color: u32, body: impl Into<String>, minutes_ago: u32) -> Self {
        Self {
            author: author.into(),
            color,
            body: body.into(),
            minutes_ago,
        }
    }
}

/// 论坛频道里的一个帖子。归属用 `server` + `channel` 两个字符串标记，
/// 字段全部为自有字符串，快照可直接派生 serde、不需要 Owned 镜像。
#[derive(Clone, Serialize, Deserialize)]
pub struct ForumPost {
    pub id: String,
    pub server: String,
    pub channel: String,
    pub title: String,
    pub author: String,
    pub color: u32,
    pub body: String,
    /// 自由标签（Demo 里用逗号分隔输入）。
    pub tags: Vec<String>,
    pub minutes_ago: u32,
    pub pinned: bool,
    pub locked: bool,
    pub replies: Vec<ForumReply>,
    /// 在线模式的回帖计数（详情未展开时 replies 为空，用它显示 N 条回帖）。
    #[serde(default)]
    pub reply_count_override: Option<u32>,
}

impl ForumPost {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        server: impl Into<String>,
        channel: impl Into<String>,
        title: impl Into<String>,
        author: impl Into<String>,
        color: u32,
        body: impl Into<String>,
        minutes_ago: u32,
    ) -> Self {
        Self {
            id: id.into(),
            server: server.into(),
            channel: channel.into(),
            title: title.into(),
            author: author.into(),
            color,
            body: body.into(),
            tags: Vec::new(),
            minutes_ago,
            pinned: false,
            locked: false,
            replies: Vec::new(),
            reply_count_override: None,
        }
    }

    pub fn tags(mut self, tags: &[&str]) -> Self {
        self.tags = tags.iter().map(|tag| tag.to_string()).collect();
        self
    }

    pub fn replies(mut self, replies: Vec<ForumReply>) -> Self {
        self.replies = replies;
        self
    }

    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }

    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// 相对时间标签：分钟 / 小时 / 天。
    pub fn time_label(&self) -> String {
        relative_label(self.minutes_ago)
    }

    pub fn reply_count(&self) -> usize {
        self.reply_count_override
            .map(|count| count as usize)
            .unwrap_or(self.replies.len())
    }

    /// 最后活动时间：有回帖则取最近的一条，否则用发帖时间。
    pub fn last_activity(&self) -> u32 {
        self.replies
            .iter()
            .map(|reply| reply.minutes_ago)
            .min()
            .unwrap_or(self.minutes_ago)
            .min(self.minutes_ago)
    }

    /// 搜索匹配：标题、正文、作者与标签都参与（query 已转小写）。
    pub fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        self.title.to_lowercase().contains(query)
            || self.body.to_lowercase().contains(query)
            || self.author.to_lowercase().contains(query)
            || self.tags.iter().any(|tag| tag.to_lowercase().contains(query))
    }
}

/// 一条消息书签：跨频道 / 私信统一存一张表。
///
/// Demo 里的消息没有稳定 id，所以来源用 `is_dm` + `server` + `channel` 三个
/// 字段定位，原消息靠正文 `text` 反查；正文副本同时保证原消息被删后仍可查看。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bookmark {
    /// 后端消息 id；离线演示书签为空，跳转回退为正文反查。
    #[serde(default)]
    pub message_id: String,
    /// channel / dm；与 message_id 一起构成后端书签身份。
    #[serde(default)]
    pub target_kind: String,
    /// true 表示来自私信，此时 `server` 为空串。
    pub is_dm: bool,
    /// 服务器名；私信为空。
    pub server: String,
    /// 频道名或好友名。
    pub channel: String,
    pub author: String,
    pub color: u32,
    /// 正文副本（列表展示 + 反查原消息）。
    pub text: String,
    /// 原消息时间标签。
    pub time: String,
    /// 保存时距现在的分钟数，用于「x 前保存」。
    pub saved_minutes_ago: u32,
}

impl Bookmark {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        is_dm: bool,
        server: impl Into<String>,
        channel: impl Into<String>,
        author: impl Into<String>,
        color: u32,
        text: impl Into<String>,
        time: impl Into<String>,
        saved_minutes_ago: u32,
    ) -> Self {
        Self {
            message_id: String::new(),
            target_kind: if is_dm { "dm".into() } else { "channel".into() },
            is_dm,
            server: server.into(),
            channel: channel.into(),
            author: author.into(),
            color,
            text: text.into(),
            time: time.into(),
            saved_minutes_ago,
        }
    }

    /// 来源标签：`#频道` 或 `私信 · 好友`。
    pub fn location_label(&self) -> String {
        if self.is_dm {
            format!("私信 · {}", self.channel)
        } else {
            format!("#{}", self.channel)
        }
    }

    /// 来源的二级说明：服务器名 / 私信。
    pub fn source_label(&self) -> String {
        if self.is_dm {
            "私信".into()
        } else {
            self.server.clone()
        }
    }

    /// 「刚刚保存 / 3 分钟前保存」。
    pub fn saved_label(&self) -> String {
        format!("{}保存", relative_label(self.saved_minutes_ago))
    }

    /// 列表预览：按字符截断，避免多字节字符被切断。
    pub fn preview(&self, max: usize) -> String {
        let mut out: String = self.text.chars().take(max).collect();
        if self.text.chars().count() > max {
            out.push('…');
        }
        out
    }

    /// 搜索匹配（query 已转小写）：正文、作者、频道、服务器都参与。
    pub fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        self.text.to_lowercase().contains(query)
            || self.author.to_lowercase().contains(query)
            || self.channel.to_lowercase().contains(query)
            || self.server.to_lowercase().contains(query)
    }

    /// 是否指向同一个来源会话。
    pub fn in_session(&self, is_dm: bool, server: &str, channel: &str) -> bool {
        self.is_dm == is_dm && self.channel == channel && (is_dm || self.server == server)
    }

    /// 是否同一条书签（Demo 没有消息 id，用来源 + 正文作为身份）。
    pub fn same_as(&self, other: &Bookmark) -> bool {
        self.is_dm == other.is_dm
            && self.server == other.server
            && self.channel == other.channel
            && self.text == other.text
    }
}

/// 欢迎屏幕里的一条社区规则。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WelcomeRule {
    pub title: String,
    pub body: String,
}

impl WelcomeRule {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
        }
    }
}

/// 服务器的欢迎屏幕：新成员进入时展示的介绍 + 规则 + 推荐频道。
///
/// 归属用服务器名标记；没有专属配置的服务器由 `app` 按简介与文字频道
/// 现场合成一个默认欢迎页，因此这里只需要存「精心配置过」的那些。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServerWelcome {
    pub server: String,
    /// 大标题，例如「欢迎来到开发者社区」。
    pub headline: String,
    /// 介绍段落。
    pub description: String,
    pub rules: Vec<WelcomeRule>,
    /// 推荐频道（频道名，渲染前会按当前服务器的文字频道过滤）。
    pub recommended: Vec<String>,
    /// true 时需要勾选同意规则才能进入。
    pub require_rules: bool,
}

impl ServerWelcome {
    pub fn new(
        server: impl Into<String>,
        headline: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            server: server.into(),
            headline: headline.into(),
            description: description.into(),
            rules: Vec::new(),
            recommended: Vec::new(),
            require_rules: true,
        }
    }

    pub fn rules(mut self, rules: Vec<WelcomeRule>) -> Self {
        self.rules = rules;
        self
    }

    pub fn recommended(mut self, channels: &[&str]) -> Self {
        self.recommended = channels.iter().map(|name| name.to_string()).collect();
        self
    }

    /// 只保留仍然存在的推荐频道，顺序不变。
    pub fn retain_recommended(&mut self, existing: &[String]) {
        self.recommended
            .retain(|name| existing.iter().any(|channel| channel == name));
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

/// 模板里的一个频道。
#[derive(Clone, Copy)]
pub struct TemplateChannel {
    pub name: &'static str,
    pub kind: ChannelKind,
    pub topic: &'static str,
}

impl TemplateChannel {
    pub const fn text(name: &'static str, topic: &'static str) -> Self {
        Self {
            name,
            kind: ChannelKind::Text,
            topic,
        }
    }

    pub const fn voice(name: &'static str) -> Self {
        Self {
            name,
            kind: ChannelKind::Voice,
            topic: "",
        }
    }

    pub const fn forum(name: &'static str, topic: &'static str) -> Self {
        Self {
            name,
            kind: ChannelKind::Forum,
            topic,
        }
    }

    /// 按模板条目生成真实频道。
    pub fn to_channel(&self) -> Channel {
        match self.kind {
            ChannelKind::Text => Channel::text(self.name, self.topic),
            ChannelKind::Voice => Channel::voice(self.name),
            ChannelKind::Forum => Channel::forum(self.name, self.topic),
            ChannelKind::Stage => Channel::stage(self.name),
        }
    }
}

/// 模板里的一个分类。
#[derive(Clone, Copy)]
pub struct TemplateCategory {
    pub name: &'static str,
    pub channels: &'static [TemplateChannel],
}

/// 服务器模板：静态种子，不进快照（被创建出来的服务器才进快照）。
///
/// 字段全是 `&'static str`，所以不需要 serde；唯一用途是「新建服务器」时
/// 一次性铺好分类、频道、简介与欢迎屏幕。
#[derive(Clone, Copy)]
pub struct ServerTemplate {
    pub key: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub badge: &'static str,
    pub color: u32,
    pub categories: &'static [TemplateCategory],
    /// 欢迎屏幕的介绍段落。
    pub welcome: &'static str,
    /// 欢迎屏幕的社区规则：(标题, 正文)。
    pub rules: &'static [(&'static str, &'static str)],
}

impl ServerTemplate {
    pub fn channel_count(&self) -> usize {
        self.categories
            .iter()
            .map(|category| category.channels.len())
            .sum()
    }

    /// 模板里所有文字频道名（按侧栏顺序），用于欢迎页的推荐频道。
    pub fn text_channels(&self) -> Vec<String> {
        self.categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .filter(|channel| channel.kind == ChannelKind::Text)
            .map(|channel| channel.name.to_string())
            .collect()
    }

    /// 按模板生成服务器；名称沿用用户输入，徽标与配色来自模板。
    pub fn to_server(&self, name: &str) -> Server {
        Server {
            name: name.to_string(),
            badge: self.badge.to_string(),
            color: self.color,
            icon_url: String::new(),
            banner_url: String::new(),
            notify: NotifyLevel::All,
            description: self.tagline.to_string(),
            verification_level: 0,
            join_approval: false,
            join_question: String::new(),
            join_questions: Vec::new(),
            join_notify: true,
            join_role_ids: Vec::new(),
            self_role_ids: Vec::new(),
            welcome_channel_id: None,
            welcome_message_template: String::new(),
            categories: self
                .categories
                .iter()
                .map(|category| Category {
                    name: category.name.to_string(),
                    channels: category.channels.iter().map(|ch| ch.to_channel()).collect(),
                })
                .collect(),
        }
    }

    /// 按模板生成该服务器的欢迎屏幕：介绍 + 规则 + 前两个文字频道作推荐。
    pub fn to_welcome(&self, name: &str) -> ServerWelcome {
        let recommended: Vec<String> = self.text_channels().into_iter().take(2).collect();
        ServerWelcome::new(
            name,
            format!("欢迎来到 {name}"),
            self.welcome.to_string(),
        )
        .rules(
            self.rules
                .iter()
                .map(|(title, body)| WelcomeRule::new(*title, *body))
                .collect(),
        )
        .recommended(&recommended.iter().map(String::as_str).collect::<Vec<_>>())
    }
}

/// 服务器加成的等级门槛：累计加成次数达到这些值时升到 1 / 2 / 3 级。
pub const BOOST_TIERS: [u32; 3] = [2, 7, 14];

/// 一次服务器加成（谁在什么时候加的）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Booster {
    pub name: String,
    pub color: u32,
    /// 加成时间（距今分钟数），用于「N 小时前」展示。
    pub minutes_ago: u32,
}

impl Booster {
    pub fn new(name: impl Into<String>, color: u32, minutes_ago: u32) -> Self {
        Self {
            name: name.into(),
            color,
            minutes_ago,
        }
    }

    pub fn time_label(&self) -> String {
        relative_label(self.minutes_ago)
    }
}

/// 某服务器的加成情况。归属用服务器名标记，没有记录的服务器按 0 次处理。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServerBoost {
    pub server: String,
    pub boosters: Vec<Booster>,
}

impl ServerBoost {
    pub fn new(server: impl Into<String>) -> Self {
        Self {
            server: server.into(),
            boosters: Vec::new(),
        }
    }

    pub fn with(mut self, boosters: Vec<Booster>) -> Self {
        self.boosters = boosters;
        self
    }

    pub fn count(&self) -> u32 {
        self.boosters.len() as u32
    }

    /// 当前等级 0..=3。
    pub fn level(&self) -> u32 {
        BOOST_TIERS
            .iter()
            .filter(|tier| self.count() >= **tier)
            .count() as u32
    }

    /// 距离下一级还差几次；已满级返回 `None`。
    pub fn remaining(&self) -> Option<u32> {
        BOOST_TIERS
            .iter()
            .copied()
            .find(|tier| self.count() < *tier)
            .map(|tier| tier - self.count())
    }

    /// 当前等级区间内的进度（0.0..=1.0）；已满级恒为 1.0。
    pub fn progress(&self) -> f32 {
        let level = self.level() as usize;
        if level >= BOOST_TIERS.len() {
            return 1.0;
        }
        let floor = if level == 0 { 0 } else { BOOST_TIERS[level - 1] };
        let ceil = BOOST_TIERS[level];
        let span = ceil.saturating_sub(floor);
        if span == 0 {
            1.0
        } else {
            (self.count().saturating_sub(floor)) as f32 / span as f32
        }
    }

    pub fn boosted_by(&self, name: &str) -> bool {
        self.boosters.iter().any(|booster| booster.name == name)
    }

    /// 撤销某人的加成（Demo 里只用于「你」）。
    pub fn remove_by(&mut self, name: &str) {
        self.boosters.retain(|booster| booster.name != name);
    }
}

/// 分钟数转相对时间标签（发帖与回帖共用）。
fn relative_label(minutes: u32) -> String {
    if crate::i18n::is_en() {
        return match minutes {
            0..=1 => "just now".into(),
            2..=59 => format!("{minutes} min ago"),
            60..=1439 => format!("{} h ago", minutes / 60),
            _ => format!("{} d ago", minutes / 1440),
        };
    }
    match minutes {
        0..=1 => "刚刚".into(),
        2..=59 => format!("{} 分钟前", minutes),
        60..=1439 => format!("{} 小时前", minutes / 60),
        _ => format!("{} 天前", minutes / 1440),
    }
}

// ---------------------------------------------------------------------------
// 反序列化：静态字符串字段让 serde 派生会给 `Deserialize` 加上 `'de: 'static`，
// 无法从普通字符串解析。因此这些类型手写 `Deserialize`，先解析 persist 层的
// String 镜像，再转成模型（字符串一次性 leak 成 `&'static str`）。
// ---------------------------------------------------------------------------
macro_rules! deserialize_via_owned {
    ($($model:ty => $owned:ty),* $(,)?) => {
        $(
            impl<'de> Deserialize<'de> for $model {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                where
                    D: serde::Deserializer<'de>,
                {
                    <$owned as Deserialize>::deserialize(deserializer).map(Into::into)
                }
            }
        )*
    };
}

deserialize_via_owned!(
    Reaction => crate::data::persist::ReactionOwned,
    Attachment => crate::data::persist::AttachmentOwned,
    Sticker => crate::data::persist::StickerOwned,
    Gif => crate::data::persist::GifOwned,
    EditRevision => crate::data::persist::EditRevisionOwned,
    ReplyRef => crate::data::persist::ReplyRefOwned,
    ReadReceipt => crate::data::persist::ReadReceiptOwned,
    ThreadReply => crate::data::persist::ThreadReplyOwned,
    Message => crate::data::persist::MessageOwned,
    Member => crate::data::persist::MemberOwned,
    Friend => crate::data::persist::FriendOwned,
    DmConversation => crate::data::persist::DmConversationOwned,
    Invite => crate::data::persist::InviteOwned,
);

#[cfg(test)]
mod tests {
    use super::*;

    fn invite(max_uses: u32, expiry: InviteExpiry, created_minutes: u32, uses: u32) -> Invite {
        Invite {
            code: "demo-1".into(),
            server: "开发者社区".into(),
            channel: "闲聊".into(),
            inviter: "Riven",
            uses,
            max_uses,
            expiry,
            created_minutes,
        }
    }

    /// 三种失效状态的判定顺序：过期优先于用完，仍有效时返回 None。
    #[test]
    fn invite_status_follows_expiry_then_uses() {
        assert_eq!(invite(0, InviteExpiry::Never, 9999, 3).status(), None);
        assert_eq!(invite(5, InviteExpiry::OneDay, 10, 5).status(), Some("已用完"));
        assert_eq!(invite(0, InviteExpiry::ThirtyMinutes, 45, 0).status(), Some("已过期"));

        // 次数用完且同时过期时，过期优先。
        let both = invite(1, InviteExpiry::OneHour, 90, 1);
        assert!(both.expired() && both.used_up());
        assert_eq!(both.status(), Some("已过期"));
    }

    /// 文案随剩余时间切换分钟 / 小时 / 天，不限次数用「不限」。
    #[test]
    fn invite_labels_read_naturally() {
        assert_eq!(invite(0, InviteExpiry::Never, 0, 12).uses_label(), "12 / 不限");
        assert_eq!(invite(10, InviteExpiry::Never, 0, 2).uses_label(), "2 / 10");
        assert_eq!(
            invite(0, InviteExpiry::ThirtyMinutes, 0, 0).expiry_label(),
            "30 分钟后过期"
        );
        assert_eq!(
            invite(0, InviteExpiry::SixHours, 60, 0).expiry_label(),
            "5 小时后过期"
        );
        assert_eq!(
            invite(0, InviteExpiry::SevenDays, 2 * 24 * 60, 0).expiry_label(),
            "5 天后过期"
        );
        assert_eq!(
            invite(0, InviteExpiry::Never, 0, 0).expiry_label(),
            "永不过期"
        );
        assert_eq!(invite(0, InviteExpiry::OneHour, 61, 0).expiry_label(), "已过期");
        assert_eq!(invite(0, InviteExpiry::Never, 0, 0).link(), "discord.gg/demo-1");
    }

    /// 成员加入时间与封禁原因兜底文案。
    #[test]
    fn member_and_ban_labels_read_naturally() {
        let member = |minutes| Member {
            name: "Nova",
            custom_status: "",
            color: 0x00a8fc,
            online: true,
            role: None,
            roles: &[],
            nick: None,
            joined_minutes: minutes,
            timeout_until: None,
            timeout_reason: "",
            joined_rank: 0,
        };
        assert_eq!(member(0).joined_label(), "刚刚加入");
        assert_eq!(member(30).joined_label(), "30 分钟前加入");
        assert_eq!(member(5 * 60).joined_label(), "5 小时前加入");
        assert_eq!(member(3 * 24 * 60).joined_label(), "3 天前加入");

        // 有昵称优先用昵称展示，原名仍是身份键。
        let aliased = Member {
            nick: Some("Nova ✨"),
            ..member(10)
        };
        assert_eq!(aliased.display(), "Nova ✨");
        assert_eq!(aliased.name, "Nova");

        let ban = |reason: &str| BannedUser {
            name: "raider".into(),
            reason: reason.into(),
            minutes: 0,
            by: "Riven".into(),
        };
        assert_eq!(ban("  ").reason_label(), "未填写原因");
        assert_eq!(ban("刷屏").reason_label(), "刷屏");
        assert_eq!(ban("").time_label(), "刚刚封禁");
    }

    /// 审核日志的相对时间：最新一条「刚刚」，其余按序号差换成分钟 / 小时 / 天。
    #[test]
    fn audit_time_label_counts_back_from_newest() {
        let entry = |seq| AuditEntry::new(seq, AuditKind::Channel, "Riven", "创建了频道", "#闲聊");
        let newest = 5_000;
        assert_eq!(entry(newest).time_label(newest), "刚刚");
        assert_eq!(entry(newest - 1).time_label(newest), "1 分钟前");
        assert_eq!(entry(newest - 59).time_label(newest), "59 分钟前");
        assert_eq!(entry(newest - 120).time_label(newest), "2 小时前");
        assert_eq!(entry(newest - 3 * 24 * 60).time_label(newest), "3 天前");
        // 序号比最新还大（理论上不会发生）也不应下溢。
        assert_eq!(entry(newest + 3).time_label(newest), "刚刚");
    }

    /// 权限三态循环一圈回到原点，文案与默认状态稳定。
    #[test]
    fn permission_state_cycles_and_labels() {
        assert_eq!(PermissionState::default(), PermissionState::Unset);
        let mut state = PermissionState::Unset;
        assert_eq!(state.label(), "继承");
        state = state.next();
        assert_eq!(state, PermissionState::Allow);
        assert_eq!(state.label(), "允许");
        state = state.next();
        assert_eq!(state, PermissionState::Deny);
        assert_eq!(state.label(), "拒绝");
        state = state.next();
        assert_eq!(state, PermissionState::Unset);

        // 权限清单的 key 必须唯一且与分组对应，避免矩阵与快照错位。
        let mut keys = std::collections::HashSet::new();
        for def in PERMISSIONS {
            assert!(keys.insert(def.key), "重复的权限 key: {}", def.key);
            assert!(!def.label.is_empty());
            assert!(PermissionGroup::ALL.contains(&def.group));
        }
    }

    /// 自动审核关键词大小写不敏感，空关键词不参与匹配。
    #[test]
    fn automod_keyword_matching_is_case_insensitive() {
        let rule = AutoModRule::new(
            "广告",
            "test",
            &["SPAM", "", "https://"],
            AutoModAction::Block,
            true,
        );
        assert_eq!(rule.matched_keyword("please spam me"), Some("SPAM"));
        assert_eq!(rule.matched_keyword("去 HTTPS://example.com"), Some("https://"));
        assert_eq!(rule.matched_keyword("clean message"), None);
        assert_eq!(AutoModAction::Block.label(), "拦截消息");
        assert_eq!(AutoModAction::Warn.label(), "发出警告");
    }

    #[test]
    fn poll_tally_percent_and_voter_lookup() {
        let mut poll = Poll::new("下周周会", &["周一", "周三", "周五"], false);
        assert_eq!(poll.total_votes(), 0);
        assert_eq!(poll.percent(0), 0);
        assert!(poll.leading_options().is_empty());

        poll.options[0].voters = vec!["小满".into(), "阿哲".into()];
        poll.options[1].voters = vec!["Lin".into()];
        assert_eq!(poll.total_votes(), 3);
        assert_eq!(poll.option_votes(0), 2);
        assert_eq!(poll.percent(0), 66);
        assert_eq!(poll.percent(1), 33);
        assert_eq!(poll.leading_options(), vec![0]);
        assert!(poll.voted_options("你").is_empty());
        assert_eq!(poll.voted_options("阿哲"), vec![0]);
    }

    #[test]
    fn poll_ties_return_multiple_leaders() {
        let mut poll = Poll::new("午餐", &["A", "B", "C"], true);
        assert!(poll.multiple);
        poll.options[0].voters = vec!["你".into()];
        poll.options[2].voters = vec!["Lin".into()];
        assert_eq!(poll.leading_options(), vec![0, 2]);
        assert_eq!(poll.voted_options("你"), vec![0]);
    }

    #[test]
    fn server_event_status_follows_relative_time() {
        let mut upcoming = ServerEvent::new(
            "a", "S", "t", "c", "h", 45, 90, EventCategory::Community,
        );
        assert_eq!(upcoming.status(), ServerEventStatus::Upcoming);
        assert_eq!(upcoming.time_label(), "45 分钟后开始");

        upcoming.starts_in_minutes = 120;
        assert_eq!(upcoming.time_label(), "2 小时后开始");

        // 已开始但仍在时长内 = 进行中。
        upcoming.starts_in_minutes = -20;
        assert_eq!(upcoming.status(), ServerEventStatus::Live);
        assert_eq!(upcoming.time_label(), "已开始 20 分钟");

        // 超过时长 = 已结束。
        upcoming.starts_in_minutes = -180;
        assert_eq!(upcoming.status(), ServerEventStatus::Ended);
        assert_eq!(upcoming.time_label(), "1 小时前结束");

        // 恰好在开始点（-0）且时长未过仍算进行中，不出现 -0 时间戳。
        upcoming.starts_in_minutes = 0;
        assert_eq!(upcoming.status(), ServerEventStatus::Live);
        assert_eq!(upcoming.time_label(), "已开始 0 分钟");
    }

    #[test]
    fn server_event_channel_id_defaults_for_old_snapshots() {
        let event = ServerEvent::new("b", "S", "t", "c", "h", 30, 60, EventCategory::Game);
        assert!(event.channel_id.is_none());
        let mut raw = serde_json::to_value(&event).unwrap();
        raw.as_object_mut().unwrap().remove("channel_id");
        let parsed: ServerEvent = serde_json::from_value(raw).unwrap();
        assert!(parsed.channel_id.is_none());
        assert_eq!(parsed.channel, "c");
    }

    #[test]
    fn server_event_attendee_lookup() {
        let mut event = ServerEvent::new("b", "S", "t", "c", "h", 30, 60, EventCategory::Game);
        assert_eq!(event.attendee_count(), 0);
        assert!(!event.is_attending("你"));
        event.attendees.push("你".into());
        event.attendees.push("小满".into());
        assert_eq!(event.attendee_count(), 2);
        assert!(event.is_attending("你"));
        assert_eq!(EventCategory::Game.label(), "游戏");
    }

    #[test]
    fn message_request_state_and_time_label() {
        let req = MessageRequest::new("Kai", 0xeb459e, "你好", 18);
        assert_eq!(req.state, MessageRequestState::Pending);
        assert!(req.visible);
        assert!(req.is_pending());
        assert_eq!(req.time_label(), "18 分钟前");
        assert_eq!(req.state.label(), "待处理");

        let accepted = MessageRequest {
            state: MessageRequestState::Accepted,
            ..MessageRequest::new("Iris", 0x57f287, "hi", 60)
        };
        assert!(!accepted.is_pending());
        assert_eq!(accepted.time_label(), "1 小时前");

        let deleted = MessageRequest {
            visible: false,
            ..MessageRequest::new("x", 0, "x", 5000)
        };
        assert!(!deleted.is_pending());
        assert_eq!(deleted.time_label(), "3 天前");
    }

    #[test]
    fn forum_post_activity_search_and_time() {
        let mut post = ForumPost::new("p1", "S", "求助", "如何配置", "Riven", 0, "正文", 120)
            .tags(&["Rust", "构建"]);
        assert_eq!(post.time_label(), "2 小时前");
        assert_eq!(post.reply_count(), 0);
        assert_eq!(post.last_activity(), 120);
        assert!(post.matches("rust"));
        assert!(post.matches("构建"));
        assert!(post.matches("riven"));
        assert!(!post.matches("不存在"));

        post.replies.push(ForumReply::new("Kai", 0, "看文档", 30));
        assert_eq!(post.reply_count(), 1);
        // 最后活动取最新的回帖（距今分钟数最小）。
        assert_eq!(post.last_activity(), 30);
        assert_eq!(ForumSort::Recent.label(), "最新");
        assert_eq!(ForumSort::Popular.label(), "最热");
        assert_eq!(ForumSort::Unanswered.label(), "未回应");
    }

    #[test]
    fn bookmark_labels_search_and_session() {
        let channel = Bookmark::new(false, "开发者社区", "一般", "Nova", 0, "把 palette 收敛到一处", "今天 09:41", 0);
        assert_eq!(channel.location_label(), "#一般");
        assert_eq!(channel.source_label(), "开发者社区");
        assert_eq!(channel.saved_label(), "刚刚保存");
        assert!(channel.in_session(false, "开发者社区", "一般"));
        // 服务器不同、私信标记不同都不算同一个会话。
        assert!(!channel.in_session(false, "设计工坊", "一般"));
        assert!(!channel.in_session(true, "", "一般"));

        let dm = Bookmark {
            is_dm: true,
            server: String::new(),
            channel: "Nova".into(),
            saved_minutes_ago: 90,
            ..channel.clone()
        };
        assert_eq!(dm.location_label(), "私信 · Nova");
        assert_eq!(dm.source_label(), "私信");
        assert_eq!(dm.saved_label(), "1 小时前保存");
        assert!(dm.in_session(true, "", "Nova"));
        assert!(!dm.in_session(false, "开发者社区", "Nova"));

        // 搜索：正文 / 作者 / 频道 / 服务器都算命中。
        assert!(channel.matches("palette"));
        assert!(channel.matches("nova"));
        assert!(channel.matches("一般"));
        assert!(channel.matches("开发者"));
        assert!(!channel.matches("不存在的关键词"));

        // 预览按字符截断，中文不会被切坏。
        let long = Bookmark { text: "一二三四五六".into(), ..channel.clone() };
        assert_eq!(long.preview(3), "一二三…");
        assert_eq!(channel.preview(50), "把 palette 收敛到一处");
    }

    #[test]
    fn welcome_rules_and_recommended_channels() {
        let mut welcome = ServerWelcome::new("开发者社区", "欢迎来到开发者社区", "一起聊 Rust")
            .rules(vec![
                WelcomeRule::new("友善交流", "对事不对人"),
                WelcomeRule::new("按频道发帖", "提问发问题求助"),
            ])
            .recommended(&["公告", "闲聊", "已删频道"]);
        assert_eq!(welcome.rule_count(), 2);
        assert!(welcome.require_rules);

        // 推荐频道要按现存频道裁剪，顺序保持原样。
        let existing = vec!["闲聊".to_string(), "公告".to_string(), "Rust 讨论".to_string()];
        welcome.retain_recommended(&existing);
        assert_eq!(welcome.recommended, vec!["公告", "闲聊"]);

        // 关闭规则同意后不再拦人。
        let relaxed = ServerWelcome {
            require_rules: false,
            ..welcome.clone()
        };
        assert!(!relaxed.require_rules);
        assert!(welcome.require_rules);
    }

    #[test]
    fn boost_levels_progress_and_remaining() {
        let people = |count: usize| {
            (0..count)
                .map(|index| Booster::new(format!("人{index}"), 0x5865f2, index as u32))
                .collect::<Vec<_>>()
        };

        // 0/1 次 → 等级 0；2 次 → 1 级；7 次 → 2 级；14 次 → 3 级。
        for (count, level) in [(0, 0), (1, 0), (2, 1), (6, 1), (7, 2), (13, 2), (14, 3)] {
            let boost = ServerBoost::new("开发者社区").with(people(count));
            assert_eq!(boost.count(), count as u32);
            assert_eq!(boost.level(), level, "{count} 次应为等级 {level}");
        }

        // 距离下一级的差值与进度。
        let empty = ServerBoost::new("空服");
        assert_eq!(empty.remaining(), Some(2));
        assert_eq!(empty.progress(), 0.0);

        let one = ServerBoost::new("空服").with(people(1));
        assert_eq!(one.remaining(), Some(1));
        assert!((one.progress() - 0.5).abs() < f32::EPSILON);

        let mid = ServerBoost::new("空服").with(people(9));
        assert_eq!(mid.remaining(), Some(5));
        assert!((mid.progress() - 2.0 / 7.0).abs() < 1e-6);

        let full = ServerBoost::new("空服").with(people(15));
        assert_eq!(full.level(), 3);
        assert_eq!(full.remaining(), None);
        assert!((full.progress() - 1.0).abs() < f32::EPSILON);

        // 加成者查询与撤销。
        let mut boost = ServerBoost::new("空服").with(vec![
            Booster::new("你", 0x5865f2, 0),
            Booster::new("Nova", 0x00a8fc, 30),
        ]);
        assert!(boost.boosted_by("你"));
        boost.remove_by("你");
        assert!(!boost.boosted_by("你"));
        assert_eq!(boost.count(), 1);
        // 时间标签走相对时间格式化。
        assert_eq!(boost.boosters[0].time_label(), "30 分钟前");
    }

    #[test]
    fn templates_build_server_and_welcome() {
        let templates = crate::data::server_templates();
        assert_eq!(templates.len(), 4);

        for template in templates {
            assert!(!template.name.is_empty());
            assert!(template.channel_count() >= 3, "{} 模板频道太少", template.name);
            // 推荐频道只取文字频道，且最多两个。
            let texts = template.text_channels();
            assert!(!texts.is_empty());
            assert!(texts.iter().all(|name| !name.contains("开黑房")));
            assert!(template.to_welcome("测试服").recommended.len() <= 2);
        }

        let gaming = &templates[0];
        let server = gaming.to_server("我的公会");
        assert_eq!(server.name, "我的公会");
        assert_eq!(server.badge, gaming.badge);
        assert_eq!(server.color, gaming.color);
        assert_eq!(server.description, gaming.tagline);
        assert_eq!(server.categories.len(), gaming.categories.len());
        assert_eq!(
            server.categories[0].channels.len(),
            gaming.categories[0].channels.len()
        );
        // 语音条目生成 Voice 频道，论坛条目生成 Forum 频道。
        let kinds: Vec<ChannelKind> = server
            .categories
            .iter()
            .flat_map(|category| category.channels.iter())
            .map(|channel| channel.kind)
            .collect();
        assert!(kinds.contains(&ChannelKind::Voice));
        assert!(kinds.contains(&ChannelKind::Forum));

        let welcome = gaming.to_welcome("我的公会");
        assert_eq!(welcome.server, "我的公会");
        assert!(welcome.headline.contains("我的公会"));
        assert_eq!(welcome.rules.len(), gaming.rules.len());
        assert!(welcome.require_rules);
        assert!(
            welcome
                .recommended
                .iter()
                .all(|name| gaming.text_channels().contains(name))
        );
    }

    #[test]
    fn members_csv_marks_online_and_escapes() {
        let members = vec![
            Member {
                name: "阿岚",
                custom_status: "",
                color: 0,
                online: true,
                role: Some("管理员"),
                roles: &["管理员"],
                nick: Some("岚, \"岚\""),
                joined_minutes: 5,
                timeout_until: None,
                timeout_reason: "",
                joined_rank: 1,
            },
            Member {
                name: "小明",
                custom_status: "",
                color: 0,
                online: false,
                role: None,
                roles: &[],
                nick: None,
                joined_minutes: 60,
                timeout_until: None,
                timeout_reason: "刷屏",
                joined_rank: 2,
            },
        ];
        let csv = members_csv(&members);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "name,display,nickname,role,online,timeout_reason,joined_minutes"
        );
        assert_eq!(
            lines[1],
            "阿岚,\"岚, \"\"岚\"\"\",\"岚, \"\"岚\"\"\",管理员,yes,,5"
        );
        assert_eq!(lines[2], "小明,小明,,,no,刷屏,60");
    }
}

/// 频道权限快捷模板。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChannelPermissionPreset {
    ReadOnly,
    Muted,
    Open,
    Private,
}

impl ChannelPermissionPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::ReadOnly => "只读",
            Self::Muted => "禁止发言",
            Self::Open => "开放讨论",
            Self::Private => "私密频道",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::ReadOnly => "readonly",
            Self::Muted => "muted",
            Self::Open => "open",
            Self::Private => "private",
        }
    }
}

/// 预设模板对应的六项频道权限状态，顺序与 `CHANNEL_PERMISSIONS` 一致。
pub fn channel_permission_preset(
    preset: ChannelPermissionPreset,
) -> [(&'static str, PermissionState); 6] {
    use ChannelPermissionPreset::{Muted, Open, Private, ReadOnly};
    use PermissionState::{Allow, Deny, Unset};
    match preset {
        ReadOnly => [
            ("VIEW_CHANNEL", Allow),
            ("SEND_MESSAGES", Deny),
            ("ADD_REACTIONS", Deny),
            ("ATTACH_FILES", Deny),
            ("MANAGE_MESSAGES", Unset),
            ("CONNECT", Unset),
        ],
        Muted => [
            ("VIEW_CHANNEL", Allow),
            ("SEND_MESSAGES", Deny),
            ("ADD_REACTIONS", Allow),
            ("ATTACH_FILES", Deny),
            ("MANAGE_MESSAGES", Unset),
            ("CONNECT", Allow),
        ],
        Open => [
            ("VIEW_CHANNEL", Allow),
            ("SEND_MESSAGES", Allow),
            ("ADD_REACTIONS", Allow),
            ("ATTACH_FILES", Allow),
            ("MANAGE_MESSAGES", Unset),
            ("CONNECT", Allow),
        ],
        Private => [
            ("VIEW_CHANNEL", Deny),
            ("SEND_MESSAGES", Deny),
            ("ADD_REACTIONS", Deny),
            ("ATTACH_FILES", Deny),
            ("MANAGE_MESSAGES", Unset),
            ("CONNECT", Deny),
        ],
    }
}

#[cfg(test)]
mod preset_tests {
    use super::{channel_permission_preset, ChannelPermissionPreset, PermissionState};

    #[test]
    fn readonly_blocks_writes() {
        let states = channel_permission_preset(ChannelPermissionPreset::ReadOnly);
        assert!(states.contains(&("VIEW_CHANNEL", PermissionState::Allow)));
        assert!(states.contains(&("SEND_MESSAGES", PermissionState::Deny)));
        assert!(states.contains(&("ATTACH_FILES", PermissionState::Deny)));
        assert!(states.contains(&("MANAGE_MESSAGES", PermissionState::Unset)));
    }

    #[test]
    fn open_allows_interaction_but_not_management() {
        let states = channel_permission_preset(ChannelPermissionPreset::Open);
        assert!(states.contains(&("SEND_MESSAGES", PermissionState::Allow)));
        assert!(states.contains(&("ADD_REACTIONS", PermissionState::Allow)));
        assert!(states.contains(&("MANAGE_MESSAGES", PermissionState::Unset)));
    }

    #[test]
    fn private_blocks_view_and_connect() {
        let states = channel_permission_preset(ChannelPermissionPreset::Private);
        assert!(states.contains(&("VIEW_CHANNEL", PermissionState::Deny)));
        assert!(states.contains(&("CONNECT", PermissionState::Deny)));
    }
}

/// 服务器角色权限快捷模板。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RolePermissionPreset {
    ReadOnly,
    Member,
    Moderator,
    Admin,
}

impl RolePermissionPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::ReadOnly => "只读",
            Self::Member => "成员",
            Self::Moderator => "版主",
            Self::Admin => "管理员",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::ReadOnly => "readonly",
            Self::Member => "member",
            Self::Moderator => "moderator",
            Self::Admin => "admin",
        }
    }
}

/// 角色模板的 19 项权限状态，顺序与 `PERMISSIONS` 一致。
pub fn role_permission_preset(
    preset: RolePermissionPreset,
) -> [(&'static str, PermissionState); 19] {
    use PermissionState::{Allow, Deny, Unset};
    use RolePermissionPreset::{Admin, Member, Moderator, ReadOnly};
    let member = [
        ("VIEW_CHANNEL", Allow),
        ("CREATE_INVITE", Allow),
        ("SEND_MESSAGES", Allow),
        ("MENTION_EVERYONE", Allow),
        ("CONNECT_VOICE", Allow),
        ("SPEAK", Allow),
        ("REQUEST_TO_SPEAK", Unset),
        ("USE_SOUNDBOARD", Unset),
        ("MUTE_MEMBERS", Unset),
        ("DEAFEN_MEMBERS", Unset),
        ("MOVE_MEMBERS", Unset),
        ("SET_VOICE_CHANNEL_STATUS", Unset),
        ("MANAGE_MESSAGES", Unset),
        ("MANAGE_CHANNELS", Unset),
        ("MANAGE_ROLES", Unset),
        ("MANAGE_SERVER", Unset),
        ("KICK_MEMBERS", Unset),
        ("BAN_MEMBERS", Unset),
        ("ADMINISTRATOR", Unset),
    ];
    match preset {
        ReadOnly => [
            ("VIEW_CHANNEL", Allow),
            ("CREATE_INVITE", Unset),
            ("SEND_MESSAGES", Deny),
            ("MENTION_EVERYONE", Deny),
            ("CONNECT_VOICE", Unset),
            ("SPEAK", Unset),
            ("REQUEST_TO_SPEAK", Deny),
            ("USE_SOUNDBOARD", Deny),
            ("MUTE_MEMBERS", Deny),
            ("DEAFEN_MEMBERS", Deny),
            ("MOVE_MEMBERS", Deny),
            ("SET_VOICE_CHANNEL_STATUS", Deny),
            ("MANAGE_MESSAGES", Deny),
            ("MANAGE_CHANNELS", Deny),
            ("MANAGE_ROLES", Deny),
            ("MANAGE_SERVER", Deny),
            ("KICK_MEMBERS", Deny),
            ("BAN_MEMBERS", Deny),
            ("ADMINISTRATOR", Deny),
        ],
        Member => member,
        Moderator => [
            ("VIEW_CHANNEL", Allow),
            ("CREATE_INVITE", Allow),
            ("SEND_MESSAGES", Allow),
            ("MENTION_EVERYONE", Allow),
            ("CONNECT_VOICE", Allow),
            ("SPEAK", Allow),
            ("REQUEST_TO_SPEAK", Allow),
            ("USE_SOUNDBOARD", Allow),
            ("MUTE_MEMBERS", Allow),
            ("DEAFEN_MEMBERS", Allow),
            ("MOVE_MEMBERS", Allow),
            ("SET_VOICE_CHANNEL_STATUS", Allow),
            ("MANAGE_MESSAGES", Allow),
            ("MANAGE_CHANNELS", Unset),
            ("MANAGE_ROLES", Unset),
            ("MANAGE_SERVER", Unset),
            ("KICK_MEMBERS", Allow),
            ("BAN_MEMBERS", Allow),
            ("ADMINISTRATOR", Unset),
        ],
        Admin => [
            ("VIEW_CHANNEL", Allow),
            ("CREATE_INVITE", Allow),
            ("SEND_MESSAGES", Allow),
            ("MENTION_EVERYONE", Allow),
            ("CONNECT_VOICE", Allow),
            ("SPEAK", Allow),
            ("REQUEST_TO_SPEAK", Allow),
            ("USE_SOUNDBOARD", Allow),
            ("MUTE_MEMBERS", Allow),
            ("DEAFEN_MEMBERS", Allow),
            ("MOVE_MEMBERS", Allow),
            ("SET_VOICE_CHANNEL_STATUS", Allow),
            ("MANAGE_MESSAGES", Allow),
            ("MANAGE_CHANNELS", Allow),
            ("MANAGE_ROLES", Allow),
            ("MANAGE_SERVER", Allow),
            ("KICK_MEMBERS", Allow),
            ("BAN_MEMBERS", Allow),
            ("ADMINISTRATOR", Allow),
        ],
    }
}

#[cfg(test)]
mod role_preset_tests {
    use super::{role_permission_preset, PermissionState, RolePermissionPreset};

    #[test]
    fn admin_allows_everything() {
        let states = role_permission_preset(RolePermissionPreset::Admin);
        assert!(states.iter().all(|(_, state)| *state == PermissionState::Allow));
    }

    #[test]
    fn readonly_denies_writes() {
        let states = role_permission_preset(RolePermissionPreset::ReadOnly);
        assert!(states.contains(&("VIEW_CHANNEL", PermissionState::Allow)));
        assert!(states.contains(&("SEND_MESSAGES", PermissionState::Deny)));
        assert!(states.contains(&("ADMINISTRATOR", PermissionState::Deny)));
    }

    #[test]
    fn moderator_allows_management_of_messages_and_members() {
        let states = role_permission_preset(RolePermissionPreset::Moderator);
        assert!(states.contains(&("MANAGE_MESSAGES", PermissionState::Allow)));
        assert!(states.contains(&("KICK_MEMBERS", PermissionState::Allow)));
        assert!(states.contains(&("ADMINISTRATOR", PermissionState::Unset)));
    }
}

#[derive(Clone, Debug, Default)]
pub struct DiscoverDetail {
    pub id: String,
    pub name: String,
    pub color: u32,
    pub icon_url: String,
    pub banner_url: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub members: usize,
    pub owner_name: String,
    pub joined: bool,
    pub categories: Vec<(String, Vec<(String, String)>)>,
    pub uncategorized: Vec<(String, String)>,
    pub welcome_headline: String,
    pub welcome_description: String,
    pub rules: Vec<(String, String)>,
    pub preview_channel: Option<(String, String)>,
    pub preview_messages: Vec<DiscoverPreviewMessage>,
    pub preview_members: Vec<DiscoverMember>,
}

#[derive(Clone, Debug, Default)]
pub struct DiscoverPreviewMessage {
    pub author: String,
    pub color: u32,
    pub content: String,
}

#[derive(Clone, Debug, Default)]
pub struct DiscoverMember {
    pub name: String,
    pub color: u32,
    pub bot: bool,
}

impl DiscoverDetail {
    pub fn badge(&self) -> String {
        self.name.chars().next().unwrap_or('?').to_string()
    }
}
