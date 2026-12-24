//! `assert_no_smoke` and the two console assertions. A test can read the console only through an
//! assertion's failure, so the tests that expect one check its message.

use crate::support::*;

/// The site's owner pastes a script into every page, which is where each of these goes wrong.
fn feed_with_snippet(app: &Application, snippet: &str) -> std::sync::Arc<Feed> {
    let feed = feed(app);
    feed.configure(|settings| settings.snippet = snippet.to_owned());

    feed
}

#[laravel::test]
async fn a_feed_that_was_scrolled_liked_and_opened_has_no_smoke(app: Application) {
    let feed = feed(&app);

    let page = app.visit("/").await;
    page.execute("window.scrollTo(0, document.body.scrollHeight)")
        .assert_count(".post", 12)
        .click("@like-24")
        .assert_see_in("@like-24", "1")
        .click("[data-test=post-23] .photo")
        .assert_data_attribute("#lightbox", "state", "ready")
        .press("Close")
        .assert_missing("#lightbox")
        .wait_for_network_idle()
        .assert_no_smoke()
        .await;

    assert!(loaded(&page, "img[src]").await);
    // The browser took the larger photo from each `<picture>`, and gave the logo, an SVG without a
    // size, the default one...
    let chosen: Vec<String> = page
        .script("[document.querySelector('#post-30 img').currentSrc, String(document.querySelector('.brand img').naturalWidth)]")
        .await;
    assert_eq!(chosen, ["http://localhost/photos/dunes-30.svg?w=640", "150"]);
    assert_eq!(feed.likes(24), 1);
}

#[laravel::test]
#[should_panic(expected = "expected no console messages, but found 10:
  - [log] feed ready
  - [warning] slow frame
  - [info] build 42
  - [debug] cache hit
  - [error] tracker blocked
  - [table] [Object, Object]
  - [startGroup] likes
  - [endGroup] console.groupEnd
  - [assert] console.assert
  - [count] default: 1")]
async fn every_console_method_counts_as_a_message(app: Application) {
    feed_with_snippet(
        &app,
        "console.log('feed ready'); console.warn('slow frame'); console.info('build 42'); console.debug('cache hit');
         console.error('tracker blocked'); console.table([{ id: 1 }, { id: 2 }]); console.group('likes'); console.groupEnd();
         console.assert(false);
         console.count();",
    );

    app.visit("/").assert_no_console_logs().await;
}

/// The first message keeps its `%d` and `%s`, with the values after it. In the second, an object and
/// an array show their items, an element its tag, and an error its stack. A long text is whole on its
/// own, and cut in the middle inside an object.
#[laravel::test]
#[should_panic(
    expected = "expected no console messages, but found 2:\n  - [log] Loaded %d photos in %s 6 120ms\n  - [log] liked {id: 7, author: \"ada\", tags: Array(2)} [\"a\", 2, null] html xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx {note: \"yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy…yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy\"} Error: boom\n        at http://localhost/"
)]
async fn console_values_are_shown_as_the_browser_previews_them(app: Application) {
    feed_with_snippet(
        &app,
        "console.log('Loaded %d photos in %s', 6, '120ms');
         console.log('liked', { id: 7, author: 'ada', tags: ['dunes', 'dawn'] }, ['a', 2, null], document.documentElement,
            'x'.repeat(120), { note: 'y'.repeat(120) }, new Error('boom'));",
    );

    app.visit("/").assert_no_smoke().await;
}

/// One error each from a module script, a timer, a promise that nothing catches, an image's
/// `onerror`, and a click handler.
#[laravel::test]
#[should_panic(expected = "expected no JavaScript errors, but found 5:")]
async fn an_error_from_any_part_of_the_page_is_a_javascript_error(app: Application) {
    feed_with_snippet(
        &app,
        "const module = Object.assign(document.createElement('script'), { type: 'module', textContent: `throw new Error('in a module')` });
         document.head.append(module);
         setTimeout(() => { throw new TypeError('in a timer'); }, 0);
         Promise.reject(new RangeError('in a promise'));
         Object.assign(new Image(), { onerror: () => { throw new Error('in onerror'); }, src: '/photos/' });
         addEventListener('click', (event) => { if (event.target.id === 'refresh') throw new Error('in a click'); });",
    );

    app.visit("/").press("Refresh").assert_see("Up to date.").wait_for_network_idle().assert_no_smoke().await;
}

/// What a promise was rejected with is shown like a console value, even when it isn't an error.
#[laravel::test]
#[should_panic(expected = "expected no JavaScript errors, but found 1:\n  - {status: 503, message: \"busy\"}")]
async fn a_rejection_with_an_object_shows_the_object(app: Application) {
    feed_with_snippet(&app, "Promise.reject({ status: 503, message: 'busy' });");

    app.visit("/").wait_for_network_idle().assert_no_javascript_errors().await;
}

/// The browser refuses the answer, since `/trending` allows no other origin.
#[laravel::test]
#[should_panic(expected = "expected no JavaScript errors, but found 1:\n  - TypeError: Failed to fetch")]
async fn a_blocked_cross_origin_request_shows_as_the_rejection_nobody_caught(app: Application) {
    feed_with_snippet(&app, "fetch('http://stats.localhost/trending');");

    app.visit("/").wait_for_network_idle().assert_no_javascript_errors().await;
}

/// The tracker's module is a `404`, so none of it runs. The browser's console says "Failed to load
/// resource", which is all that tells the page apart from a working one.
#[laravel::test]
#[ignore = "framework bug: the console assertions miss the browser's own messages, such as a script that failed to load; see README"]
#[should_panic(expected = "Failed to load resource")]
async fn a_script_that_fails_to_load_is_smoke(app: Application) {
    feed_with_snippet(
        &app,
        "document.head.append(Object.assign(document.createElement('script'), { type: 'module', src: '/js/tracker.js' }));",
    );

    app.visit("/").wait_for_network_idle().assert_no_smoke().await;
}

/// The worker throws when the largest size of the photo is missing, which the lightbox learns only
/// after it showed the smaller one.
#[laravel::test]
#[ignore = "framework bug: the console assertions miss the errors and messages of a worker; see README"]
#[should_panic(expected = "The photo answered 404")]
async fn an_error_in_a_worker_is_a_javascript_error(app: Application) {
    feed(&app);
    let photos = photos(&app);

    let page = app.visit("/").await;
    page.click("[data-test=post-30] .photo").assert_data_attribute("#lightbox", "state", "ready").await;
    photos.break_with("dunes-30.svg", Fault::Missing);
    let before = photos.served("dunes-30.svg");
    page.press("View in HD").wait(1.seconds()).await;
    assert_eq!(photos.served("dunes-30.svg"), before + 1);

    page.assert_no_javascript_errors().await;
}
