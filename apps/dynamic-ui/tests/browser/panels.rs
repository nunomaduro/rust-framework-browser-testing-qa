use crate::support::*;

#[laravel::test]
async fn the_first_tab_starts_selected(app: Application) {
    app.visit("/tabs")
        .await
        .assert_aria_attribute("#tab-overview", "selected", "true")
        .assert_aria_attribute("#tab-specs", "selected", "false")
        .assert_visible("#panel-overview")
        .assert_missing("#panel-specs")
        .assert_missing("#panel-reviews")
        .assert_see("A lightweight widget kit.")
        .assert_dont_see("Weighs 42 grams.")
        .await;
}

/// Clicking a tab shows its panel, hides the others, and records it in the fragment.
async fn selects_tab(app: Application, tab: &str, text: &str) {
    let id = tab.to_lowercase();
    app.visit("/tabs")
        .await
        .click(tab)
        .assert_aria_attribute(&format!("#tab-{id}"), "selected", "true")
        .assert_visible(&format!("#panel-{id}"))
        .assert_see(text)
        .assert_focused(&format!("#tab-{id}"))
        .assert_fragment_is(&id)
        .assert_count("[role=tabpanel]:not([hidden])", 1)
        .await;
}

cases!(selects_tab {
    clicking_overview: ("Overview", "A lightweight widget kit."),
    clicking_specs: ("Specs", "Weighs 42 grams."),
    clicking_reviews: ("Reviews", "Five stars."),
});

/// A fragment in the URL opens that tab on load.
async fn opens_tab_from_fragment(app: Application, fragment: &str, text: &str) {
    app.visit(&format!("/tabs#{fragment}"))
        .await
        .assert_fragment_is(fragment)
        .assert_aria_attribute(&format!("#tab-{fragment}"), "selected", "true")
        .assert_see(text)
        .await;
}

cases!(opens_tab_from_fragment {
    the_specs_fragment_opens_specs: ("specs", "Weighs 42 grams."),
    the_reviews_fragment_opens_reviews: ("reviews", "Five stars."),
});

#[laravel::test]
async fn an_unknown_fragment_keeps_the_first_tab(app: Application) {
    app.visit("/tabs#pricing")
        .await
        .assert_aria_attribute("#tab-overview", "selected", "true")
        .assert_fragment_is("pricing")
        .await;
}

/// Arrow, Home, and End keys move between tabs.
async fn moves_with_keys(app: Application, keys: &[&str], selected: &str) {
    app.visit("/tabs")
        .await
        .keys("#tab-overview", keys)
        .assert_aria_attribute(&format!("#tab-{selected}"), "selected", "true")
        .assert_focused(&format!("#tab-{selected}"))
        .await;
}

cases!(moves_with_keys {
    arrow_right_moves_to_specs: (&["ArrowRight"], "specs"),
    arrow_right_twice_moves_to_reviews: (&["ArrowRight", "ArrowRight"], "reviews"),
    arrow_right_wraps_to_overview: (&["ArrowRight", "ArrowRight", "ArrowRight"], "overview"),
    arrow_left_wraps_to_reviews: (&["ArrowLeft"], "reviews"),
    end_moves_to_the_last_tab: (&["End"], "reviews"),
    home_after_end_moves_to_the_first_tab: (&["End", "Home"], "overview"),
});

#[laravel::test]
async fn loading_more_reviews_appends_items(app: Application) {
    app.visit("/tabs")
        .await
        .click("Reviews")
        .assert_count("#reviews li", 0)
        .press("Load more reviews")
        .assert_count("#reviews li", 3)
        .press("Load more reviews")
        .assert_count("#reviews li", 6)
        .assert_see_in("#reviews", "Review 6")
        .await;
}

#[laravel::test]
async fn a_hidden_panels_button_cannot_be_clicked_until_shown(app: Application) {
    let page = app.visit("/tabs").await.assert_missing("#load-reviews").await;

    page.click("Reviews").press("Load more reviews").assert_see("Review 1").await;
}

#[laravel::test]
async fn the_modal_starts_closed(app: Application) {
    app.visit("/modal")
        .await
        .assert_missing("#dialog")
        .assert_see_in("#result", "No answer yet")
        .assert_dont_see("Are you sure?")
        .await;
}

#[laravel::test]
async fn opening_the_modal_focuses_its_field(app: Application) {
    app.visit("/modal")
        .await
        .press("Delete account")
        .assert_visible("#dialog")
        .assert_see("Are you sure?")
        .assert_focused("#confirm-text")
        .assert_button_disabled("#confirm")
        .await;
}

/// The confirm button enables only when the typed text is exactly `DELETE`.
async fn confirm_button(app: Application, typed: &str, enabled: bool) {
    let page = app.visit("/modal").await.press("Delete account").fill("confirm-text", typed);
    if enabled {
        page.assert_button_enabled("#confirm").await;
    } else {
        page.assert_button_disabled("#confirm").await;
    }
}

cases!(confirm_button {
    typing_delete_enables_confirm: ("DELETE", true),
    typing_lowercase_delete_keeps_it_disabled: ("delete", false),
    typing_part_of_delete_keeps_it_disabled: ("DELE", false),
    typing_delete_with_a_space_keeps_it_disabled: ("DELETE ", false),
});

#[laravel::test]
async fn confirming_closes_the_modal(app: Application) {
    app.visit("/modal")
        .await
        .press("Delete account")
        .type_slowly("confirm-text", "DELETE")
        .click("#confirm")
        .assert_missing("#dialog")
        .assert_see_in("#result", "Account deleted")
        .await;
}

#[laravel::test]
async fn cancelling_closes_the_modal(app: Application) {
    app.visit("/modal")
        .await
        .press("Delete account")
        .press("Keep my account")
        .assert_missing("#dialog")
        .assert_see_in("#result", "Account kept")
        .await;
}

#[laravel::test]
async fn escape_dismisses_the_modal(app: Application) {
    app.visit("/modal")
        .await
        .press("Delete account")
        .keys("#confirm-text", "Escape")
        .assert_missing("#dialog")
        .assert_see_in("#result", "Dismissed with Escape")
        .await;
}

#[laravel::test]
async fn reopening_the_modal_clears_the_field(app: Application) {
    app.visit("/modal")
        .await
        .press("Delete account")
        .fill("confirm-text", "DELETE")
        .press("Keep my account")
        .press("Delete account")
        .assert_value("confirm-text", "")
        .assert_button_disabled("#confirm")
        .await;
}

#[laravel::test]
async fn the_accordion_starts_closed(app: Application) {
    app.visit("/accordion")
        .await
        .assert_see("0 open")
        .assert_count(".answer:not([hidden])", 0)
        .assert_dont_see("Ships in 2 days.")
        .await;
}

/// Opening one question shows its answer.
async fn opens_question(app: Application, question: &str, index: usize, answer: &str) {
    app.visit("/accordion")
        .await
        .press(question)
        .assert_aria_attribute(&format!("#question-{index}"), "expanded", "true")
        .assert_visible(&format!("#answer-{index}"))
        .assert_see(answer)
        .assert_see("1 open")
        .await;
}

cases!(opens_question {
    opening_shipping: ("Shipping", 1, "Ships in 2 days."),
    opening_returns: ("Returns", 2, "Free within 30 days."),
    opening_warranty: ("Warranty", 3, "Two years, parts and labour."),
});

#[laravel::test]
async fn opening_another_question_closes_the_first(app: Application) {
    app.visit("/accordion")
        .await
        .press("Shipping")
        .press("Returns")
        .assert_aria_attribute("#question-1", "expanded", "false")
        .assert_missing("#answer-1")
        .assert_visible("#answer-2")
        .assert_see("1 open")
        .await;
}

#[laravel::test]
async fn pressing_an_open_question_closes_it(app: Application) {
    app.visit("/accordion")
        .await
        .press("Warranty")
        .press("Warranty")
        .assert_missing("#answer-3")
        .assert_see("0 open")
        .await;
}

#[laravel::test]
async fn several_open_when_allowed(app: Application) {
    app.visit("/accordion")
        .await
        .check("multiple")
        .press("Shipping")
        .press("Returns")
        .press("Warranty")
        .assert_see("3 open")
        .assert_count(".answer:not([hidden])", 3)
        .await;
}

#[laravel::test]
async fn native_details_open_on_click(app: Application) {
    app.visit("/accordion")
        .await
        .assert_attribute_missing("#more", "open")
        .click("More details")
        .assert_see("Hidden by the browser until opened.")
        .assert_attribute("#more", "open", "")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: text inside a closed <details> counts as visible; see README"]
async fn a_closed_details_hides_its_content(app: Application) {
    app.visit("/accordion")
        .await
        .assert_dont_see("Hidden by the browser until opened.")
        .assert_missing("#more p")
        .await;
}

/// The page re-renders the element the click is about to press, as React can between two steps.
/// A person would click the new element, and the click never fired, so the step can safely find
/// it again.
#[laravel::test]
#[ignore = "framework bug: a click fails when its element is re-rendered after it's found; see README"]
async fn a_click_survives_a_re_render_of_its_element(app: Application) {
    let page = app.visit("/accordion").await;
    page.script("() => { new MutationObserver((records) => { for (const { target } of records) { if (!target.hasAttribute('data-laravel-browser') || target.dataset.replaced) continue; const fresh = target.cloneNode(true); fresh.removeAttribute('data-laravel-browser'); fresh.dataset.replaced = 'yes'; setTimeout(() => target.replaceWith(fresh), 0); } }).observe(document.body, { subtree: true, attributes: true, attributeFilter: ['data-laravel-browser'] }); }")
        .await;

    page.click("More details").assert_attribute("#more", "open", "").await;
}
