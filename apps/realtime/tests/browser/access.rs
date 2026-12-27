//! What a browser without a name gets, and the forgery check on the chat's requests.

use crate::support::*;

/// Send a valid request from the sign-in page and check that it's refused for want of a name.
/// Validation runs before the handler asks for the name, so `body` must pass it.
async fn refuses(app: Application, method: &str, path: &str, body: &str) {
    let body = if body.is_empty() { "undefined".to_owned() } else { format!("JSON.stringify({body})") };
    let request = format!(
        "fetch('{path}', {{ method: '{method}', headers: {{ 'Accept': 'application/json', \
         'Content-Type': 'application/json' }}, body: {body} }}).then((response) => response.status)"
    );

    app.visit("/").assert_script(&request, 401).await;
}

cases!(refuses {
    the_chat_page_refuses_a_browser_without_a_name: ("GET", "/chat", ""),
    the_notifications_page_refuses_a_browser_without_a_name: ("GET", "/notifications", ""),
    the_stream_refuses_a_browser_without_a_name: ("GET", "/stream", ""),
    sending_refuses_a_browser_without_a_name: ("POST", "/messages", "{ body: 'hi' }"),
    typing_refuses_a_browser_without_a_name: ("POST", "/typing", ""),
    marking_all_read_refuses_a_browser_without_a_name: ("POST", "/notifications/read", ""),
    marking_one_read_refuses_a_browser_without_a_name: ("POST", "/notifications/1/read", ""),
});

#[laravel::test]
async fn the_page_and_an_invalid_body_are_checked_before_the_name(app: Application) {
    app.visit("/")
        .assert_script(
            "fetch('/messages', { method: 'POST', headers: { 'Accept': 'application/json' } }).then((response) => response.status)",
            422,
        )
        .await;
}

/// `PreventRequestForgery` accepts a request whose browser says it's same-origin, which a page
/// can't fake, so the chat's own requests need no CSRF token.
#[laravel::test]
async fn a_same_origin_request_needs_no_csrf_token(app: Application) {
    let hub = app.swap(Hub::default());
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_script(
            "fetch('/messages', { method: 'POST', headers: { 'Content-Type': 'application/json', 'Accept': 'application/json' }, \
             body: JSON.stringify({ body: 'no token' }) }).then((response) => response.status)",
            200,
        )
        .assert_see_in("#messages", "Ada: no token")
        .await;

    assert_eq!(hub.messages()[0].body, "no token");
}

#[laravel::test]
async fn the_refusal_page_links_to_the_sign_in(app: Application) {
    app.visit("/notifications")
        .assert_title("Choose a name")
        .assert_see_link("Join the chat")
        .await;
}

#[laravel::test]
async fn the_stream_says_hello_with_who_is_online(app: Application) {
    let hub = app.swap(Hub::default());
    hub.notify("Ada", "Waiting");

    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#online", "Ada")
        .assert_see_in("#badge", "1")
        .assert_script("window.live.readyState", 1)
        .await;
}
