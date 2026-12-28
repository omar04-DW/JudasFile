"""Draws the two icons of the program: the fish behind its peephole, calm then alarmed."""

import io
import struct

from PIL import Image
from stage import ROOT, stage

SMALL = """<style>body{margin:0;background:transparent}</style><svg width="SIZE" height="SIZE" viewBox="0 0 32 32" style="display:block"><circle cx="16" cy="16" r="13.6" fill="#071013" stroke="#d3a25a" stroke-width="3.6"/><circle cx="16" cy="16" r="8.8" fill="COLOR"/><circle cx="16" cy="16" r="4.4" fill="#05090b"/><circle cx="18.6" cy="13.4" r="1.7" fill="#f2fffa"/></svg>"""


def ico(pictures):
    head, data = struct.pack("<HHH", 0, 1, len(pictures)), b""
    for picture in pictures:
        buffer = io.BytesIO()
        picture.save(buffer, "PNG")
        side = picture.width % 256
        head += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, buffer.tell(), 6 + 16 * len(pictures) + len(data))
        data += buffer.getvalue()
    return head + data


def main():
    with stage(512, 512) as page:
        for name, play, color in (("judas", "calm", "#55e3ae"), ("alerte", "held", "#ff6a52")):
            page.goto(page.url)
            page.wait_for_function("document.title === 'ready'")
            page.evaluate("""(play) => {
                cancelAnimationFrame(abyss.running); abyss.wake = () => {}; abyss.running = 1; abyss.scale = 1;
                abyss.look("case", { peep: true, glass: [0.5, 0.5, 0.455] });
                abyss.play = { name: play, since: 0 };
                const { frame } = abyss;
                for (let i = 0; i < 260; i++) {
                    abyss.time = 2.1 + i / 60;
                    Object.assign(abyss.now, { eye: [0, 0.15, 7.4], target: [0, 0.12, 0], fish: [0.95, -0.62, 0], yaw: -0.4, angle: 0.56 });
                    abyss.lids = 0; frame.call(abyss, 1 / 60);
                }
            }""", play)
            picture = Image.open(io.BytesIO(page.screenshot())).convert("RGBA")
            # Cut around the brass ring, with a smooth edge.
            radius = 0.455 * 1.068 * 512
            mask = Image.new("L", picture.size)
            mask.putdata([round(255 * min(1, max(0, radius - ((x - 255.5) ** 2 + (y - 255.5) ** 2) ** 0.5))) for y in range(512) for x in range(512)])
            picture.putalpha(mask)
            pictures = [picture.resize((side, side), Image.LANCZOS) for side in (256, 128, 64, 48)]
            for side in (32, 24, 20, 16):
                page.set_content(SMALL.replace("SIZE", str(side)).replace("COLOR", color))
                pictures.append(Image.open(io.BytesIO(page.screenshot(clip={"x": 0, "y": 0, "width": side, "height": side}, omit_background=True))).convert("RGBA"))
            (ROOT / "icons" / f"{name}.ico").write_bytes(ico(pictures))
            picture.save(ROOT / "icons" / f"{name}.png")


if __name__ == "__main__":
    main()
