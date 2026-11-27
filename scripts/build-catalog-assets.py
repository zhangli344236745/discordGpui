#!/usr/bin/env python3
"""生成贴纸 / GIF 目录的真实图片资源。

贴纸与 GIF 的基础图形来自 Twemoji（CC-BY 4.0，https://github.com/jdecked/twemoji）。
脚本只在需要更新资源时运行，产物提交到 server/assets/catalog/：
  stickers/<id>.png  160x160
  gifs/<id>.gif      160x160，10 帧透明动画

用法：
  server/.venv/bin/python scripts/build-catalog-assets.py
"""

from __future__ import annotations

import io
import math
import urllib.request
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "server" / "assets" / "catalog"
CDN = "https://cdn.jsdelivr.net/gh/jdecked/twemoji@15.1.0/assets/72x72/{}.png"

STICKERS = {
    "laugh": "1f602",
    "tears": "1f979",
    "think": "1f914",
    "cool": "1f60e",
    "cheers": "1f973",
    "ok": "1f44d",
    "confetti": "1f389",
    "fire": "1f525",
    "cat-peek": "1f431",
    "cat-happy": "1f63a",
    "cat-grin": "1f638",
    "cat-lol": "1f639",
    "cat-love": "1f63b",
    "cat-shock": "1f640",
    "cat-sad": "1f63f",
    "cat-angry": "1f63e",
    "gift": "1f381",
    "cake": "1f382",
    "rose": "1f339",
    "dessert": "1f370",
    "toast": "1f942",
    "heart-gift": "1f49d",
    "balloon": "1f388",
    "teddy": "1f9f8",
}

GIFS = {
    "laugh": "1f602",
    "clap": "1f44f",
    "thumbs": "1f44d",
    "shock": "1f631",
    "meh": "1f611",
    "yes": "2705",
    "no": "274c",
    "angry": "1f621",
    "think": "1f914",
    "thanks": "1f64f",
    "dance": "1f57a",
    "party": "1f389",
    "fish": "1f41f",
    "boom": "1f4a5",
    "sleep": "1f6cc",
    "cat": "1f431",
    "dog": "1f436",
    "panda": "1f43c",
    "rabbit": "1f430",
    "penguin": "1f427",
}


def fetch(code: str) -> Image.Image:
    with urllib.request.urlopen(CDN.format(code), timeout=30) as resp:
        return Image.open(io.BytesIO(resp.read())).convert("RGBA")


def sticker(code: str) -> Image.Image:
    source = fetch(code)
    return source.resize((160, 160), Image.LANCZOS)


def animated(code: str, index: int) -> list[Image.Image]:
    """三种动画：弹跳、脉冲、摇摆，轮换使用避免所有 GIF 一样。"""
    source = fetch(code).resize((120, 120), Image.LANCZOS)
    frames: list[Image.Image] = []
    effect = index % 3
    for step in range(12):
        phase = step / 12 * math.tau
        canvas = Image.new("RGBA", (160, 160), (0, 0, 0, 0))
        if effect == 0:  # 弹跳
            scale = 1.0
            offset = int(abs(math.sin(phase)) * -18)
        elif effect == 1:  # 脉冲
            scale = 1.0 + 0.12 * math.sin(phase)
            offset = 0
        else:  # 摇摆
            scale = 1.0
            offset = 0
        size = max(48, int(120 * scale))
        sprite = source.resize((size, size), Image.LANCZOS)
        if effect == 2:
            sprite = sprite.rotate(8 * math.sin(phase), resample=Image.BICUBIC)
        x = (160 - sprite.width) // 2
        y = (160 - sprite.height) // 2 + offset
        canvas.alpha_composite(sprite, (x, y))
        frames.append(canvas)
    return frames


def to_transparent_palette(frame: Image.Image) -> Image.Image:
    """GIF 只有索引透明：保留 255 个颜色，把透明像素映射到专用索引。"""
    alpha = frame.getchannel("A")
    palette = frame.convert("RGB").convert("P", palette=Image.ADAPTIVE, colors=255)
    transparent = alpha.point(lambda value: 255 if value <= 128 else 0)
    palette.paste(255, transparent)
    return palette


def main() -> None:
    (OUT / "stickers").mkdir(parents=True, exist_ok=True)
    (OUT / "gifs").mkdir(parents=True, exist_ok=True)
    for name, code in STICKERS.items():
        target = OUT / "stickers" / f"{name}.png"
        sticker(code).save(target, "PNG", optimize=True)
        print("sticker", target.name, target.stat().st_size)
    for index, (name, code) in enumerate(GIFS.items()):
        target = OUT / "gifs" / f"{name}.gif"
        frames = [to_transparent_palette(frame) for frame in animated(code, index)]
        frames[0].save(
            target,
            "GIF",
            save_all=True,
            append_images=frames[1:],
            duration=70,
            loop=0,
            disposal=2,
            transparency=255,
            optimize=True,
        )
        print("gif", target.name, target.stat().st_size)


if __name__ == "__main__":
    main()
