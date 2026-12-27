//! Comments: a plain form that posts and redirects, with errors and old input after a redirect,
//! and with a script, comments added from the server's own markup and deleted at once, coming back
//! where they were when the server refuses.

use crate::support::*;

async fn posts(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .execute("window.marker = 'kept'")
        .assert_see_in("#no-comments", "No comments yet.")
        .fill("author", "Ada")
        .fill("body", "Lovely soup")
        .press("Post comment")
        .assert_count("#comment-list li", 1)
        .assert_see_in("#comment-list li", "Ada: Lovely soup")
        .assert_see_in("#comment-count", "1")
        .assert_missing("#no-comments")
        .assert_see_in("#status", "Thanks for your comment.")
        .assert_value("author", "")
        .assert_value("body", "")
        .assert_script("window.marker ?? 'gone'", if mode == Script { "kept" } else { "gone" })
        .await;

    let comments = kitchen.comments(1);
    assert_eq!((comments[0].author.as_str(), comments[0].body.as_str()), ("Ada", "Lovely soup"));
}

cases!(posts {
    posting_a_comment_adds_it_with_a_script: (Script),
    posting_a_comment_adds_it_without_one: (Plain),
});

/// Post a comment that fails validation, and check the error, that what was typed stays, and that
/// nothing was added.
async fn rejects(app: Application, mode: Mode, author: &str, body: &str, errors: &[(&str, &str)]) {
    let kitchen = app.swap(Kitchen::default());
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    }.await;
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("author", author)
        .fill("body", body)
        .press("Post comment")
        .await;
    for (field, message) in errors {
        page.assert_see_in(&format!("#{field}-error"), message).await;
    }
    for field in ["author", "body"] {
        if !errors.iter().any(|(failed, _)| *failed == field) {
            page.assert_see_nothing_in(&format!("#{field}-error")).await;
        }
    }
    page.assert_value("author", author).assert_value("body", body).assert_count("#comment-list li", 0).await;

    assert!(kitchen.comments(1).is_empty());
}

cases!(rejects {
    a_comment_without_a_name_is_rejected_with_a_script: (Script, "", "Tasty", &[("author", "The author field is required.")]),
    a_comment_without_a_name_is_rejected_without_one: (Plain, "", "Tasty", &[("author", "The author field is required.")]),
    an_empty_comment_is_rejected_with_a_script: (Script, "Ada", "", &[("body", "The body field is required.")]),
    an_empty_comment_is_rejected_without_one: (Plain, "Ada", "", &[("body", "The body field is required.")]),
    a_short_comment_is_rejected_with_a_script: (Script, "Ada", "ok", &[("body", "must be at least 3 characters")]),
    a_short_comment_is_rejected_without_one: (Plain, "Ada", "ok", &[("body", "must be at least 3 characters")]),
    a_long_name_is_rejected_with_a_script: (Script, &"n".repeat(31), "Tasty", &[("author", "greater than 30 characters")]),
    a_long_name_is_rejected_without_one: (Plain, &"n".repeat(31), "Tasty", &[("author", "greater than 30 characters")]),
    a_long_comment_is_rejected_with_a_script: (Script, "Ada", &"b".repeat(501), &[("body", "greater than 500 characters")]),
    a_long_comment_is_rejected_without_one: (Plain, "Ada", &"b".repeat(501), &[("body", "greater than 500 characters")]),
    an_empty_form_gets_both_errors_with_a_script: (Script, "", "", &[("author", "required"), ("body", "required")]),
    an_empty_form_gets_both_errors_without_one: (Plain, "", "", &[("author", "required"), ("body", "required")]),
});

async fn accepts_the_limits(app: Application, mode: Mode) {
    let author = "n".repeat(30);
    let body = "b".repeat(500);
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("author", &author)
        .fill("body", &body)
        .press("Post comment")
        .assert_see_in("#comment-count", "1")
        .assert_see_nothing_in("#author-error")
        .await;
}

cases!(accepts_the_limits {
    a_comment_at_the_limits_is_accepted_with_a_script: (Script),
    a_comment_at_the_limits_is_accepted_without_one: (Plain),
});

async fn errors_clear(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("author", "Ada")
        .press("Post comment")
        .assert_see_in("#body-error", "required")
        .fill("body", "Fixed it")
        .press("Post comment")
        .assert_see_nothing_in("#body-error")
        .assert_see_in("#comment-list", "Ada: Fixed it")
        .await;
}

cases!(errors_clear {
    an_error_clears_once_the_comment_posts_with_a_script: (Script),
    an_error_clears_once_the_comment_posts_without_one: (Plain),
});

async fn markup(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("author", "<i>Mallory</i>")
        .fill("body", "<script>alert(1)</script>")
        .press("Post comment")
        .assert_see_in("#comment-list", "<i>Mallory</i>: <script>alert(1)</script>")
        .assert_not_present("#comment-list i")
        .assert_not_present("#comment-list script")
        .assert_no_javascript_errors()
        .await;
}

cases!(markup {
    markup_in_a_comment_stays_text_with_a_script: (Script),
    markup_in_a_comment_stays_text_without_one: (Plain),
});

async fn trims(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("author", "   Ada   ")
        .fill("body", "  Spaced  ")
        .press("Post comment")
        .assert_see_in("#comment-count", "1")
        .assert_script("document.querySelector('#comment-list .author').textContent", "Ada")
        .await;

    assert_eq!(kitchen.comments(1)[0].body, "Spaced");
}

cases!(trims {
    a_comment_is_trimmed_with_a_script: (Script),
    a_comment_is_trimmed_without_one: (Plain),
});

async fn keeps_the_order(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    }.await;
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" }).await;
    for n in 1..=3 {
        page.fill("author", "Ada")
            .fill("body", &format!("Comment {n}"))
            .press("Post comment")
            .assert_see_in("#comment-count", &n.to_string())
            .await;
    }

    page.assert_see_in("#comment-list li:first-child", "Comment 1")
        .assert_see_in("#comment-list li:last-child", "Comment 3")
        .refresh()
        .assert_count("#comment-list li", 3)
        .assert_see_in("#comment-list li:last-child", "Comment 3")
        .await;
}

cases!(keeps_the_order {
    three_comments_keep_their_order_with_a_script: (Script),
    three_comments_keep_their_order_without_one: (Plain),
});

async fn a_reload_doesnt_post_again(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("author", "Ada")
        .fill("body", "Only once")
        .press("Post comment")
        .assert_see_in("#comment-count", "1")
        .refresh()
        .assert_see_in("#comment-count", "1")
        .await;

    assert_eq!(kitchen.comments(1).len(), 1);
}

cases!(a_reload_doesnt_post_again {
    a_reload_after_posting_posts_nothing_with_a_script: (Script),
    a_reload_after_posting_posts_nothing_without_one: (Plain),
});

async fn a_failing_post(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.fail(true);
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("author", "Ada")
        .fill("body", "Will it stick?")
        .press("Post comment")
        .assert_see_in("#error", BUSY)
        .assert_value("author", "Ada")
        .assert_value("body", "Will it stick?")
        .assert_count("#comment-list li", 0)
        .assert_see_in("#post", "Post comment")
        .await;

    assert!(kitchen.comments(1).is_empty());
}

cases!(a_failing_post {
    a_failing_post_keeps_the_text_with_a_script: (Script),
    a_failing_post_keeps_the_text_without_one: (Plain),
});

#[laravel::test]
async fn posting_shows_that_its_on_the_way(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.slow_down(1000);

    app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .fill("author", "Ada")
        .fill("body", "Patience")
        .press("Post comment")
        .assert_see_in("#post", "Posting…")
        .assert_button_disabled("#post")
        .assert_see_in("#comment-list", "Ada: Patience")
        .assert_see_in("#post", "Post comment")
        .assert_button_enabled("#post")
        .await;
}

#[laravel::test]
async fn a_posted_comment_matches_the_servers_markup(app: Application) {
    let page = app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .fill("author", "Ada")
        .fill("body", "Same either way")
        .press("Post comment")
        .assert_see_in("#comment-count", "1")
        .await;
    let added: String = page.script("document.getElementById('comment-1').outerHTML").await;
    page.refresh().assert_see_in("#comment-count", "1").await;

    assert_eq!(page.script::<String>("document.getElementById('comment-1').outerHTML").await, added);
}

fn seed(kitchen: &Kitchen) {
    for (author, body) in [("Ada", "First!"), ("Grace", "Second thoughts"), ("Linus", "Third time")] {
        kitchen.comment(1, author, body).unwrap();
    }
}

async fn deletes(app: Application, mode: Mode, id: u64, left: &[&str]) {
    let kitchen = app.swap(Kitchen::default());
    seed(&kitchen);
    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    }.await;
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .execute("window.marker = 'kept'")
        .click(&format!("#comment-{id} button"))
        .assert_not_present(&format!("#comment-{id}"))
        .assert_see_in("#comment-count", "2")
        .assert_see_in("#status", "Comment deleted.")
        .await;
    for (index, body) in left.iter().enumerate() {
        page.assert_see_in(&format!("#comment-list li:nth-child({})", index + 1), body).await;
    }
    page.assert_script("window.marker ?? 'gone'", if mode == Script { "kept" } else { "gone" }).await;

    assert_eq!(kitchen.comments(1).len(), 2);
}

cases!(deletes {
    deleting_the_first_comment_with_a_script: (Script, 1, &["Second thoughts", "Third time"]),
    deleting_the_first_comment_without_one: (Plain, 1, &["Second thoughts", "Third time"]),
    deleting_the_middle_comment_with_a_script: (Script, 2, &["First!", "Third time"]),
    deleting_the_middle_comment_without_one: (Plain, 2, &["First!", "Third time"]),
    deleting_the_last_comment_with_a_script: (Script, 3, &["First!", "Second thoughts"]),
    deleting_the_last_comment_without_one: (Plain, 3, &["First!", "Second thoughts"]),
});

async fn deletes_the_only_one(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.comment(1, "Ada", "Lonely").unwrap();

    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .press("Delete")
        .assert_count("#comment-list li", 0)
        .assert_see_in("#no-comments", "No comments yet.")
        .assert_see_in("#comment-count", "0")
        .await;
}

cases!(deletes_the_only_one {
    deleting_the_only_comment_says_there_are_none_with_a_script: (Script),
    deleting_the_only_comment_says_there_are_none_without_one: (Plain),
});

async fn a_failing_delete(app: Application, mode: Mode) {
    let kitchen = app.swap(Kitchen::default());
    seed(&kitchen);
    kitchen.fail(true);

    let page = match mode {
        Script => app.visit("/recipes/1"),
        Plain => app.visit("/recipes/1").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .click("#comment-2 button")
        .assert_see_in("#error", BUSY)
        .assert_count("#comment-list li", 3)
        .assert_see_in("#comment-list li:nth-child(2)", "Second thoughts")
        .assert_see_in("#comment-count", "3")
        .await;

    assert_eq!(kitchen.comments(1).len(), 3);
}

cases!(a_failing_delete {
    a_failing_delete_keeps_the_comment_with_a_script: (Script),
    a_failing_delete_keeps_the_comment_without_one: (Plain),
});

#[laravel::test]
async fn a_refused_delete_puts_the_comment_back_where_it_was(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    seed(&kitchen);
    kitchen.slow_down(1000);
    kitchen.fail(true);

    app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .click("#comment-2 button")
        .assert_not_present("#comment-2")
        .assert_see_in("#comment-count", "2")
        .assert_see_in("#error", BUSY)
        .assert_see_in("#comment-list li:nth-child(2)", "Second thoughts")
        .assert_see_in("#comment-count", "3")
        .await;
}

#[laravel::test]
async fn a_put_back_comment_can_be_deleted_later(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    seed(&kitchen);
    kitchen.fail(true);
    let page = app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .click("#comment-2 button")
        .assert_see_in("#error", BUSY)
        .await;
    kitchen.fail(false);

    page.click("#comment-2 button")
        .assert_not_present("#comment-2")
        .assert_see_in("#status", "Comment deleted.")
        .assert_see_nothing_in("#error")
        .await;
    assert_eq!(kitchen.comments(1).len(), 2);
}

#[laravel::test]
async fn a_comment_posted_with_a_script_can_be_deleted_at_once(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .fill("author", "Ada")
        .fill("body", "Oops, wrong recipe")
        .press("Post comment")
        .assert_see_in("#comment-count", "1")
        .press("Delete")
        .assert_see_in("#status", "Comment deleted.")
        .assert_see_in("#comment-count", "0")
        .await;

    assert!(kitchen.comments(1).is_empty());
}

#[laravel::test]
async fn a_comment_on_another_recipe_cant_be_deleted_from_here(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    let other = kitchen.comment(2, "Ada", "On the curry").unwrap();

    app.visit("/recipes/1")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .assert_script(&format!("send('/recipes/1/comments/{}/delete').then((response) => response.status)", other.id), 404)
        .await;
    assert_eq!(kitchen.comments(2).len(), 1);
}

#[laravel::test]
async fn comments_stay_with_their_recipe(app: Application) {
    let kitchen = app.swap(Kitchen::default());
    kitchen.comment(2, "Ada", "On the curry").unwrap();

    app.visit("/recipes/1")
        .cookie("js", "off")
        .assert_attribute(":is(html)", "data-enhanced", "no")
        .assert_count("#comment-list li", 0)
        .navigate("/recipes/2")
        .assert_see_in("#comment-list", "Ada: On the curry")
        .await;
}

#[laravel::test]
async fn a_whole_visit_with_a_script_logs_nothing(app: Application) {
    app.visit("/")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .type_in_slowly("q", "soup")
        .assert_see_in("#summary", "1 recipe")
        .click("Tomato soup")
        .click("#like")
        .assert_see_in("#status", "You liked Tomato soup.")
        .click("#save")
        .assert_see_in("#status", "Saved to your cookbook.")
        .fill("author", "Ada")
        .fill("body", "Clean console")
        .press("Post comment")
        .assert_see_in("#comment-count", "1")
        .assert_no_console_logs()
        .assert_no_javascript_errors()
        .await;
}
