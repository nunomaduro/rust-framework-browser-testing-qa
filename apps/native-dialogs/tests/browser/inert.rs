//! Fields that a user can't reach: behind a modal dialog, in a page that a drawer made `inert`, and
//! under an overlay that covers the page.

use crate::support::*;

/// What keeps the search field and the sort out of reach, and the field that has the focus instead.
#[derive(Clone, Copy)]
enum Behind {
    Modal,
    Drawer,
}

/// Try `step` on the search field or the sort while a user can't reach them, and check that it's refused.
async fn a_step_is_refused(app: Application, behind: Behind, step: &str) {
    drive(&app);
    let page = app.visit("/").fill("search", "road").assert_count("#files tbody tr:not([hidden])", 1).await;
    let focused = match behind {
        Behind::Modal => {
            page.press(&share(ROADMAP)).assert_focused("#share-email").await;
            "#share-email"
        }
        Behind::Drawer => {
            page.press("Settings").assert_focused("#display-name").await;
            "#display-name"
        }
    };
    let values = format!("['#search', '#sort', '{focused}'].map((field) => document.querySelector(field).value)");
    let before: Vec<String> = page.script(&values).await;

    let refused = match step {
        "fill" => failure(page.fill("search", "ghost")).await,
        "append" => failure(page.append("search", "map")).await,
        "type_in_slowly" => failure(page.type_in_slowly("search", "map")).await,
        "keys" => failure(page.keys("#search", "m")).await,
        "select" => failure(page.select("sort", "Name")).await,
        _ => unreachable!("`{step}` isn't a step of this test"),
    };

    // The search field, the sort, and the field that has the focus.
    assert_eq!(page.script::<Vec<String>>(&values).await, before, "`{step}` changed a field");
    assert!(refused.is_some(), "`{step}` passed on a field that a user can't reach");
}

cases!(a_step_is_refused {
    #[ignore = "framework bug: `fill` on a field that can't take the focus types into the focused field; see README"]
    fill_is_refused_behind_a_modal: (Behind::Modal, "fill"),
    #[ignore = "framework bug: `append` on a field that can't take the focus types into the focused field; see README"]
    append_is_refused_behind_a_modal: (Behind::Modal, "append"),
    #[ignore = "framework bug: `type_in_slowly` on a field that can't take the focus types into the focused field; see README"]
    type_in_slowly_is_refused_behind_a_modal: (Behind::Modal, "type_in_slowly"),
    #[ignore = "framework bug: `keys` on a field that can't take the focus types into the focused field; see README"]
    keys_are_refused_behind_a_modal: (Behind::Modal, "keys"),
    #[ignore = "framework bug: `select` changes a select that a user can't reach; see README"]
    select_is_refused_behind_a_modal: (Behind::Modal, "select"),
    #[ignore = "framework bug: `fill` on a field that can't take the focus types into the focused field; see README"]
    fill_is_refused_in_an_inert_page: (Behind::Drawer, "fill"),
    #[ignore = "framework bug: `append` on a field that can't take the focus types into the focused field; see README"]
    append_is_refused_in_an_inert_page: (Behind::Drawer, "append"),
    #[ignore = "framework bug: `type_in_slowly` on a field that can't take the focus types into the focused field; see README"]
    type_in_slowly_is_refused_in_an_inert_page: (Behind::Drawer, "type_in_slowly"),
    #[ignore = "framework bug: `keys` on a field that can't take the focus types into the focused field; see README"]
    keys_are_refused_in_an_inert_page: (Behind::Drawer, "keys"),
    #[ignore = "framework bug: `select` changes a select that a user can't reach; see README"]
    select_is_refused_in_an_inert_page: (Behind::Drawer, "select"),
});

#[laravel::test]
#[should_panic(expected = "`press(\"New folder\")` failed: a click would miss the element, and land on `<dialog#share>` instead")]
async fn a_press_behind_a_modal_fails_and_names_the_dialog(app: Application) {
    app.visit("/").press(&share(BUDGET)).press("New folder").await;
}

#[laravel::test]
async fn controls_out_of_reach_still_count_as_enabled_but_never_as_focused(app: Application) {
    drive(&app);

    // `inert` isn't `disabled`: the assertions read the control's own state, not whether a user can reach it.
    let page = app
        .visit("/")
        .click("#search")
        .assert_focused("search")
        .press(&share(BUDGET))
        .assert_focused("#share-email")
        .assert_not_focused("search")
        .assert_enabled("search")
        .assert_enabled("Sort by")
        .assert_button_enabled("New folder")
        .press("Cancel")
        .assert_focused(&share(BUDGET))
        .click("#search")
        .press("Settings")
        .assert_attribute("#main", "inert", "")
        .assert_focused("Display name")
        .assert_not_focused("search")
        .assert_enabled("search")
        .assert_enabled("Sort by")
        .assert_button_enabled("Sync now")
        .press("Done")
        .assert_attribute_missing("#main", "inert")
        .assert_focused("Settings")
        .fill("search", "road")
        .assert_focused("search")
        .press("Settings")
        .await;

    let (message, _) = failure(page.assert_disabled("search")).await.expect("an inert field isn't a disabled one");
    assert_eq!(message, "the browser step `assert_disabled(\"search\")` failed: expected `search` to be disabled, but it's enabled");
}

#[laravel::test]
async fn a_field_under_an_overlay_still_takes_text_and_options(app: Application) {
    drive(&app);
    let covered = "(({ x, y, width, height }) => document.elementFromPoint(x + width / 2, y + height / 2).id)(document.querySelector('#search').getBoundingClientRect())";

    // A click can't reach the field, but the keyboard can, so the steps that type and choose go through.
    app.visit("/")
        .assert_script(covered, "search")
        .press("Upload")
        .assert_visible("#dropzone")
        .assert_script(covered, "dropzone")
        .fill("search", "ro")
        .assert_count("#files tbody tr:not([hidden])", 2)
        .append("search", "ad")
        .assert_count("#files tbody tr:not([hidden])", 1)
        .type_in_slowly("search", "map")
        .keys("#search", [".", "p"])
        .assert_value("search", "roadmap.p")
        .assert_focused("search")
        .fill("search", "")
        .select("sort", "Name")
        .assert_selected("sort", "name")
        .assert_see_in("#files tbody tr:first-child", "Archive")
        .press("Cancel upload")
        .assert_missing("#dropzone")
        .assert_script(covered, "search")
        .await;
}
