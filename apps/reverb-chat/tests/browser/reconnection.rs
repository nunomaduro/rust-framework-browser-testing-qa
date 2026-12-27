//! What a page does when its Reverb server goes away and comes back.

use crate::support::*;

#[laravel::test(app = app)]
async fn a_room_reads_what_it_missed(app: Application) {
    let reverb = app.resolve::<Reverb>().await;
    let (ada, bob) = (user("Ada", "design").await, user("Bob", "design").await);
    let ada = join(&app, &ada, "design").await;
    let bob = join(&app, &bob, "design").await;
    ada.fill("body", "Before").press("Send").await;
    bob.assert_see_in("#messages", "Ada: Before").await;

    reverb.stop();
    ada.assert_data_attribute("#connection", "status", "connecting").await;
    bob.assert_data_attribute("#connection", "status", "connecting").await;
    ada.fill("body", "During").press("Send").assert_see_in("#messages", "Ada: During").await;
    bob.assert_dont_see("During").await;

    // The server starts again on the same port, and remembers nothing.
    let process = launch(reverb.port, &reverb.envs).expect("Reverb should start again on its port");
    *reverb.process.lock().unwrap() = Some(process);
    bob.assert_data_attribute("#connection", "status", "connected")
        .assert_see_in("#messages", "Ada: During")
        .assert_see_in("#online", "Ada, Bob")
        .assert_count("#messages li", 2)
        .await;
    ada.assert_see_in("#online", "Ada, Bob").fill("body", "After").press("Send").await;
    bob.assert_see_in("#messages li:last-child", "Ada: After").assert_count("#messages li", 3).await;
}

/// The browser logs each connection that fails, but none is a JavaScript error.
#[laravel::test(app = app)]
async fn a_page_opened_while_the_server_is_down_connects_later(app: Application) {
    let reverb = app.resolve::<Reverb>().await;
    reverb.stop();
    let guest = app
        .visit("/")
        .assert_see("Announcements")
        .assert_see_nothing_in("#subscribed")
        .assert_no_javascript_errors()
        .await;

    // The server starts again on the same port, and remembers nothing.
    let process = launch(reverb.port, &reverb.envs).expect("Reverb should start again on its port");
    *reverb.process.lock().unwrap() = Some(process);
    guest.assert_see("Listening for announcements.").await;
    announce("We're back").await;
    guest.assert_see_in("#announcements", "We're back").assert_no_javascript_errors().await;
}
