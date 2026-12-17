#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Royal-blue dark dashboard with the wellbeing bars as the hero component,
mirroring the real web UI of ARA 1167.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ROYAL = (37, 99, 235)
SKY = (56, 189, 248)
VIOLET = (124, 58, 237)
ROSE = (244, 63, 94)
DAYS = [("12-11", 5.37), ("12-12", 5.86), ("12-13", 3.51), ("12-14", 2.20),
        ("12-15", 5.61), ("12-16", 6.54), ("12-17", 7.86)]


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def bar_color(v):
    if v >= 7:
        return SKY
    if v >= 5:
        return ROYAL
    if v >= 3.5:
        return VIOLET
    return ROSE


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 10, 38))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(4 + int(8 * y / H), 10 + int(14 * y / H),
                                        38 + int(34 * y / H)))
    d.ellipse([-200, -240, 460, 320], fill=ROYAL + (70,))
    d.ellipse([820, 430, 1380, 920], fill=(29, 78, 216) + (55,))
    # top pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(147, 197, 253, 30),
                        outline=(147, 197, 253, 80))
    d.text((72, 50), "ARA 1167 · Caregiver Diary", font=font(26, True),
           fill=(234, 241, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28,
                            fill=ROYAL if i == 0 else (147, 197, 253, 35))
        d.text((x + 16, 52), lab, font=font(20, True),
               fill=(239, 246, 255) if i == 0 else (191, 219, 254))
    d.text((52, 118), "Wellbeing bars, day by day", font=font(30, True),
           fill=(234, 241, 255))
    # hero panel: vertical bars
    d.rounded_rectangle([48, 180, 760, 690], 32, fill=(37, 99, 235, 26),
                        outline=(147, 197, 253, 70), width=2)
    base, top = 620, 250
    d.line([(80, base), (728, base)], fill=(147, 197, 253, 140), width=3)
    slot = (728 - 80) / len(DAYS)
    grow = 0.55 + 0.45 * t
    for i, (lab, v) in enumerate(DAYS):
        bw = 62
        x = 80 + slot * i + (slot - bw) / 2
        h = (v / 10.0) * (base - top) * grow
        col = bar_color(v)
        d.rounded_rectangle([x, base - h, x + bw, base], 12, fill=col + (235,))
        d.rectangle([x + 6, base - h + 4, x + bw - 6, base - h + 18],
                    fill=SKY + (90,) if col == ROYAL else col + (255,))
        d.text((x + bw / 2, base - h - 34), f"{v:.2f}", font=font(20, True),
               fill=(255, 255, 255), anchor="ma")
        d.text((x + bw / 2, base + 12), lab, font=font(18),
               fill=(147, 180, 255), anchor="ma")
    # side KPI cards
    cards = [("MEAN WELLBEING", "5.28"), ("MEAN SLEEP", "6.07h"),
             ("TREND", "improving")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([792, y, 1152, y + 112], 28,
                            fill=(147, 197, 253, 26), outline=(147, 197, 253, 70))
        d.text((822, y + 18), lab, font=font(19, True), fill=SKY)
        d.text((822, y + 48), val, font=font(38, True), fill=(255, 255, 255))
    d.rounded_rectangle([792, 576, 1152, 690], 28, fill=(251, 191, 36, 26),
                        outline=(251, 191, 36, 120))
    d.text((822, 594), "GENTLE ALERTS", font=font(19, True), fill=(253, 230, 138))
    d.text((822, 628), "short sleep · fatigue", font=font(24, True),
           fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
