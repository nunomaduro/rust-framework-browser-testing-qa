//! Popovers: row menus that close by themselves, a panel that doesn't, a menu inside a menu, and a
//! hint that follows the mouse.

use crate::support::*;

#[laravel::test]
async fn a_menu_shows_its_items_only_while_its_open(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .assert_present("#menu-2")
        .assert_missing("#menu-2")
        .assert_dont_see("Move to trash")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .assert_visible("#menu-2")
        .assert_missing("#menu-3")
        .assert_see("Move to trash")
        .assert_see_in("#menu-2", "Rename")
        .assert_script("document.querySelector('#menu-2').matches(':popover-open')", true)
        // Its button toggles it.
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .assert_missing("#menu-2")
        .assert_dont_see("Move to trash")
        .await;
}

#[laravel::test]
async fn a_menu_closes_on_escape_on_a_click_elsewhere_and_for_another_menu(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .assert_visible("#menu-2")
        .keys(&format!("[data-test=file-{BUDGET}] .more"), "Escape")
        .assert_missing("#menu-2")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .assert_visible("#menu-2")
        .click(":is(h1)")
        .assert_missing("#menu-2")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .assert_visible("#menu-2")
        // The first row's button is above the open menu, so the click reaches it.
        .click("[data-test=file-1] .more")
        .assert_visible("#menu-1")
        .assert_missing("#menu-2")
        .await;
}

#[laravel::test]
async fn a_manual_popover_stays_until_its_own_button_hides_it(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .assert_dont_see("No uploads in progress.")
        .press("Uploads")
        .assert_see("No uploads in progress.")
        .click(":is(h1)")
        .keys("#show-uploads", "Escape")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .assert_visible("#menu-2")
        .assert_visible("#uploads")
        .click("Rename")
        .dismiss_dialog()
        .assert_see("No uploads in progress.")
        .press("Hide uploads")
        .assert_missing("#uploads")
        .assert_dont_see("No uploads in progress.")
        .await;
}

#[laravel::test]
async fn a_menu_opens_another_from_inside(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .click(&format!("[data-test=file-{ROADMAP}] .more"))
        .assert_dont_see_in("#menu-3", "Unknown folder")
        .assert_missing("#move-3")
        .click("Move to")
        .assert_visible("#move-3")
        .assert_visible("#menu-3")
        .assert_see_in("#move-3", "Projects")
        // Escape closes only the inner menu.
        .keys("#move-3 button", "Escape")
        .assert_missing("#move-3")
        .assert_visible("#menu-3")
        .click("Move to")
        .click("#move-3 [data-folder=Archive]")
        .assert_see_in("#toast", "Moved “Roadmap.pdf” to Archive.")
        .assert_see_in("[data-test=file-3] .location", "Archive")
        .assert_missing("#menu-3")
        .await;

    assert_eq!(drive.find("Roadmap.pdf").map(|file| file.location).as_deref(), Some("Archive"));
}

#[laravel::test]
async fn hovering_shows_a_hint_that_leaves_with_the_mouse(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .assert_dont_see("Syncing checks your other devices for newer copies.")
        .hover("#sync-help")
        .assert_see("Syncing checks your other devices for newer copies.")
        .assert_visible("#sync-tip")
        .hover(":is(h1)")
        .assert_dont_see("Syncing checks your other devices for newer copies.")
        .assert_missing("#sync-tip")
        // A hint doesn't close a menu, and a menu closes a hint.
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .hover("#sync-help")
        .assert_see("Syncing checks your other devices for newer copies.")
        .assert_visible("#menu-2")
        .await;
}

#[laravel::test]
async fn a_menu_item_over_other_buttons_takes_the_click(app: Application) {
    let drive = app.swap(Drive::default());
    // The rows whose buttons lie under the middle of the open menu's first item.
    let under = "(({ x, y, width, height }) => document.elementsFromPoint(x + width / 2, y + height / 2).filter((element) => element.matches('.more, .share')).map((element) => element.closest('tr').dataset.name))(document.querySelector('#menu-2 [data-action=rename]').getBoundingClientRect())";

    let page = app.visit("/").click(&format!("[data-test=file-{BUDGET}] .more")).assert_visible("#menu-2").await;
    assert_eq!(page.script::<Vec<String>>(under).await, ["Roadmap.pdf"]);

    page.click("Rename")
        .assert_dialog_opened("Rename “Budget.xlsx” to:")
        .accept_prompt("Budget 2027.xlsx")
        .assert_see_in("#toast", "Renamed to “Budget 2027.xlsx”.")
        .assert_missing("#share")
        .assert_missing("#menu-3")
        .await;
    assert_eq!(drive.names(false)[1..3], ["Budget 2027.xlsx", "Roadmap.pdf"]);
}
