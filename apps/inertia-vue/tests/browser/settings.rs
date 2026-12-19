//! Settings with `v-model` and its modifiers: `.trim`, `.number` on a range, radios, a select,
//! a checkbox array, a boolean checkbox, and `.lazy`.

use crate::support::*;

#[laravel::test]
async fn the_form_starts_from_the_saved_settings(app: Application) {
    app.visit("/settings")
        .await
        .assert_value("name", "Ada")
        .assert_radio_selected("theme", "light")
        .assert_value("font_size", "16")
        .assert_see_in("#font-size-value", "16px")
        .assert_selected("digest", "weekly")
        .assert_checked("[name=topics][value=birds]")
        .assert_not_checked("[name=topics][value=plants]")
        .assert_not_checked("newsletter")
        .assert_not_present("#dirty")
        .await;
}

#[laravel::test]
async fn the_name_is_trimmed_as_its_typed(app: Application) {
    let journal = journal(&app);
    app.visit("/settings")
        .await
        .fill("name", "  Grace  ")
        .assert_see_in("#name-preview", "[Grace]")
        .press("Save settings")
        .assert_see_in("#toast", "Settings saved.")
        .assert_see_in("#saved", "Saved as Grace,")
        .await;
    assert_eq!(journal.state().settings.name, "Grace");
}

async fn names(app: Application, name: &str, error: &str) {
    app.visit("/settings").await.fill("name", name).press("Save settings").assert_see_in("#name-error", error).await;
}

cases!(names {
    an_empty_name_is_rejected: ("", "The name field is required."),
    a_one_letter_name_is_rejected: ("A", "at least 2 characters"),
    a_long_name_is_rejected: (&"n".repeat(31), "greater than 30 characters"),
});

async fn themes(app: Application, theme: &str) {
    let journal = journal(&app);
    app.visit("/settings")
        .await
        .radio("theme", theme)
        .press("Save settings")
        .assert_see_in("#saved", &format!(", {theme},"))
        .assert_radio_selected("theme", theme)
        .await;
    assert_eq!(journal.state().settings.theme, theme);
}

cases!(themes {
    the_light_theme_is_saved: ("light"),
    the_dark_theme_is_saved: ("dark"),
    the_sepia_theme_is_saved: ("sepia"),
});

async fn font_sizes(app: Application, size: &str) {
    let journal = journal(&app);
    app.visit("/settings")
        .await
        .fill("font_size", size)
        .assert_see_in("#font-size-value", &format!("{size}px"))
        .press("Save settings")
        .assert_see_in("#saved", &format!(", {size}px,"))
        .await;
    assert_eq!(journal.state().settings.font_size.to_string(), size);
}

cases!(font_sizes {
    the_smallest_font_size_is_saved: ("12"),
    a_larger_font_size_is_saved: ("20"),
    the_largest_font_size_is_saved: ("24"),
});

async fn digests(app: Application, digest: &str) {
    app.visit("/settings")
        .await
        .select("digest", digest)
        .press("Save settings")
        .assert_see_in("#saved", &format!("px, {digest},"))
        .await;
}

cases!(digests {
    a_daily_digest_is_saved: ("daily"),
    a_weekly_digest_is_saved: ("weekly"),
    no_digest_is_saved: ("never"),
});

async fn topics(app: Application, check: &[&str], uncheck: &[&str], outcome: Result<&str, &str>) {
    let mut page = app.visit("/settings").await;
    for topic in check {
        page = page.check(topic).await;
    }
    for topic in uncheck {
        page = page.uncheck(topic).await;
    }
    let page = page.press("Save settings").await;

    match outcome {
        Ok(saved) => page.assert_see_in("#saved", saved).await,
        Err(error) => page.assert_see_in("#topics-error", error).await,
    };
}

cases!(topics {
    a_second_topic_is_added: (&["Plants"], &[], Ok("birds and plants")),
    the_only_topic_is_removed: (&[], &["Birds"], Ok("no topics")),
    a_topic_is_swapped: (&["Weather"], &["Birds"], Ok("weather,")),
    three_topics_are_too_many: (&["Plants", "Weather"], &[], Err("2")),
});

async fn newsletter(app: Application, on: bool) {
    let journal = journal(&app);
    let page = app.visit("/settings").await;
    let page = if on { page.check("newsletter").await } else { page.check("newsletter").uncheck("newsletter").await };

    page.press("Save settings")
        .assert_see_in("#saved", &format!("newsletter {}", if on { "on" } else { "off" }))
        .await;
    assert_eq!(journal.state().settings.newsletter, on);
}

cases!(newsletter {
    the_newsletter_is_turned_on: (true),
    the_newsletter_stays_off_when_unchecked_again: (false),
});

#[laravel::test]
async fn a_lazy_field_updates_once_it_changes(app: Application) {
    app.visit("/settings")
        .await
        .type_slowly("bio", "Birder")
        .assert_see_nothing_in("#bio-preview")
        .click("#name")
        .assert_see_in("#bio-preview", "Birder")
        .await;
}

#[laravel::test]
async fn a_filled_lazy_field_updates_once_it_loses_focus(app: Application) {
    let page = app.visit("/settings").await.fill("bio", "Filled in").await;

    pause(page, 300)
        .await
        .assert_see_nothing_in("#bio-preview")
        .click("#name")
        .assert_see_in("#bio-preview", "Filled in")
        .await;
}

/// `check` finds the checkbox by its label's text, but the assertions read the label itself,
/// which has no `checked`, so a checked box fails `assert_checked`...
#[laravel::test]
#[ignore = "framework bug: checkbox assertions by label text read the label; see README"]
async fn a_checked_box_found_by_its_label_is_checked(app: Application) {
    app.visit("/settings").await.assert_checked("[name=topics][value=birds]").assert_checked("Birds").await;
}

/// ...and passes `assert_not_checked`, so this assertion should fail and doesn't.
#[laravel::test]
#[ignore = "framework bug: checkbox assertions by label text read the label; see README"]
#[should_panic(expected = "not to be checked")]
async fn a_checked_box_found_by_its_label_fails_assert_not_checked(app: Application) {
    app.visit("/settings").await.assert_checked("[name=topics][value=birds]").assert_not_checked("Birds").await;
}

#[laravel::test]
async fn saving_makes_the_form_clean_again(app: Application) {
    app.visit("/settings")
        .await
        .radio("theme", "dark")
        .assert_see_in("#dirty", "Unsaved changes")
        .press("Save settings")
        .assert_see_in("#toast", "Settings saved.")
        .assert_not_present("#dirty")
        .await;
}

#[laravel::test]
async fn saved_settings_survive_a_reload(app: Application) {
    app.visit("/settings")
        .await
        .fill("name", "Grace")
        .radio("theme", "sepia")
        .select("digest", "daily")
        .check("newsletter")
        .press("Save settings")
        .assert_see_in("#toast", "Settings saved.")
        .refresh()
        .assert_value("name", "Grace")
        .assert_radio_selected("theme", "sepia")
        .assert_selected("digest", "daily")
        .assert_checked("newsletter")
        .assert_see_in("#saved", "Saved as Grace, sepia, 16px, daily, birds, newsletter on")
        .await;
}

#[laravel::test]
async fn a_rejected_save_keeps_every_field(app: Application) {
    app.visit("/settings")
        .await
        .fill("name", "")
        .radio("theme", "dark")
        .check("Plants")
        .press("Save settings")
        .assert_see_in("#name-error", "required")
        .assert_radio_selected("theme", "dark")
        .assert_checked("[name=topics][value=plants]")
        .assert_see_in("#dirty", "Unsaved changes")
        .assert_see_in("#saved", "Saved as Ada, light")
        .await;
}
