#!/usr/bin/env python3
"""Turns scenarios.txt into one test suite per tool, written with that tool's own API.

Each step becomes the statement that the tool's docs recommend for it. What a tool lacks, such as a
polling helper, is in its hand-written `support.rs`, which the report counts apart from the tests.
"""
import json, pathlib, shlex, subprocess, sys

HERE = pathlib.Path(__file__).parent
# The label a person reads, and the `name` attribute of the field it belongs to.
FIELDS = {"Email": "email", "Password": "password", "Name": "name", "Plan": "plan", "Title": "title",
          "Priority": "priority", "Finished": "done", "Caption": "caption", "Document": "document",
          "I accept the terms": "terms", **{f"Field {n}": f"field{n}" for n in range(1, 11)}}
RADIOS = {"Monthly": ("billing", "monthly"), "Yearly": ("billing", "yearly")}
q = lambda text: json.dumps(text, ensure_ascii=False)


def parse():
    groups, group, test = {}, None, None
    for line in (HERE / "scenarios.txt").read_text().splitlines():
        if line.startswith("## "):
            group = groups.setdefault(line[3:].split(":")[0], [])
        elif line.startswith("  "):
            test[1].append(shlex.split(line))
        elif line and not line.startswith("#"):
            test = (line, [])
            group.append(test)
    limits = {"short": (1, 3, 40), "medium": (5, 10, 40), "long": (15, 99, 20)}
    for name, (low, high, count) in limits.items():
        assert len(groups[name]) == count, (name, len(groups[name]))
        for title, steps in groups[name]:
            assert low <= len(steps) <= high, (title, len(steps))
    names = [title for tests in groups.values() for title, _ in tests]
    assert len(set(names)) == 100
    return groups


# Laravel ------------------------------------------------------------------------------------------
def laravel(name, steps):
    out = []
    for index, (kind, *a) in enumerate(steps):
        f = FIELDS.get(a[0], "") if a else ""
        out += {
            "visit": lambda: [f"app.visit({q(a[0])})" if index == 0 else f".navigate({q(a[0])})"],
            "click": lambda: [f".click({q(a[0])})"],
            "press": lambda: [f".press({q(a[0])})"],
            "fill": lambda: [f".fill({q(f)}, {q(a[1])})"],
            "select": lambda: [f".select({q(f)}, {q(a[1])})"],
            "check": lambda: [f".check({q(f)})"],
            "uncheck": lambda: [f".uncheck({q(f)})"],
            "choose": lambda: [".radio({}, {})".format(*map(q, RADIOS[a[0]]))],
            "attach": lambda: [f".attach({q(f)}, {q('tests/fixtures/' + a[1])})"],
            "reload": lambda: [".refresh()"],
            "accept": lambda: [f".press({q(a[0])})", f".assert_dialog_opened({q(a[1])})", ".accept_dialog()"],
            "dismiss": lambda: [f".press({q(a[0])})", f".assert_dialog_opened({q(a[1])})", ".dismiss_dialog()"],
            "see": lambda: [f".assert_see({q(a[0])})"],
            "dont_see": lambda: [f".assert_dont_see({q(a[0])})"],
            "see_in": lambda: [f".assert_see_in({q(a[0])}, {q(a[1])})"],
            "path": lambda: [f".assert_path_is({q(a[0])})"],
            "title": lambda: [f".assert_title({q(a[0])})"],
            "value": lambda: [f".assert_value({q(f)}, {q(a[1])})"],
            "checked": lambda: [f".assert_checked({q(f)})"],
            "unchecked": lambda: [f".assert_not_checked({q(f)})"],
            "count": lambda: [f".assert_count({q(a[0])}, {a[1]})"],
        }[kind]()
    return f"#[laravel::test]\nasync fn {name}(app: Application) {{\n" + "\n".join(out) + "\n.await;\n}\n"


# The other tools: one statement per step ----------------------------------------------------------
def statements(table, opening, closing="Ok(())\n})\n}\n"):
    def write(name, steps):
        lines = []
        for kind, *a in steps:
            f = FIELDS.get(a[0], "") if a else ""
            lines.append(table[kind](a, f) + ";")
        return opening.format(name=name) + "\n".join(lines) + "\n" + closing
    return write


named = lambda f: q(f"[name={f}]")
radio = lambda a: q("[name={}][value={}]".format(*RADIOS[a[0]]))
flag = lambda value: "true" if value else "false"

playwright = statements({
    "visit": lambda a, f: f"page.goto({q(a[0])}, None).await?",
    "click": lambda a, f: f"link(&page, {q(a[0])}).click(None).await?",
    "press": lambda a, f: f"button(&page, {q(a[0])}).click(None).await?",
    "fill": lambda a, f: f"page.get_by_label({q(a[0])}, true).fill({q(a[1])}, None).await?",
    "select": lambda a, f: f"page.get_by_label({q(a[0])}, true).select_option({q(a[1])}, None).await?",
    "check": lambda a, f: f"page.get_by_label({q(a[0])}, true).check(None).await?",
    "uncheck": lambda a, f: f"page.get_by_label({q(a[0])}, true).uncheck(None).await?",
    "choose": lambda a, f: f"page.get_by_label({q(a[0])}, true).check(None).await?",
    "attach": lambda a, f: f"page.get_by_label({q(a[0])}, true).set_input_files(&fixture({q(a[1])}), None).await?",
    "reload": lambda a, f: "page.reload(None).await?",
    "accept": lambda a, f: f"confirm(&page, {q(a[0])}, {q(a[1])}, true).await?",
    "dismiss": lambda a, f: f"confirm(&page, {q(a[0])}, {q(a[1])}, false).await?",
    "see": lambda a, f: f"expect(page.get_by_text({q(a[0])}, false).first()).to_be_visible().await?",
    "dont_see": lambda a, f: f"expect(page.get_by_text({q(a[0])}, false)).to_have_count(0).await?",
    "see_in": lambda a, f: f"expect(page.locator({q(a[0])})).to_contain_text({q(a[1])}).await?",
    "path": lambda a, f: f"expect_page(&page).to_have_url({q(a[0])}).await?",
    "title": lambda a, f: f"expect_page(&page).to_have_title({q(a[0])}).await?",
    "value": lambda a, f: f"expect(page.get_by_label({q(a[0])}, true)).to_have_value({q(a[1])}).await?",
    "checked": lambda a, f: f"expect(page.get_by_label({q(a[0])}, true)).to_be_checked().await?",
    "unchecked": lambda a, f: f"expect(page.get_by_label({q(a[0])}, true)).to_be_unchecked().await?",
    "count": lambda a, f: f"expect(page.locator({q(a[0])})).to_have_count({a[1]}).await?",
}, "#[test]\nfn {name}() {{\nrun(async |page| {{\n")

viewpoint = statements({
    "visit": lambda a, f: f"page.goto(app.url({q(a[0])})).goto().await?",
    "click": lambda a, f: f"page.get_by_role(AriaRole::Link).with_name({q(a[0])}).build().click().await?",
    "press": lambda a, f: f"page.get_by_role(AriaRole::Button).with_name({q(a[0])}).build().click().await?",
    "fill": lambda a, f: f"fill(page, {q(a[0])}, {q(a[1])}).await?",
    "select": lambda a, f: f"page.get_by_label({q(a[0])}).select_option().value({q(a[1])}).await?",
    "check": lambda a, f: f"page.get_by_label({q(a[0])}).check().await?",
    "uncheck": lambda a, f: f"page.get_by_label({q(a[0])}).uncheck().await?",
    "choose": lambda a, f: f"page.get_by_label({q(a[0])}).check().await?",
    "attach": lambda a, f: f"page.get_by_label({q(a[0])}).set_input_files(&[fixture({q(a[1])})]).await?",
    "reload": lambda a, f: "page.reload().await?",
    "accept": lambda a, f: f"confirm(page, {q(a[0])}, {q(a[1])}, true).await?",
    "dismiss": lambda a, f: f"confirm(page, {q(a[0])}, {q(a[1])}, false).await?",
    # The substring form matches every ancestor and the text of scripts, so `see` uses the exact one,
    # and the last match, because the first can be the page's hidden `<title>`.
    "see": lambda a, f: f"expect(&page.get_by_text_exact({q(a[0])}).last()).to_be_visible().await?",
    "dont_see": lambda a, f: f"expect(&page.locator(\"body\").locator(\"*\").filter().has_text({q(a[0])})).to_have_count(0).await?",
    "see_in": lambda a, f: f"expect(&page.locator({q(a[0])})).to_contain_text({q(a[1])}).await?",
    "path": lambda a, f: f"expect_page(page).to_have_url(&app.url({q(a[0])})).await?",
    "title": lambda a, f: f"expect_page(page).to_have_title({q(a[0])}).await?",
    "value": lambda a, f: f"expect(&page.get_by_label({q(a[0])})).to_have_value({q(a[1])}).await?",
    "checked": lambda a, f: f"expect(&page.get_by_label({q(a[0])})).to_be_checked().await?",
    "unchecked": lambda a, f: f"expect(&page.get_by_label({q(a[0])})).not().to_be_checked().await?",
    "count": lambda a, f: f"expect(&page.locator({q(a[0])})).to_have_count({a[1]}).await?",
}, "#[test]\nfn {name}() {{\nrun(async |app, page| {{\n")

thirtyfour = statements({
    "visit": lambda a, f: f"driver.goto(app.url({q(a[0])})).await?",
    "click": lambda a, f: f"driver.query(By::LinkText({q(a[0])})).and_clickable().single().await?.click().await?",
    "press": lambda a, f: f"button(&driver, {q(a[0])}).await?.click().await?",
    "fill": lambda a, f: f"fill(&driver, {q(f)}, {q(a[1])}).await?",
    "select": lambda a, f: f"select(&driver, {q(f)}, {q(a[1])}).await?",
    "check": lambda a, f: f"driver.query(By::Name({q(f)})).and_not_selected().single().await?.click().await?",
    "uncheck": lambda a, f: f"driver.query(By::Name({q(f)})).and_selected().single().await?.click().await?",
    "choose": lambda a, f: f"driver.query(By::Css({radio(a)})).and_clickable().single().await?.click().await?",
    "attach": lambda a, f: f"driver.query(By::Name({q(f)})).single().await?.send_keys(fixture({q(a[1])})).await?",
    "reload": lambda a, f: "driver.refresh().await?",
    "accept": lambda a, f: f"confirm(&driver, {q(a[0])}, {q(a[1])}, true).await?",
    "dismiss": lambda a, f: f"confirm(&driver, {q(a[0])}, {q(a[1])}, false).await?",
    "see": lambda a, f: f"driver.query(By::Tag(\"body\")).with_text({q(a[0])}.match_partial()).single().await?",
    "dont_see": lambda a, f: f"driver.query(By::Tag(\"body\")).without_text({q(a[0])}.match_partial()).single().await?",
    "see_in": lambda a, f: f"driver.query(By::Css({q(a[0])})).with_text({q(a[1])}.match_partial()).single().await?",
    "path": lambda a, f: f"assert_url(&driver, &app.url({q(a[0])})).await?",
    "title": lambda a, f: f"assert_title(&driver, {q(a[0])}).await?",
    "value": lambda a, f: f"driver.query(By::Name({q(f)})).with_value({q(a[1])}).single().await?",
    "checked": lambda a, f: f"driver.query(By::Name({q(f)})).and_selected().single().await?",
    "unchecked": lambda a, f: f"driver.query(By::Name({q(f)})).and_not_selected().single().await?",
    "count": lambda a, f: f"assert_count(&driver, {q(a[0])}, {a[1]}).await?",
}, "#[tokio::test]\nasync fn {name}() -> TestResult {{\nrun(async |app, driver| {{\n", "Ok(())\n})\n.await\n}\n")


def devtools(await_, page):
    """chromiumoxide and headless_chrome: neither has assertions, so both use the same helpers."""
    return {
        "visit": lambda a, f: f"visit({page}, &app.url({q(a[0])})){await_}?",
        "click": lambda a, f: f"click_link({page}, {q(a[0])}){await_}?",
        "press": lambda a, f: f"press({page}, {q(a[0])}){await_}?",
        "fill": lambda a, f: f"fill({page}, {named(f)}, {q(a[1])}){await_}?",
        "select": lambda a, f: f"select({page}, {named(f)}, {q(a[1])}){await_}?",
        "check": lambda a, f: f"set_checked({page}, {named(f)}, true){await_}?",
        "uncheck": lambda a, f: f"set_checked({page}, {named(f)}, false){await_}?",
        "choose": lambda a, f: f"set_checked({page}, {radio(a)}, true){await_}?",
        "attach": lambda a, f: f"attach({page}, {named(f)}, &fixture({q(a[1])})){await_}?",
        "reload": lambda a, f: f"reload({page}){await_}?",
        "accept": lambda a, f: f"confirm({page}, {q(a[0])}, {q(a[1])}, true){await_}?",
        "dismiss": lambda a, f: f"confirm({page}, {q(a[0])}, {q(a[1])}, false){await_}?",
        "see": lambda a, f: f"assert_see({page}, {q(a[0])}){await_}?",
        "dont_see": lambda a, f: f"assert_dont_see({page}, {q(a[0])}){await_}?",
        "see_in": lambda a, f: f"assert_see_in({page}, {q(a[0])}, {q(a[1])}){await_}?",
        "path": lambda a, f: f"assert_url({page}, &app.url({q(a[0])})){await_}?",
        "title": lambda a, f: f"assert_title({page}, {q(a[0])}){await_}?",
        "value": lambda a, f: f"assert_value({page}, {named(f)}, {q(a[1])}){await_}?",
        "checked": lambda a, f: f"assert_checked({page}, {named(f)}, true){await_}?",
        "unchecked": lambda a, f: f"assert_checked({page}, {named(f)}, false){await_}?",
        "count": lambda a, f: f"assert_count({page}, {q(a[0])}, {a[1]}){await_}?",
    }


chromiumoxide = statements(devtools(".await", "&page"), "#[test]\nfn {name}() {{\nrun(async |app, page| {{\n")
headless = statements(devtools("", "tab"), "#[test]\nfn {name}() {{\nrun(|app, tab| {{\n")

TOOLS = {
    "app": laravel, "suites/playwright-rs": playwright, "suites/viewpoint": viewpoint,
    "suites/thirtyfour": thirtyfour, "suites/chromiumoxide": chromiumoxide, "suites/headless_chrome": headless,
}

groups = parse()
for directory, write in TOOLS.items():
    for group, tests in groups.items():
        path = HERE / directory / "tests/browser" / f"{group}.rs"
        body = "\n".join(write(name, steps) for name, steps in tests)
        path.write_text(f"//! Generated from `scenarios.txt` by `generate.py`.\n\nuse crate::support::*;\n\n{body}")
        subprocess.run(["rustfmt", "--edition", "2024", path], check=True)
steps = {group: sum(len(steps) for _, steps in tests) for group, tests in groups.items()}
print("tests:", {g: len(t) for g, t in groups.items()}, "steps:", steps, "total", sum(steps.values()))
