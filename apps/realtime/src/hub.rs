//! What the people in the chat share: messages, each person's notifications, who's online, and a
//! channel that carries every change to the open pages.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::broadcast;

#[derive(Clone, Debug, Serialize)]
pub struct Message {
    pub id: u64,
    pub author: String,
    pub body: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Notification {
    pub id: u64,
    pub user: String,
    pub text: String,
    pub read: bool,
}

/// A change for the open pages, sent to everyone or, with `to`, to one person.
#[derive(Clone, Debug)]
pub struct Live {
    pub kind: &'static str,
    pub to: Option<String>,
    pub payload: Value,
}

#[derive(Default)]
struct State {
    next_id: u64,
    messages: Vec<Message>,
    notifications: Vec<Notification>,
    /// How many pages each person has open.
    online: BTreeMap<String, usize>,
}

#[derive(Clone)]
pub struct Hub {
    state: Arc<Mutex<State>>,
    live: broadcast::Sender<Live>,
}

impl Default for Hub {
    fn default() -> Self {
        Self {
            state: Arc::default(),
            live: broadcast::channel(256).0,
        }
    }
}

impl Hub {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn publish(&self, kind: &'static str, to: Option<&str>, payload: Value) {
        // Nobody listening is fine...
        let _ = self.live.send(Live {
            kind,
            to: to.map(str::to_owned),
            payload,
        });
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Live> {
        self.live.subscribe()
    }

    pub fn messages(&self) -> Vec<Message> {
        self.state().messages.clone()
    }

    /// Post a message, and notify each person it mentions as `@name`.
    pub fn post(&self, author: &str, body: &str) -> Message {
        let (message, mentioned) = {
            let mut state = self.state();
            state.next_id += 1;
            let message = Message {
                id: state.next_id,
                author: author.to_owned(),
                body: body.to_owned(),
            };
            state.messages.push(message.clone());
            let mut mentioned: Vec<String> = body
                .split_whitespace()
                .filter_map(|word| word.strip_prefix('@'))
                .map(|name| name.trim_end_matches(|c: char| !c.is_alphanumeric()).to_owned())
                .filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case(author))
                .collect();
            mentioned.sort();
            mentioned.dedup();
            (message, mentioned)
        };
        self.publish("message", None, json!(message));
        for name in mentioned {
            self.notify(&name, &format!("{author} mentioned you: {body}"));
        }

        message
    }

    /// Notify one person, as the chat does for a mention and the server does for anything else.
    pub fn notify(&self, user: &str, text: &str) -> Notification {
        let notification = {
            let mut state = self.state();
            state.next_id += 1;
            let notification = Notification {
                id: state.next_id,
                user: user.to_owned(),
                text: text.to_owned(),
                read: false,
            };
            state.notifications.push(notification.clone());
            notification
        };
        let unread = self.unread(user);
        self.publish("notification", Some(user), json!({ "notification": notification, "unread": unread }));

        notification
    }

    pub fn notifications(&self, user: &str) -> Vec<Notification> {
        let mut list: Vec<Notification> = self
            .state()
            .notifications
            .iter()
            .filter(|notification| notification.user == user)
            .cloned()
            .collect();
        list.reverse();
        list
    }

    pub fn unread(&self, user: &str) -> usize {
        self.state()
            .notifications
            .iter()
            .filter(|notification| notification.user == user && !notification.read)
            .count()
    }

    /// Mark one of `user`'s notifications read, or all of them, and tell their other pages.
    pub fn mark_read(&self, user: &str, id: Option<u64>) -> bool {
        let found = {
            let mut state = self.state();
            let mut found = false;
            for notification in state.notifications.iter_mut().filter(|n| n.user == user) {
                if id.is_none_or(|id| id == notification.id) {
                    notification.read = true;
                    found = true;
                }
            }
            found
        };
        if found {
            self.publish("read", Some(user), json!({ "id": id, "unread": self.unread(user) }));
        }
        found
    }

    pub fn typing(&self, user: &str) {
        self.publish("typing", None, json!({ "user": user }));
    }

    pub fn online(&self) -> Vec<String> {
        self.state().online.keys().cloned().collect()
    }

    pub fn join(&self, user: &str) {
        *self.state().online.entry(user.to_owned()).or_default() += 1;
        self.publish("presence", None, json!({ "online": self.online() }));
    }

    pub fn leave(&self, user: &str) {
        {
            let mut state = self.state();
            if let Some(count) = state.online.get_mut(user) {
                *count -= 1;
                if *count == 0 {
                    state.online.remove(user);
                }
            }
        }
        self.publish("presence", None, json!({ "online": self.online() }));
    }
}
