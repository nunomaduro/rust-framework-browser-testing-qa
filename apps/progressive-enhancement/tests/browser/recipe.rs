//! Likes and bookmarks: plain forms that post and redirect back, and with a script, changes that
//! show at once and roll back when the server fails.

use crate::support::*;

async fn likes(app: Application, mode: Mode, id: u64, title: &str) {
    let kitchen = app.swap(Kitchen::default());
    let page = match mode {
        Script => app.visit(&format!("/recipes/{id}")),
        Plain => app.visit(&format!("/recipes/{id}")).cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .execute("window.marker = 'kept'")
        .click("#like")
        .assert_see_in("#likes", "1")
        .assert_see_in("#status", &format!("You liked {title}."))
        .assert_see_nothing_in("#error")
        .assert_script("window.marker ?? 'gone'", if mode == Script { "kept" } else { "gone" })
        .assert_path_is(&format!("/recipes/{id}"))
        .await;

    assert_eq!(kitchen.recipe(id).unwrap().likes, 1);
}

cases!(likes {
    liking_the_soup_counts_with_a_script: (Script, 1, "Tomato soup"),
    liking_the_soup_counts_without_one: (Plain, 1, "Tomato soup"),
    liking_the_tart_counts_with_a_script: (Script, 3, "Lemon tart"),
    liking_the_tart_counts_without_one: (Plain, 3, "Lemon tart"),
    liking_the_crumble_counts_with_a_script: (Script, 12, "Apple crumble"),
    liking_the_crumble_counts_without_one: (Plain, 12, "Apple crumble"),
});

async fn likes_three_times(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    let page = match mode {
        Script => app.visit("/recipes/2"),
        Plain => app.visit("/recipes/2").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .click("#like")
        .assert_see_in("#likes", "1")
        .click("#like")
        .assert_see_in("#likes", "2")
        .click("#like")
        .assert_see_in("#likes", "3")
        .await;

    assert_eq!(kitchen.recipe(2).unwrap().likes, 3);
}

cases!(likes_three_times {
    three_likes_count_three_with_a_script: (Script),
    three_likes_count_three_without_one: (Plain),
});

async fn likes_show_on_the_list(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .click("#like")
        .assert_see_in("#likes", "1")
        .click("All recipes")
        .assert_see_in("#recipe-1 .likes", "1 likes")
        .assert_see_in("#recipe-2 .likes", "0 likes")
        .await;
}

cases!(likes_show_on_the_list {
    a_like_shows_on_the_list_with_a_script: (Script),
    a_like_shows_on_the_list_without_one: (Plain),
});

async fn a_failing_like(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.fail(true);
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .click("#like")
        .assert_see_in("#error", BUSY)
        .assert_see_in("#likes", "0")
        .assert_see_nothing_in("#status")
        .assert_button_enabled("#like")
        .await;

    assert_eq!(kitchen.recipe(1).unwrap().likes, 0);
}

cases!(a_failing_like {
    a_failing_like_leaves_the_count_with_a_script: (Script),
    a_failing_like_leaves_the_count_without_one: (Plain),
});

async fn recovers(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.fail(true);
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    }.await;
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .click("#like")
        .assert_see_in("#error", BUSY)
        .await;
    kitchen.fail(false);

    page.click("#like")
        .assert_see_in("#likes", "1")
        .assert_see_nothing_in("#error")
        .assert_see_in("#status", "You liked Tomato soup.")
        .await;
}

cases!(recovers {
    a_like_after_a_failure_counts_with_a_script: (Script),
    a_like_after_a_failure_counts_without_one: (Plain),
});

#[laravel::test]
async fn a_like_shows_before_the_server_answers(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.slow_down(1000);

    app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .click("#like")
        .assert_see_in("#likes", "1")
        .assert_attribute("#like", "aria-busy", "true")
        .assert_button_disabled("#like")
        .assert_see_nothing_in("#status")
        .assert_see_in("#status", "You liked Tomato soup.")
        .assert_attribute_missing("#like", "aria-busy")
        .assert_see_in("#likes", "1")
        .await;
}

#[laravel::test]
async fn a_like_the_server_refuses_rolls_back(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.slow_down(1000);
    kitchen.fail(true);

    app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .click("#like")
        .assert_see_in("#likes", "1")
        .assert_see_nothing_in("#error")
        .assert_see_in("#error", BUSY)
        .assert_see_in("#likes", "0")
        .assert_button_enabled("#like")
        .await;
}

#[laravel::test]
async fn without_a_script_a_slow_like_waits_for_the_server(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.slow_down(500);

    app.visit("/recipes/1")
        .cookie("js", "off")
        .assert_attribute(":is(html)", "data-enhanced", "no")
        .click("#like")
        .assert_see_in("#likes", "1")
        .assert_see_in("#status", "You liked Tomato soup.")
        .await;
}

async fn saves(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    let page = match mode {
        Script => app.visit("/recipes/4"),
        Plain => app.visit("/recipes/4").cookie("js", "off"),
    }.await;
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .assert_see_in("#save", "Save")
        .assert_aria_attribute("#save", "pressed", "false")
        .click("#save")
        .assert_see_in("#save", "Saved")
        .assert_aria_attribute("#save", "pressed", "true")
        .assert_see_in("#status", "Saved to your cookbook.")
        .await;
    assert!(kitchen.recipe(4).unwrap().saved);

    page.click("#save")
        .assert_aria_attribute("#save", "pressed", "false")
        .assert_see_in("#status", "Removed from your cookbook.")
        .assert_dont_see_in("#save", "Saved")
        .await;
    assert!(!kitchen.recipe(4).unwrap().saved);
}

cases!(saves {
    saving_toggles_with_a_script: (Script),
    saving_toggles_without_one: (Plain),
});

async fn a_failing_save(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.fail(true);
    let page = match mode {
        Script => app.visit("/recipes/4"),
        Plain => app.visit("/recipes/4").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .click("#save")
        .assert_see_in("#error", BUSY)
        .assert_aria_attribute("#save", "pressed", "false")
        .assert_dont_see_in("#save", "Saved")
        .await;

    assert!(!kitchen.recipe(4).unwrap().saved);
}

cases!(a_failing_save {
    a_failing_save_stays_unsaved_with_a_script: (Script),
    a_failing_save_stays_unsaved_without_one: (Plain),
});

#[laravel::test]
async fn a_save_the_server_refuses_flips_back(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.slow_down(1000);
    kitchen.fail(true);

    app.visit("/recipes/4")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .click("#save")
        .assert_aria_attribute("#save", "pressed", "true")
        .assert_see_in("#save", "Saved")
        .assert_see_in("#error", BUSY)
        .assert_aria_attribute("#save", "pressed", "false")
        .await;
}

async fn saved_shows_on_the_list(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .click("#save")
        .assert_aria_attribute("#save", "pressed", "true")
        .click("All recipes")
        .assert_see_in("#recipe-1 .saved", "Saved")
        .assert_not_present("#recipe-2 .saved")
        .await;
}

cases!(saved_shows_on_the_list {
    a_saved_recipe_is_marked_on_the_list_with_a_script: (Script),
    a_saved_recipe_is_marked_on_the_list_without_one: (Plain),
});

async fn saved_on_arrival(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.toggle_saved(5).unwrap();

    let page = match mode {
        Script => app.visit("/recipes/5"),
        Plain => app.visit("/recipes/5").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .assert_see_in("#save", "Saved")
        .assert_aria_attribute("#save", "pressed", "true")
        .await;
}

cases!(saved_on_arrival {
    a_saved_recipe_opens_saved_with_a_script: (Script),
    a_saved_recipe_opens_saved_without_one: (Plain),
});

#[laravel::test]
async fn a_missing_recipe_is_not_found(app: Application) {
    app.visit("/")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .assert_script("fetch('/recipes/99').then((response) => response.status)", 404)
        .assert_script("send('/recipes/99/like').then((response) => response.status)", 404)
        .assert_script("send('/recipes/99/save').then((response) => response.status)", 404)
        .await;
}

#[laravel::test]
async fn a_script_gets_json_back(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.fail(true);

    app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .assert_script("send('/recipes/1/like').then(async (response) => [response.status, (await response.json()).message])", serde_json::json!([503, BUSY]))
        .await;
}
