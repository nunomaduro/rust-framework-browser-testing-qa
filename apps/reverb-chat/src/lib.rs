//! A chat over real WebSockets: Laravel Echo in the browser, a Reverb server, announcements on a
//! public channel, mentions on a private one, and rooms on presence channels.

use laravel::auth::{Auth, Authenticate, Authenticated};
use laravel::broadcast::{self, Channels, Member};
use laravel::config::broadcasting::ConnectionConfig;
use laravel::event::Event;
use laravel::foundation::ApplicationBuilder;
use laravel::model;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

use crate::models::{Message, User};

pub mod models;
pub mod testing;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_views(|views, config| {
            // The page gets the server's address when it renders, because each test has its own...
            if let Some(ConnectionConfig::Reverb(reverb)) = config.broadcasting.connections.get("reverb") {
                views.share("reverb", json!({ "key": reverb.key, "endpoint": reverb.endpoint }));
            }
        })
        .with_routing(|routing, _| {
            routing.web(routes).channels(channels);
        })
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.middleware(Authenticate).group(|route| {
        route.get("/rooms/{room}", room);
        route.get("/rooms/{room}/messages", messages);
        route.post("/rooms/{room}/messages", send);
    });
}

fn channels(channel: &mut Channels) {
    channel.private("users.{user}", async |Params(id): Params<i64>, user: Authenticated<User>| user.id == id);
    channel.presence("rooms.{room}", member);
}

async fn member(Params(room): Params<String>, user: Authenticated<User>) -> laravel::Result<Option<Member>> {
    if !user.may_join(&room) {
        return Ok(None);
    }

    Ok(Some(Member::new(user.id.to_string(), json!({ "id": user.id, "name": user.name }))?))
}

#[derive(Event)]
#[event(broadcast(public = "announcements"))]
pub struct AnnouncementMade {
    pub text: String,
}

#[derive(Event)]
#[event(broadcast(presence = "rooms.{room}"))]
pub struct MessageSent {
    pub(crate) room: String,
    pub message: Message,
}

#[derive(Event)]
#[event(broadcast(name = "user.mentioned", private = "users.{user_id}"))]
pub struct UserMentioned {
    pub(crate) user_id: i64,
    pub by: String,
    pub room: String,
}

async fn home(auth: Auth<User>) -> laravel::Result<View> {
    Ok(view("home", data! { user => auth.user().await? }))
}

/// The page opens for everyone who's signed in. The channel decides who's in the room.
async fn room(Params(room): Params<String>, user: Authenticated<User>) -> View {
    view("room", data! { room, user => &*user })
}

#[laravel::query]
pub struct After {
    after: i64,
}

/// The room's messages after the last one that the page has, which it asks for each time it joins.
async fn messages(Params(room): Params<String>, user: Authenticated<User>, Query(query): Query<After>) -> laravel::Result<Json<Vec<Message>>> {
    laravel::abort_unless(user.may_join(&room), 403)?;
    let messages = Message::query()
        .filter(Message::room.eq(&room) & Message::id.gt(query.after))
        .order_by(Message::id)
        .get()
        .await?;

    Ok(Json(messages.into_iter().collect()))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewMessage {
    #[validate(required, max_length(280))]
    body: String,
}

async fn send(Params(room): Params<String>, user: Authenticated<User>, Valid(form): Valid<NewMessage>) -> laravel::Result<Json<Message>> {
    laravel::abort_unless(user.may_join(&room), 403)?;
    let message = model::create!(Message { room: &room, author: &user.name, body: form.body }).await?;

    // The message is stored, so a room that Reverb can't tell now reads it when it's back...
    let sent = broadcast::event(MessageSent { room: room.clone(), message: message.clone() }).to_others().await;
    if let Err(error) = sent {
        laravel::report(error);
    }
    for other in User::query().filter(User::id.ne(user.id)).get().await? {
        if message.body.contains(&format!("@{}", other.name)) {
            UserMentioned { user_id: other.id, by: user.name.clone(), room: room.clone() }.dispatch().await?;
        }
    }

    Ok(Json(message))
}
