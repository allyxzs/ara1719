#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL only, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PALETTE = "#facc15"
MOTIF = "shield"
TITLE = "ARA 1719 · Injury Prevention Checklist"
SUB = 'Shield warm-up panel'
STATS = [('0–100', 'readiness'), ('8 checks', 'sleep → gear'), ('EN/PT/ES', 'trilingual')]

def hexrgb(h):
    return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))

ACC = hexrgb(PALETTE); BG = (7, 11, 18); CARD = (17, 26, 40); TXT = (229, 237, 247); MUT = (168, 184, 204)
FB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FR = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"

def font(bold, size):
    try:
        return ImageFont.truetype(FB if bold else FR, size)
    except Exception:
        return ImageFont.load_default()

def motif(d, cx, cy, r, phase):
    if MOTIF == "ring":
        for i, rr in enumerate([r, int(r*.72), int(r*.44)]):
            d.arc([cx-rr, cy-rr, cx+rr, cy+rr], start=-90+phase*(i+1), end=250+phase*(i+1),
                  fill=ACC if i == 0 else tuple(int(c*(0.55+0.2*i)) for c in ACC), width=max(6, r//9))
        d.ellipse([cx-16, cy-16, cx+16, cy+16], fill=ACC)
    elif MOTIF == "plates":
        for i, dx in enumerate([-int(r*1.5), 0, int(r*1.5)]):
            rr = r if i == 1 else int(r*.8)
            d.ellipse([cx+dx-rr, cy-rr, cx+dx+rr, cy+rr], outline=ACC, width=7)
            d.ellipse([cx+dx-rr//2, cy-rr//2, cx+dx+rr//2, cy+rr//2], outline=tuple(int(c*.6) for c in ACC), width=4)
            a = math.radians(phase*3 + i*120)
            d.ellipse([cx+dx+int(rr*.55*math.cos(a))-11, cy+int(rr*.55*math.sin(a))-11,
                       cx+dx+int(rr*.55*math.cos(a))+11, cy+int(rr*.55*math.sin(a))+11], fill=ACC)
    elif MOTIF == "arcs":
        for i, rr in enumerate([r, int(r*.74), int(r*.48)]):
            d.arc([cx-rr, cy-rr//2, cx+rr, cy+rr], start=180, end=180+150+phase,
                  fill=ACC if i == 0 else tuple(int(c*(0.5+0.22*i)) for c in ACC), width=max(6, r//10))
        d.ellipse([cx-11, cy+int(r*.42)-11, cx+11, cy+int(r*.42)+11], fill=(255, 255, 255))
    elif MOTIF == "shield":
        pts = [(cx, cy-r), (cx+int(r*.82), cy-int(r*.68)), (cx+int(r*.82), cy+int(r*.1)),
               (cx, cy+r), (cx-int(r*.82), cy+int(r*.1)), (cx-int(r*.82), cy-int(r*.68))]
        d.polygon(pts, fill=tuple(int(c*.22) for c in ACC), outline=ACC, width=8)
        k = 0.75 + 0.25*math.sin(math.radians(phase*4))
        d.line([(cx-int(r*.38), cy), (cx-int(r*.1), cy+int(r*.3*k)), (cx+int(r*.42), cy-int(r*.36*k))],
               fill=ACC, width=max(8, r//8), joint="curve")
    else:  # battery
        d.rounded_rectangle([cx-int(r*1.25), cy-int(r*.62), cx+int(r*1.05), cy+int(r*.62)], 26, outline=ACC, width=8)
        d.rounded_rectangle([cx+int(r*1.1), cy-int(r*.24), cx+int(r*1.3), cy+int(r*.24)], 8, fill=ACC)
        lit = 1 + int(phase/6) % 5
        for i in range(5):
            x = cx-int(r*1.05)+i*int(r*.42)
            col = ACC if i < lit else tuple(int(c*.28) for c in ACC)
            d.rounded_rectangle([x, cy-int(r*.42), x+int(r*.3), cy+int(r*.42)], 9, fill=col)

def frame(w, h, phase, big):
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img)
    for i in range(46):
        d.ellipse([-220+i*7, -260+i*5, 260+i*7, 220+i*5], outline=tuple(int(c*.16) for c in ACC))
    d.text((48, 40), TITLE, font=font(True, 40 if big else 30), fill=TXT)
    d.text((50, 96 if big else 82), SUB + "  ·  EN / PT / ES", font=font(False, 24 if big else 19), fill=ACC)
    card = [48, 150 if big else 128, w-48, h-150 if big else h-118]
    d.rounded_rectangle(card, 28, fill=CARD, outline=tuple(int(c*.55) for c in ACC), width=3)
    motif(d, w//2, (card[1]+card[3])//2, 150 if big else 104, phase)
    sw = (w-96-24)//3
    for i, (v, lab) in enumerate(STATS):
        x = 48 + i*(sw+12); y = h-(128 if big else 102)
        d.rounded_rectangle([x, y, x+sw, y+84 if big else y+68], 18, fill=CARD, outline=tuple(int(c*.5) for c in ACC), width=2)
        d.text((x+20, y+12), v, font=font(True, 30 if big else 23), fill=ACC)
        d.text((x+20, y+(52 if big else 43)), lab, font=font(False, 18 if big else 15), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1200, 760, 18, True).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, i*7, False) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok: print.png demo.gif")

if __name__ == "__main__":
    main()
