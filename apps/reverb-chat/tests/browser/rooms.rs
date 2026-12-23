//! Presence channels: who's in a room, what they say, and what they're typing.

use crate::support::*;

#[laravel::test(app = app)]
async fn two_people_talk_in_a_room(app: Application) {
    let (ada, bob) = (user("Ada", "design").await, user("Bob", "design").await);
    let ada = join(&app, &ada, "design").await;
    ada.assert_see_in("#online", "Ada").await;
    let bob = join(&app, &bob, "design").await;
    ada.assert_see_in("#online", "Ada, Bob").await;
    bob.assert_see_in("#online", "Ada, Bob").await;

    ada.fill("body", "Hi Bob").press("Send").assert_see_in("#messages", "Ada: Hi Bob").await;
    bob.assert_see_in("#messages", "Ada: Hi Bob").fill("body", "Hi Ada").press("Send").await;
    ada.assert_see_in("#messages li:last-child", "Bob: Hi Ada").assert_count("#messages li", 2).await;
}

#[laravel::test(app = app)]
async fn a_room_refuses_a_person_of_another_team(app: Application) {
    let (ada, eve) = (user("Ada", "design").await, user("Eve", "sales").await);
    let ada = join(&app, &ada, "design").await;

    app.visit("/rooms/design").acting_as(&eve).assert_see("You can't join this room.").await;

    ada.fill("body", "Just us").press("Send").assert_see_in("#online", "Ada").assert_dont_see("Eve").await;
}

/// A whisper goes from browser to browser, and never back to the one that sent it.
#[laravel::test(app = app)]
async fn typing_shows_to_the_others(app: Application) {
    let (ada, bob) = (user("Ada", "design").await, user("Bob", "design").await);
    let ada = join(&app, &ada, "design").await;
    let bob = join(&app, &bob, "design").await;

    ada.type_in("body", "Hel").await;
    bob.assert_see_in("#typing", "Ada is typing…").await;
    ada.assert_see_nothing_in("#typing").clear("body").await;
    bob.assert_see_nothing_in("#typing").await;

    ada.type_in("body", "Hello").await;
    bob.assert_see_in("#typing", "Ada is typing…").await;
    ada.press("Send").await;
    bob.assert_see_in("#messages", "Ada: Hello").assert_see_nothing_in("#typing").await;
}

/// `to_others` leaves out the tab that sent the message, and no other tab of the same person.
#[laravel::test(app = app)]
async fn a_message_reaches_the_senders_other_tab(app: Application) {
    let ada = user("Ada", "design").await;

    join(&app, &ada, "design")
        .await
        .click("Open in a new tab")
        .assert_data_attribute("#room", "state", "joined")
        .fill("body", "From the second tab")
        .press("Send")
        .assert_count("#messages li", 1)
        .switch_to_tab(0)
        .assert_see_in("#messages", "Ada: From the second tab")
        .assert_count("#messages li", 1)
        .await;
}

#[laravel::test(app = app)]
async fn a_person_leaves_with_their_last_tab(app: Application) {
    let (ada, bob) = (user("Ada", "design").await, user("Bob", "design").await);
    let bob = join(&app, &bob, "design").await;
    let ada = join(&app, &ada, "design").await;
    let ada = ada
        .click("Open in a new tab")
        .assert_data_attribute("#room", "state", "joined")
        .assert_see_in("#online", "Ada, Bob")
        .execute("window.close()")
        .assert_tab_count(1)
        .await;

    // Reverb handles Ada's message after her tab closed, so Bob would know if she had left...
    ada.fill("body", "Still here").press("Send").await;
    bob.assert_see_in("#messages", "Ada: Still here").assert_see_in("#online", "Ada, Bob").await;

    ada.click("Home").assert_see("Listening for announcements.").await;
    bob.assert_dont_see_in("#online", "Ada").assert_see_in("#online", "Bob").await;
}

#[laravel::test(app = app)]
async fn going_back_to_a_room_joins_it_again(app: Application) {
    let (ada, bob) = (user("Ada", "design").await, user("Bob", "design").await);
    let bob = join(&app, &bob, "design").await;
    let ada = join(&app, &ada, "design").await;

    ada.click("Home").assert_see("Listening for announcements.").await;
    bob.assert_dont_see_in("#online", "Ada").fill("body", "Where did you go?").press("Send").await;

    ada.back()
        .assert_data_attribute("#room", "state", "joined")
        .assert_see_in("#messages", "Bob: Where did you go?")
        .assert_see_in("#online", "Ada, Bob")
        .await;
    bob.assert_see_in("#online", "Ada, Bob").await;
}
