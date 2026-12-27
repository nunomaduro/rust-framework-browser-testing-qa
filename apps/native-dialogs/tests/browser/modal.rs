//! Modal and non-modal `<dialog>` elements: what they show, how they close, where the focus goes, and
//! dialogs that open from another dialog or inside a shadow root.

use crate::support::*;

const RETURNED: &str = "document.querySelector('#share').returnValue";
const LINK_ON: &str = "Anyone with the link will be able to open “Budget.xlsx”. Turn it on?";

#[laravel::test]
async fn a_modal_shows_its_content_only_while_its_open(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .assert_present("#share")
        .assert_missing("#share")
        .assert_dont_see("General access")
        .press(&format!("[data-test=file-{BUDGET}] .share"))
        .assert_visible("#share")
        .assert_see("Share “Budget.xlsx”")
        .assert_see_in("#share", "General access")
        .assert_script("document.querySelector('#share').matches(':modal')", true)
        // Every dialog has a Cancel or a Close button, and only the open one's is pressed.
        .press("Cancel")
        .assert_missing("#share")
        .assert_dont_see("General access")
        .assert_script(RETURNED, "cancel")
        .await;
}

#[laravel::test]
async fn escape_closes_a_modal_and_the_focus_returns_to_its_opener(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .press(&format!("[data-test=file-{ROADMAP}] .share"))
        .assert_focused("#share-email")
        .assert_focused("Add people")
        .fill("Add people", "grace@example.com")
        .keys("#share-email", "Escape")
        .assert_missing("#share")
        .assert_focused(&format!("[data-test=file-{ROADMAP}] .share"))
        .assert_not_focused(&format!("[data-test=file-{BUDGET}] .share"))
        .assert_script(RETURNED, "")
        .await;

    assert!(drive.find("Roadmap.pdf").expect("the roadmap exists").people.is_empty());
}

#[laravel::test]
async fn a_form_closes_its_dialog_with_the_buttons_value(app: Application) {
    let drive = app.swap(Drive::default());

    // The browser keeps the dialog open while its form is invalid.
    app.visit("/")
        .press(&format!("[data-test=file-{BUDGET}] .share"))
        .press("Send invite")
        .assert_visible("#share")
        .assert_script("document.querySelector('#share-email').matches(':invalid')", true)
        .fill("email", "grace@example.com")
        .select("Role", "Editor")
        .press("Send invite")
        .assert_missing("#share")
        .assert_script(RETURNED, "share")
        .assert_see_in("#toast", "Invited grace@example.com.")
        .assert_see_in(&format!("[data-test=file-{BUDGET}]"), "1 with access")
        .press(&format!("[data-test=file-{BUDGET}] .share"))
        .assert_see_in("#share-people", "grace@example.com (Editor)")
        .assert_value("email", "")
        .await;

    let budget = drive.find("Budget.xlsx").expect("the budget exists");
    assert_eq!(budget.people, [Person { email: "grace@example.com".to_owned(), role: "Editor".to_owned() }]);
}

#[laravel::test]
async fn a_click_on_the_backdrop_closes_only_a_dialog_that_allows_it(app: Application) {
    app.swap(Drive::default());

    // The dialogs are 416 pixels wide, so 440 pixels from the left edge is on the backdrop.
    app.visit("/")
        .click(&format!("[data-test=file-{PHOTO}] .more"))
        .click("Details")
        .assert_see_in("#details", "File, 4096 KB, in My Drive")
        .click_at("#details", 10, 10)
        .assert_visible("#details")
        .click_at("#details", 440, 10)
        .assert_missing("#details")
        .press(&format!("[data-test=file-{PHOTO}] .share"))
        .click_at("#share", 440, 10)
        .assert_visible("#share")
        .fill("email", "grace@example.com")
        .press("Cancel")
        .assert_missing("#share")
        .await;
}

#[laravel::test]
async fn a_dialog_taller_than_the_window_scrolls_to_its_button(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .click("Details")
        .press("View activity")
        .assert_visible("#activity")
        .assert_focused("#activity-title")
        .assert_script("document.querySelector('#activity').scrollHeight > innerHeight && document.querySelector('#activity').scrollTop === 0", true)
        .assert_see("Ada opened Budget.xlsx 60 days ago")
        // The last line is below the fold of the dialog, where a reader finds it by scrolling.
        .assert_see("Nothing happened to Budget.xlsx before that.")
        .assert_count("#activity-list li", 60)
        .hover("Close activity")
        .assert_script("document.querySelector('#activity').scrollTop > 0", true)
        .press("Close activity")
        .assert_missing("#activity")
        .assert_visible("#details")
        .assert_focused("View activity")
        .await;
}

#[laravel::test]
async fn a_dialog_opens_from_inside_another(app: Application) {
    app.swap(Drive::default());

    // Both dialogs have a Cancel button, and the lower dialog is inert, so its buttons need their dialog's id.
    app.visit("/")
        .press(&format!("[data-test=file-{BUDGET}] .share"))
        .assert_see_in("#link-summary", "The link never expires.")
        .press("Link settings")
        .assert_visible("#link-settings")
        .assert_visible("#share")
        .assert_focused("Link expires")
        .select("Link expires", "In 7 days")
        .press("#link-settings [value=cancel]")
        .assert_missing("#link-settings")
        .assert_see_in("#link-summary", "The link never expires.")
        .assert_focused("Link settings")
        .press("Link settings")
        .assert_selected("expiry", "in 7 days")
        .press("Apply")
        .assert_missing("#link-settings")
        .assert_see_in("#link-summary", "The link expires in 7 days.")
        .fill("email", "grace@example.com")
        .press("#share [value=cancel]")
        .assert_missing("#share")
        .await;
}

#[laravel::test]
async fn a_dialog_that_isnt_modal_leaves_the_page_in_reach(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .assert_dont_see("F2 renames the focused row.")
        .press("Shortcuts")
        .assert_visible("#shortcuts")
        .assert_see("F2 renames the focused row.")
        .assert_script("document.querySelector('#shortcuts').matches(':modal')", false)
        .fill("search", "road")
        .assert_count("#files tbody tr:not([hidden])", 1)
        // Escape closes only a modal dialog.
        .keys("#close-shortcuts", "Escape")
        .assert_visible("#shortcuts")
        .press(&format!("[data-test=file-{ROADMAP}] .share"))
        .press("Cancel")
        .assert_visible("#shortcuts")
        .press("Got it")
        .assert_missing("#shortcuts")
        .await;
}

#[laravel::test]
async fn a_dialog_in_a_shadow_root_opens_over_the_page(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .assert_missing("#storage")
        .assert_dont_see("Photos take the most room")
        .press("9.2 GB of 15 GB used")
        .assert_visible("#storage")
        .assert_see("Photos take the most room: 4 GB of your 9.2 GB.")
        .assert_focused("Close storage")
        .keys("#storage button", "Escape")
        .assert_missing("#storage")
        .assert_focused("#open-storage")
        .press("#open-storage")
        .press("Close storage")
        .assert_dont_see("Photos take the most room")
        .await;
}

#[laravel::test]
async fn choosing_an_option_that_asks_first_opens_its_dialog(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .press(&format!("[data-test=file-{BUDGET}] .share"))
        .select("General access", "Anyone with the link")
        .assert_dialog_opened(LINK_ON)
        .accept_dialog()
        .assert_see_in("#toast", "Anyone with the link can open it.")
        .await;

    assert_eq!(drive.find("Budget.xlsx").map(|file| file.access).as_deref(), Some("anyone"));
}

#[laravel::test]
async fn a_key_chooses_an_option_that_asks_first(app: Application) {
    let drive = app.swap(Drive::default());

    // Typing the option's first letter chooses it as `select` would, and the dialog doesn't fail the step.
    let page = app
        .visit("/")
        .press(&format!("[data-test=file-{BUDGET}] .share"))
        .keys("#share-access", "a")
        .assert_dialog_opened(LINK_ON)
        .dismiss_dialog()
        .assert_selected("General access", "restricted")
        .await;
    assert_eq!(drive.find("Budget.xlsx").map(|file| file.access).as_deref(), Some("restricted"));

    page.keys("#share-access", "a")
        .accept_dialog()
        .assert_see_in("#toast", "Anyone with the link can open it.")
        .assert_selected("General access", "anyone")
        .await;
    assert_eq!(drive.find("Budget.xlsx").map(|file| file.access).as_deref(), Some("anyone"));
}
