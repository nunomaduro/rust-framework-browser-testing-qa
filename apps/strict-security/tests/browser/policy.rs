//! What the policy stops, and how a test sees it.

use crate::support::*;

#[laravel::test]
async fn a_script_without_a_nonce_doesnt_run(app: Application) {
    let violations = app.swap(Violations::default());

    app.visit("/careless")
        .assert_see_in("#inline", "Untouched")
        .click("#handler")
        .assert_see_in("#inline", "Untouched")
        .await;

    assert_stopped(&violations, &["script-src-attr", "script-src-elem"]).await;
}

#[laravel::test]
#[should_panic(expected = "requires 'TrustedHTML' assignment")]
async fn markup_from_a_string_is_a_javascript_error(app: Application) {
    app.visit("/careless").press("Write markup").assert_see_nothing_in("#output").assert_no_javascript_errors().await;
}

/// The policy holds for the test's own scripts too, so a test can check it.
#[laravel::test]
async fn a_tests_script_meets_the_policy(app: Application) {
    let violations = app.swap(Violations::default());

    app.visit("/careless")
        .assert_script(
            "(() => { try { document.querySelector('#output').innerHTML = '<b>x</b>'; } catch (error) { return error.name; } })()",
            "TypeError",
        )
        .assert_script("(() => { try { trustedTypes.createPolicy('evil', {}); } catch (error) { return error.name; } })()", "TypeError")
        .assert_see_nothing_in("#output")
        .await;

    let stopped = ["require-trusted-types-for", "script-src-attr", "script-src-elem", "trusted-types"];
    assert_stopped(&violations, &stopped).await;
}
