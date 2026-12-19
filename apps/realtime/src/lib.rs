//! A team chat whose pages update live over server-sent events: messages, mentions that notify,
//! unread badges, notifications marked read on one page and cleared on the others, typing
//! indicators, and who's online.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;
use serde_json::json;

pub use crate::hub::Hub;

pub mod hub;
pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Hub::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { view("login", ()) });
    route.post("/login", login);
    route.get("/chat", chat);
    route.post("/messages", post_message);
    route.post("/typing", typing);
    route.get("/stream", stream);
    route.get("/notifications", notifications);
    route.post("/notifications/read", read_all);
    route.post("/notifications/{id}/read", read_one);
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, alpha, max_length(20))]
    name: String,
}

async fn login(session: Session, Valid(form): Valid<Login>) -> Redirect {
    session.put("name", form.name);

    Redirect::to("/chat")
}

/// The signed-in person's name. Without one, the request is refused with a link to sign in.
fn name(session: &Session) -> laravel::Result<String> {
    session.get::<String>("name").or_abort(401)
}

async fn chat(session: Session, hub: Inject<Hub>) -> laravel::Result<View> {
    let me = name(&session)?;
    let messages = hub.messages();
    let unread = hub.unread(&me);

    Ok(view("chat", data! { me, messages, unread }))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewMessage {
    #[validate(required, max_length(280))]
    body: String,
}

async fn post_message(session: Session, hub: Inject<Hub>, Valid(form): Valid<NewMessage>) -> laravel::Result<Json<hub::Message>> {
    let me = name(&session)?;

    Ok(Json(hub.post(&me, form.body.trim())))
}

async fn typing(session: Session, hub: Inject<Hub>) -> laravel::Result<StatusCode> {
    hub.typing(&name(&session)?);

    Ok(StatusCode::NO_CONTENT)
}

/// One page's live updates: everything for everyone, and what's for the signed-in person. The
/// person is online while a page of theirs listens.
async fn stream(session: Session, hub: Inject<Hub>) -> laravel::Result<EventStream> {
    let me = name(&session)?;
    let hub: Hub = (*hub).clone();
    let mut events = hub.subscribe();

    Ok(EventStream::channel(async move |sender| {
        let _online = Online::join(hub.clone(), me.clone());
        sender
            .send(Event::new("hello", Json(json!({ "online": hub.online(), "unread": hub.unread(&me) }))))
            .await?;
        while let Ok(live) = events.recv().await {
            if live.to.as_deref().is_some_and(|to| to != me) {
                continue;
            }
            sender.send(Event::new(live.kind, Json(live.payload))).await?;
        }
        Ok(())
    }))
}

/// Keeps a person online until their page stops listening.
struct Online {
    hub: Hub,
    name: String,
}

impl Online {
    fn join(hub: Hub, name: String) -> Self {
        hub.join(&name);
        Self { hub, name }
    }
}

impl Drop for Online {
    fn drop(&mut self) {
        self.hub.leave(&self.name);
    }
}

async fn notifications(session: Session, hub: Inject<Hub>) -> laravel::Result<View> {
    let me = name(&session)?;
    let list = hub.notifications(&me);
    let unread = hub.unread(&me);

    Ok(view("notifications", data! { me, list, unread }))
}

#[derive(Serialize)]
struct Unread {
    unread: usize,
}

async fn read_one(session: Session, hub: Inject<Hub>, Params(id): Params<u64>) -> laravel::Result<Json<Unread>> {
    let me = name(&session)?;
    hub.mark_read(&me, Some(id)).then_some(()).or_abort(404)?;

    Ok(Json(Unread { unread: hub.unread(&me) }))
}

async fn read_all(session: Session, hub: Inject<Hub>) -> laravel::Result<Json<Unread>> {
    let me = name(&session)?;
    hub.mark_read(&me, None);

    Ok(Json(Unread { unread: hub.unread(&me) }))
}
