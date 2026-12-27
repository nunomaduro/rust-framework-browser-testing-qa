//! One person in the chat. The test plays everyone else through the hub, as the server would.

use crate::support::*;

async fn rejects(app: Application, name: &str, error: &str) {
    app.visit("/")
        .fill("name", name)
        .press("Join")
        .assert_path_is("/")
        .assert_see_in("#name-error", error)
        .await;
}

cases!(rejects {
    an_empty_name_is_rejected: ("", "required"),
    a_name_with_a_space_is_rejected: ("Ada Lovelace", "letters"),
    a_name_with_digits_is_rejected: ("Ada2", "letters"),
    a_long_name_is_rejected: (&"a".repeat(21), "greater than 20 characters"),
    a_name_with_a_hyphen_is_rejected: ("Ada-Byron", "letters"),
    a_name_with_punctuation_is_rejected: ("Ada!", "letters"),
    a_name_with_markup_is_rejected: ("<b>", "letters"),
});

async fn accepts(app: Application, name: &str) {
    app.visit("/")
        .fill("name", name)
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#me", name)
        .assert_see_in("#online", name)
        .await;
}

cases!(accepts {
    a_one_letter_name_is_accepted: ("A"),
    a_twenty_letter_name_is_accepted: (&"a".repeat(20)),
    a_capitalised_name_is_accepted: ("ADA"),
    a_lowercase_name_is_accepted: ("grace"),
});

#[laravel::test]
async fn joining_again_changes_your_name(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .navigate("/")
        .fill("name", "Grace")
        .press("Join")
        .assert_see_in("#me", "Grace")
        .assert_data_attribute("#connection", "state", "live")
        .await;
}

#[laravel::test]
async fn joining_goes_live(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#me", "Ada")
        .assert_see_in("#connection", "Live")
        .assert_see_in("#online", "Ada")
        .assert_see_in("#empty", "No messages yet.")
        .assert_missing("#badge")
        .await;
}

#[laravel::test]
async fn the_chat_needs_a_name(app: Application) {
    app.visit("/chat")
        .assert_title("Choose a name")
        .click("Join the chat")
        .assert_path_is("/")
        .await;
}

#[laravel::test]
async fn the_notifications_need_a_name(app: Application) {
    app.visit("/notifications").assert_see("Choose a name first").await;
}

#[laravel::test]
async fn sending_adds_the_message_and_clears_the_input(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", "Hello, team")
        .press("Send")
        .assert_see_in("#messages", "Ada: Hello, team")
        .assert_value("body", "")
        .assert_missing("#empty")
        .await;
}

#[laravel::test]
async fn enter_sends_too(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .type_in_slowly("body", "Typed\n")
        .assert_see_in("#messages", "Ada: Typed")
        .await;
}

async fn send_rejects(app: Application, body: &str, error: &str) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", body)
        .press("Send")
        .assert_see_in("#error", error)
        .assert_value("body", body)
        .assert_count("#messages li", 0)
        .await;
}

cases!(send_rejects {
    an_empty_message_is_rejected: ("", "required"),
    a_blank_message_is_rejected: ("   ", "required"),
    a_long_message_is_rejected: (&"x".repeat(281), "greater than 280 characters"),
});

async fn sends(app: Application, body: &str) {
    let hub = app.swap(Hub::default());
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", body)
        .press("Send")
        .assert_see_in("#messages", body)
        .assert_see_nothing_in("#error")
        .await;

    let messages = hub.messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].author, "Ada");
    assert_eq!(messages[0].body, body);
}

cases!(sends {
    a_short_message_is_sent: ("Hello"),
    an_ampersand_is_sent_as_is: ("R&D update"),
    markup_is_sent_as_text: ("<i>not italic</i>"),
    accents_and_emoji_are_sent: ("Ça va 👍"),
    a_message_of_exactly_280_characters_is_sent: (&"y".repeat(280)),
});

#[laravel::test]
async fn the_server_trims_a_message(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", "   spaced out   ")
        .press("Send")
        .assert_script("document.querySelector('#messages .body').textContent", "spaced out")
        .await;
}

#[laravel::test]
async fn markup_in_a_message_stays_text(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", "<img src=x onerror=alert(1)>")
        .press("Send")
        .assert_see_in("#messages", "<img src=x onerror=alert(1)>")
        .assert_not_present("#messages img")
        .refresh()
        .assert_see_in("#messages", "<img src=x onerror=alert(1)>")
        .assert_not_present("#messages img")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn messages_stay_after_a_reload(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", "First")
        .press("Send")
        .fill("body", "Second")
        .press("Send")
        .assert_count("#messages li", 2)
        .refresh()
        .assert_count("#messages li", 2)
        .assert_see_in("#messages li:last-child", "Second")
        .await;
}

async fn from_the_server(app: Application, author: &str, body: &str) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.post(author, body);

    page.assert_see_in("#messages", &format!("{author}: {body}")).await;
}

cases!(from_the_server {
    a_message_from_grace_arrives_live: ("Grace", "Morning!"),
    a_message_with_unicode_arrives_live: ("Zoë", "Ça marche 👍"),
    a_right_to_left_message_arrives_live: ("Omar", "مرحبا بالجميع"),
    a_long_message_arrives_live: ("Grace", &"word ".repeat(50).trim_end().to_owned()),
    markup_from_the_server_arrives_as_text: ("Mallory", "<b>not bold</b>"),
    a_script_tag_from_the_server_arrives_as_text: ("Mallory", "<script>alert(1)</script>"),
    quotes_arrive_as_is: ("Grace", "He said \"ship it\""),
    an_apostrophe_arrives_as_is: ("Grace", "it's done"),
    an_ampersand_arrives_as_is: ("Grace", "Q&A at three"),
});

#[laravel::test]
async fn messages_arrive_in_order(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    for n in 1..=10 {
        hub.post("Grace", &format!("Message {n}"));
    }

    page.assert_count("#messages li", 10)
        .assert_see_in("#messages li:first-child", "Message 1")
        .assert_see_in("#messages li:last-child", "Message 10")
        .await;
}

#[laravel::test]
async fn messages_sent_before_joining_show_at_once(app: Application) {
    let hub = app.swap(Hub::default());
    hub.post("Grace", "Before you came");

    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#messages", "Grace: Before you came")
        .assert_missing("#empty")
        .await;
}

#[laravel::test]
async fn someone_typing_shows_and_fades(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.typing("Grace");

    page.assert_see_in("#typing", "Grace is typing…")
        .assert_see_nothing_in("#typing")
        .await;
}

async fn typing_from(app: Application, name: &str) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.typing(name);

    page.assert_see_in("#typing", &format!("{name} is typing…")).await;
}

cases!(typing_from {
    grace_typing_shows: ("Grace"),
    bob_typing_shows: ("Bob"),
    someone_with_an_accent_typing_shows: ("Zoë"),
});

#[laravel::test]
async fn the_latest_typist_replaces_the_last(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.typing("Grace");
    page.assert_see_in("#typing", "Grace is typing…").await;
    hub.typing("Bob");

    page.assert_see_in("#typing", "Bob is typing…").assert_dont_see_in("#typing", "Grace").await;
}

#[laravel::test]
async fn a_message_ends_the_typing_note(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.typing("Grace");
    page.assert_see_in("#typing", "Grace is typing…").await;
    hub.post("Grace", "Done typing");

    page.assert_see_nothing_in("#typing").assert_see_in("#messages", "Done typing").await;
}

#[laravel::test]
async fn your_own_typing_shows_nothing(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.typing("Ada");
    // Ada's own message comes later on the same stream and doesn't clear a hint, so one shown for
    // her typing would still be there. The hint clears itself after 1.5 seconds, within the time an
    // assertion retries, so the test reads it once...
    hub.post("Ada", "Sent");
    page.assert_see_in("#messages", "Sent").await;

    assert_eq!(page.text("#typing").await, "");
}

#[laravel::test]
async fn typing_tells_the_others(app: Application) {
    let hub = app.swap(Hub::default());
    let mut events = hub.subscribe();
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .type_in_slowly("body", "Hi")
        .await;

    let typing = loop {
        let event = events.recv().await.expect("an event should arrive");
        if event.kind == "typing" {
            break event;
        }
    };
    assert_eq!(typing.payload["user"], "Ada");
}

#[laravel::test]
async fn someone_else_coming_online_shows(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.join("Grace");

    page.assert_see_in("#online", "Ada, Grace").await;
    hub.leave("Grace");
    page.assert_see_in("#online", "Ada").assert_dont_see_in("#online", "Grace").await;
}

async fn presence(app: Application, others: &[&str], online: &str) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    for name in others {
        hub.join(name);
    }

    page.assert_see_in("#online", online).await;
}

cases!(presence {
    someone_later_in_the_alphabet_comes_after: (&["Zed"], "Ada, Zed"),
    someone_earlier_in_the_alphabet_comes_first: (&["Aaron"], "Aaron, Ada"),
    three_more_people_are_listed_in_order: (&["Zed", "Bob", "Cy"], "Ada, Bob, Cy, Zed"),
});

#[laravel::test]
async fn someone_with_two_pages_stays_online_when_one_closes(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.join("Grace");
    hub.join("Grace");
    hub.leave("Grace");
    hub.typing("Grace");

    page.assert_see_in("#typing", "Grace is typing…").assert_see_in("#online", "Ada, Grace").await;
}

#[laravel::test]
async fn leaving_the_chat_goes_offline(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    assert_eq!(hub.online(), ["Ada"]);
    page.navigate("/").assert_see("Join the chat").await;

    for _ in 0..50 {
        if hub.online().is_empty() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("Ada should go offline, but the hub has {:?}", hub.online());
}

#[laravel::test]
async fn a_reload_keeps_you_online(app: Application) {
    let hub = app.swap(Hub::default());
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .refresh()
        .assert_data_attribute("#connection", "state", "live")
        .assert_see_in("#online", "Ada")
        .await;

    assert_eq!(hub.online(), ["Ada"]);
}

#[laravel::test]
async fn the_page_receives_each_kind_of_event(app: Application) {
    let hub = app.swap(Hub::default());
    let page = app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .await;
    hub.post("Grace", "hi");
    hub.typing("Grace");
    hub.notify("Ada", "ping");
    hub.join("Zed");

    page.assert_script("['message', 'typing', 'notification', 'presence'].every((kind) => window.received.includes(kind))", true)
        .await;
}

#[laravel::test]
async fn the_chat_writes_nothing_to_the_console(app: Application) {
    app.visit("/")
        .fill("name", "Ada")
        .press("Join")
        .assert_path_is("/chat")
        .assert_data_attribute("#connection", "state", "live")
        .fill("body", "quiet")
        .press("Send")
        .assert_see_in("#messages", "quiet")
        .assert_no_console_logs()
        .assert_no_javascript_errors()
        .await;
}
