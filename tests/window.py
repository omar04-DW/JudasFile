"""The window, in a real browser, talking to the real program. Every folder is a throwaway one."""

import sys

from playwright.sync_api import sync_playwright

from support import Judas


def the_first_visit_sets_a_trap(page, judas):
    page.get_by_role("heading", name="Tends ton premier piège").wait_for()
    page.get_by_role("button", name="Plus").click()
    page.get_by_role("checkbox", name="Bureau").uncheck()
    page.get_by_role("button", name="Poser 4 leurres").click()
    page.get_by_role("heading", name="4 leurres à l’affût").wait_for()
    assert len(list((judas.home / "Documents").iterdir())) == 4
    assert not list((judas.home / "Bureau").iterdir())


def an_exercise_ends_with_nothing_lost(page, judas):
    page.get_by_role("button", name="Lance une fausse attaque").click()
    page.get_by_role("heading", name="L’intrus a mordu").wait_for(timeout=15_000)
    assert page.locator(".figures dd").first.inner_text() == "0 sur 40"
    page.get_by_role("button", name="Voir les preuves").click()
    page.get_by_role("heading", name="Les preuves").wait_for()
    assert page.get_by_role("button", name="Le laisser repartir").count() == 0
    number = page.locator(".facts div", has_text="Numéro").locator("dd").inner_text()
    assert number == str(judas.state()["incidents"][0]["program"]["pid"]), number
    page.get_by_role("button", name="Arrêter ce programme").click()
    page.get_by_text("Exercice. Arrêté par toi").wait_for()
    page.get_by_role("link", name="Veille", exact=True).click()
    page.get_by_role("heading", name="Exercice réussi").wait_for()
    page.get_by_role("button", name="Fermer").click()
    page.get_by_role("heading", name="Tends ton premier piège").wait_for()


def without_protection_everything_is_lost(page, judas):
    page.get_by_role("link", name="Réglages").click()
    page.get_by_role("switch", name="Figer les programmes").uncheck()
    page.wait_for_function("!document.querySelector('[role=switch]').checked")
    page.get_by_role("link", name="Veille", exact=True).click()
    page.get_by_role("button", name="Lance une fausse attaque").click()
    page.get_by_role("heading", name="Tout a été abîmé").wait_for(timeout=25_000)
    assert page.locator(".figures dd").first.inner_text() == "40 sur 40"


def decoys_are_removed_after_a_question(page, judas):
    judas.plant(3)
    page.get_by_role("link", name="Leurres").click()
    page.get_by_role("button", name="Tout retirer").click()
    page.get_by_role("button", name="Annuler").click()
    assert len(list(judas.folder.iterdir())) == 3
    page.locator(".row .bare").first.click()
    page.wait_for_function("document.querySelectorAll('.folder .row').length === 2")
    page.get_by_role("button", name="Tout retirer").click()
    page.get_by_role("button", name="Retirer", exact=True).last.click()
    page.get_by_text("Aucun leurre pour l’instant").wait_for()
    assert not list(judas.folder.iterdir())


def a_report_can_be_saved_and_the_diary_read(page, judas):
    judas.post("drill")
    page.get_by_role("heading", name="L’intrus a mordu").wait_for(timeout=15_000)
    page.get_by_role("button", name="Voir les preuves").click()
    with page.expect_download() as download:
        page.get_by_role("button", name="Enregistrer le rapport").click()
    assert "judasfile" in download.value.path().read_text("utf-8")
    page.get_by_role("link", name="Affaires").first.click()
    page.get_by_role("tab", name="Journal scellé").click()
    page.get_by_text("Journal intact").wait_for()
    page.get_by_text("Fausse attaque sur 40 fichiers").wait_for()


def the_window_says_when_the_program_is_gone(page, judas):
    page.get_by_role("heading", name="Tends ton premier piège").wait_for()
    judas.stop()
    page.get_by_role("heading", name="Connexion perdue").wait_for(timeout=15_000)


def a_small_window_has_no_sideways_scroll(page, judas):
    judas.plant(3)
    page.set_viewport_size({"width": 360, "height": 740})
    for name in ("Veille", "Leurres", "Affaires", "Réglages"):
        page.get_by_role("link", name=name, exact=True).click()
        page.get_by_role("heading", level=1).wait_for()
        assert page.evaluate("document.documentElement.scrollWidth") <= 360, name


def the_words_never_cover_the_fish(page, judas):
    judas.plant(3)
    page.get_by_role("heading", name="3 leurres à l’affût").wait_for()
    for width, height in ((1000, 700), (1100, 860), (1280, 720), (1360, 850)):
        page.set_viewport_size({"width": width, "height": height})
        right = page.evaluate("Math.max(...[...document.querySelectorAll('.hero > *')].map((part) => part.getBoundingClientRect().right))")
        assert right <= width / 2, (width, height, right)
    for width, height in ((929, 973), (390, 844)):
        page.set_viewport_size({"width": width, "height": height})
        top = page.evaluate("document.querySelector('h1').getBoundingClientRect().top")
        assert top > height * 0.35, (width, height, top)


TESTS = [value for value in list(globals().values()) if callable(value) and getattr(value, "__code__", None) and value.__code__.co_varnames[:2] == ("page", "judas")]


def main() -> None:
    wanted = sys.argv[1] if len(sys.argv) > 1 else ""
    tests, failed = [test for test in TESTS if wanted in test.__name__], 0
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium", args=["--enable-unsafe-swiftshader"])
        for test in tests:
            errors = []
            with Judas() as judas:
                context = browser.new_context(viewport={"width": 1280, "height": 800}, locale="fr-FR")
                page = context.new_page()
                page.set_default_timeout(10_000)
                page.on("pageerror", lambda error: errors.append(str(error)))
                try:
                    page.goto(judas.address)
                    test(page, judas)
                    assert not errors, errors
                    print(f"ok    {test.__name__}", flush=True)
                except Exception as error:  # noqa: BLE001
                    failed += 1
                    print(f"FAIL  {test.__name__}: {type(error).__name__} {str(error)[:900]}", flush=True)
                context.close()
        browser.close()
    print(f"window: {len(tests) - failed} passed, {failed} failed")
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
