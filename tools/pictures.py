"""Takes the pictures of the README and of the guide from the demonstration, where every name is invented,
and draws the short film of a catch."""

import io
import sys

from PIL import Image
from playwright.sync_api import sync_playwright
from stage import ROOT, site, stage

OUT = ROOT / "docs" / "images"


def save(data: bytes, name: str, width: int = 0) -> None:
    picture = Image.open(io.BytesIO(data)).convert("RGB")
    if width:
        picture = picture.resize((width, round(picture.height * width / picture.width)), Image.LANCZOS)
    picture.save(OUT / f"{name}.webp", quality=86, method=6)


def interface() -> None:
    with site() as address, sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium")
        page = browser.new_page(viewport={"width": 1360, "height": 860}, device_scale_factor=1.5, locale="fr-FR")
        page.goto(f"{address}/docs/demo/index.html")
        page.evaluate("document.querySelector('.demo').remove()")

        def shot(name, wait=1800):
            page.wait_for_timeout(wait)
            save(page.screenshot(), name)

        shot("veille", 2600)
        page.get_by_role("link", name="Leurres").click()
        page.locator(".folder .row").nth(1).hover()
        shot("leurres")
        page.evaluate("scrollTo(0, 0)")
        page.mouse.move(900, 700)
        shot("poser", 900)
        page.get_by_role("link", name="Veille", exact=True).click()
        page.get_by_role("button", name="Lancer une fausse attaque").click()
        page.get_by_role("heading", name="L’intrus a mordu").wait_for()
        shot("exercice", 1500)
        page.get_by_role("button", name="Voir les preuves").click()
        shot("affaire", 2300)
        page.get_by_role("button", name="Arrêter ce programme").click()
        page.get_by_role("link", name="Affaires").first.click()
        page.get_by_role("tab", name="Journal scellé").click()
        shot("journal", 1500)
        page.get_by_role("link", name="Réglages").click()
        shot("reglages", 1500)
        browser.close()


def scenes() -> None:
    """Four moments of a catch, and the cover of the guide."""
    with stage(900, 640) as page:
        page.evaluate("const f = abyss.frame.bind(abyss); abyss.frame = (dt) => { abyss.now.fish = [1.25, -0.2, 0]; f(dt); }; abyss.run(2)")
        save(page.screenshot(), "temps-1")
        for name, seconds in (("temps-2", 0.86), ("temps-3", 0.22), ("temps-4", 1.75)):
            page.evaluate("(seconds) => { abyss.act('hunt'); abyss.run(seconds); }", seconds)
            save(page.screenshot(), name)
    with stage(794, 1123, 2) as page:
        page.evaluate("""() => {
          const f = abyss.frame.bind(abyss);
          abyss.show(Array.from({ length: 12 }, (_, id) => ({ id: String(id), state: 'armed' })));
          abyss.frame = (dt) => { Object.assign(abyss.now, { eye: [0, 0.3, 12.4], target: [0, 0.9, 0], fish: [1.5, -1.75, 0], yaw: -0.62 }); f(dt); };
          abyss.run(3);
        }""")
        save(page.screenshot(), "couverture", 1240)


def film() -> None:
    """Drawn picture by picture, so that it is smooth whatever the speed of the computer."""
    rate, pictures = 20, []
    with stage(860, 484) as page:
        page.evaluate("""() => {
          abyss.show(Array.from({ length: 7 }, (_, id) => ({ id: String(id), state: 'armed' })));
          const f = abyss.frame.bind(abyss);
          abyss.frame = (dt) => { abyss.now.fish = [1.1, -0.2, 0]; f(dt); };
          abyss.run(3);
        }""")
        for index in range(rate * 8):
            time = index / rate
            play = "calm" if time < 1.2 else "hunt" if time < 4.4 else "crushed"
            page.evaluate("([play, step]) => { if (play !== 'crushed' || !abyss.over) abyss.act(play); abyss.over = play === 'crushed'; for (let i = 0; i < 3; i++) { abyss.time += step / 3; abyss.frame(step / 3); } }", [play, 1 / rate])
            pictures.append(Image.open(io.BytesIO(page.screenshot())).convert("RGB"))
    # The end melts into the beginning, so that the loop has no jump.
    for index in range(10):
        pictures[-10 + index] = Image.blend(pictures[-10 + index], pictures[0], (index + 1) / 11)
    pictures[0].save(OUT / "morsure.webp", save_all=True, append_images=pictures[1:], duration=round(1000 / rate), loop=0, quality=78, method=4)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for task in (interface, scenes, film):
        if len(sys.argv) < 2 or task.__name__ in sys.argv[1:]:
            task()
