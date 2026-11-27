"""贴纸 / GIF 目录：静态资源清单与 URL 生成。

图片文件位于 `server/assets/catalog/`，由 `/catalog` 静态挂载提供。
资源来源为 Twemoji（CC-BY 4.0），见 `server/assets/catalog/README.md`。
"""

from __future__ import annotations

from app.config import settings

STICKER_PACKS: list[dict] = [
    {
        "id": "daily",
        "name": "日常",
        "stickers": [
            {"id": "laugh", "name": "笑到模糊", "emoji": "😂"},
            {"id": "tears", "name": "泪目", "emoji": "🥹"},
            {"id": "think", "name": "陷入思考", "emoji": "🤔"},
            {"id": "cool", "name": "稳了", "emoji": "😎"},
            {"id": "cheers", "name": "开香槟", "emoji": "🥳"},
            {"id": "ok", "name": "收到", "emoji": "👍"},
            {"id": "confetti", "name": "撒花", "emoji": "🎉"},
            {"id": "fire", "name": "上分", "emoji": "🔥"},
        ],
    },
    {
        "id": "cats",
        "name": "猫咪",
        "stickers": [
            {"id": "cat-peek", "name": "猫猫探头", "emoji": "🐱"},
            {"id": "cat-happy", "name": "猫猫开心", "emoji": "😺"},
            {"id": "cat-grin", "name": "猫猫坏笑", "emoji": "😸"},
            {"id": "cat-lol", "name": "猫猫爆笑", "emoji": "😹"},
            {"id": "cat-love", "name": "猫猫心动", "emoji": "😻"},
            {"id": "cat-shock", "name": "猫猫震惊", "emoji": "🙀"},
            {"id": "cat-sad", "name": "猫猫委屈", "emoji": "😿"},
            {"id": "cat-angry", "name": "猫猫生气", "emoji": "😾"},
        ],
    },
    {
        "id": "gifts",
        "name": "礼物",
        "stickers": [
            {"id": "gift", "name": "礼物", "emoji": "🎁"},
            {"id": "cake", "name": "生日蛋糕", "emoji": "🎂"},
            {"id": "rose", "name": "玫瑰", "emoji": "🌹"},
            {"id": "dessert", "name": "来块甜品", "emoji": "🍰"},
            {"id": "toast", "name": "干杯", "emoji": "🥂"},
            {"id": "heart-gift", "name": "心意", "emoji": "💝"},
            {"id": "balloon", "name": "庆祝气球", "emoji": "🎈"},
            {"id": "teddy", "name": "抱抱熊", "emoji": "🧸"},
        ],
    },
]

GIF_CATEGORIES = ["热门", "反应", "搞怪", "动物"]

GIFS: list[dict] = [
    {
        "id": "laugh",
        "title": "爆笑",
        "emoji": "😂",
        "color": 0xFEE75C,
        "category": "热门",
        "tags": ["笑", "哈哈", "爆笑"],
    },
    {
        "id": "clap",
        "title": "鼓掌",
        "emoji": "👏",
        "color": 0x57F287,
        "category": "热门",
        "tags": ["鼓掌", "拍手", "赞"],
    },
    {
        "id": "thumbs",
        "title": "点赞",
        "emoji": "👍",
        "color": 0x5865F2,
        "category": "热门",
        "tags": ["赞", "好", "同意"],
    },
    {"id": "shock", "title": "震惊", "emoji": "😱", "color": 0xED4245, "category": "热门", "tags": ["震惊", "惊吓"]},
    {"id": "meh", "title": "无语", "emoji": "😑", "color": 0x95A5A6, "category": "热门", "tags": ["无语", "无聊"]},
    {
        "id": "yes",
        "title": "同意",
        "emoji": "✅",
        "color": 0x57F287,
        "category": "反应",
        "tags": ["同意", "对", "好的"],
    },
    {"id": "no", "title": "拒绝", "emoji": "❌", "color": 0xED4245, "category": "反应", "tags": ["拒绝", "不要", "错"]},
    {"id": "angry", "title": "生气", "emoji": "😡", "color": 0xED4245, "category": "反应", "tags": ["生气", "愤怒"]},
    {"id": "think", "title": "思考", "emoji": "🤔", "color": 0x9B59B6, "category": "反应", "tags": ["思考", "想想"]},
    {"id": "thanks", "title": "感谢", "emoji": "🙏", "color": 0x00B0F4, "category": "反应", "tags": ["感谢", "谢谢"]},
    {"id": "dance", "title": "跳舞", "emoji": "🕺", "color": 0xEB459E, "category": "搞怪", "tags": ["跳舞", "舞"]},
    {"id": "party", "title": "庆祝", "emoji": "🎉", "color": 0xFEE75C, "category": "搞怪", "tags": ["庆祝", "撒花"]},
    {"id": "fish", "title": "摸鱼", "emoji": "🐟", "color": 0x00B0F4, "category": "搞怪", "tags": ["摸鱼", "划水"]},
    {"id": "boom", "title": "炸了", "emoji": "💥", "color": 0xED4245, "category": "搞怪", "tags": ["爆炸", "炸"]},
    {"id": "sleep", "title": "躺平", "emoji": "🛌", "color": 0x95A5A6, "category": "搞怪", "tags": ["躺平", "睡觉"]},
    {"id": "cat", "title": "猫猫", "emoji": "🐱", "color": 0xFEE75C, "category": "动物", "tags": ["猫", "猫猫"]},
    {"id": "dog", "title": "狗狗", "emoji": "🐶", "color": 0xE67E22, "category": "动物", "tags": ["狗", "狗狗"]},
    {"id": "panda", "title": "熊猫", "emoji": "🐼", "color": 0x1ABC9C, "category": "动物", "tags": ["熊猫"]},
    {"id": "rabbit", "title": "兔子", "emoji": "🐰", "color": 0xEB459E, "category": "动物", "tags": ["兔子"]},
    {"id": "penguin", "title": "企鹅", "emoji": "🐧", "color": 0x5865F2, "category": "动物", "tags": ["企鹅"]},
]


def sticker_url(sticker_id: str) -> str:
    return f"{settings.catalog_base_url.rstrip('/')}/stickers/{sticker_id}.png"


def gif_url(gif_id: str) -> str:
    return f"{settings.catalog_base_url.rstrip('/')}/gifs/{gif_id}.gif"


def sticker_packs_out() -> list[dict]:
    return [
        {
            "id": pack["id"],
            "name": pack["name"],
            "stickers": [
                {
                    "id": item["id"],
                    "name": item["name"],
                    "pack": pack["name"],
                    "emoji": item["emoji"],
                    "url": sticker_url(item["id"]),
                }
                for item in pack["stickers"]
            ],
        }
        for pack in STICKER_PACKS
    ]


def sticker_out(item: dict) -> dict:
    for pack in STICKER_PACKS:
        for sticker in pack["stickers"]:
            if sticker["id"] == item["id"]:
                return {
                    "id": sticker["id"],
                    "name": sticker["name"],
                    "pack": pack["name"],
                    "emoji": sticker["emoji"],
                    "url": sticker_url(sticker["id"]),
                }
    raise KeyError(item["id"])


def gifs_out() -> list[dict]:
    return [
        {
            "id": gif["id"],
            "title": gif["title"],
            "emoji": gif["emoji"],
            "color": gif["color"],
            "category": gif["category"],
            "tags": gif["tags"],
            "url": gif_url(gif["id"]),
        }
        for gif in GIFS
    ]


def gif_out(gif_id: str) -> dict:
    for gif in gifs_out():
        if gif["id"] == gif_id:
            return gif
    raise KeyError(gif_id)
