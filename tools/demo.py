"""Builds docs/demo: the real interface, with an invented computer behind it."""

import shutil

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "demo"
BANNER = '  <p class="demo">Démonstration : tout est inventé, rien n’est lu sur ton appareil. <a href="https://github.com/omar04-DW/JudasFile">Le vrai programme</a></p>\n</body>'


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, old
    return text.replace(old, new)


def main() -> None:
    shutil.rmtree(OUT, ignore_errors=True)
    shutil.copytree(ROOT / "ui", OUT)
    for name in ("link.js", "demo.css"):
        shutil.copy(ROOT / "tools" / "demo" / name, OUT / name)
    page = (OUT / "index.html").read_text(encoding="utf-8")
    page = once(page, "</body>", BANNER)
    page = once(page, '  <link rel="stylesheet" href="style.css">', '  <link rel="stylesheet" href="style.css">\n  <link rel="stylesheet" href="demo.css">')
    page = once(page, "<title>JudasFile</title>", '<title>JudasFile</title>\n  <meta http-equiv="Content-Security-Policy" content="default-src \'none\'; script-src \'self\'; style-src \'self\'; img-src \'self\'; base-uri \'none\'; form-action \'none\'">\n  <meta name="description" content="Essaie JudasFile dans ton navigateur, avec un ordinateur inventé.">')
    (OUT / "index.html").write_text(page, encoding="utf-8", newline="\n")
    print(f"docs/demo: {sum(1 for path in OUT.rglob('*') if path.is_file())} files")


if __name__ == "__main__":
    main()
