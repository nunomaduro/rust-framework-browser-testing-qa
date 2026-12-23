//! A private channel for each person, which the application authorizes.

use crate::support::*;

#[laravel::test(app = app)]
async fn a_mention_reaches_only_the_person_mentioned(app: Application) {
    let (ada, bob, cleo) = (user("Ada", "design").await, user("Bob", "sales").await, user("Cleo", "sales").await);
    let ada = join(&app, &ada, "lobby").await;
    let bob = join(&app, &bob, "sales").await;
    let cleo = join(&app, &cleo, "sales").await;

    ada.fill("body", "Hello @Bob").press("Send").assert_see_in("#messages", "Ada: Hello @Bob").await;
    bob.assert_see_in("#mentions", "Ada mentioned you in lobby").assert_see_nothing_in("#messages").await;

    // Cleo's own mention arrives after Bob's, so by then she would have seen his...
    ada.fill("body", "And @Cleo").press("Send").await;
    cleo.assert_see_in("#mentions", "Ada mentioned you in lobby").assert_count("#mentions li", 1).await;
}

const LISTEN: &str = "new Promise((resolve) => echo.private('users.1')
    .subscribed(() => resolve(200))
    .error((error) => resolve(error.status)))";

#[laravel::test(app = app)]
async fn a_guest_cant_listen_to_a_persons_channel(app: Application) {
    user("Ada", "design").await;

    app.visit("/").assert_script(LISTEN, 403).await;
}

#[laravel::test(app = app)]
async fn another_person_cant_listen_to_it_either(app: Application) {
    let ada = user("Ada", "design").await;
    let bob = user("Bob", "design").await;
    assert_eq!(ada.id, 1);

    app.visit("/").acting_as(&bob).assert_script(LISTEN, 403).await;
}
