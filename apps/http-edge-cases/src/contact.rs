//! The contact page: links that open other programs, and a form.

use laravel::container::Inject;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;

use crate::{Message, Portal};

pub async fn show(portal: Inject<Portal>) -> View {
    let state = portal.state();

    view(
        "contact",
        data! { acknowledged => state.acknowledged, messages => state.messages.len() },
    )
}

#[laravel::input]
#[validate(anyone)]
pub struct Contact {
    #[validate(required, email)]
    email: String,
    #[validate(required, one_of(["billing", "outage", "other"]))]
    topic: String,
    #[validate(required, max_length(500))]
    message: String,
}

pub async fn send(portal: Inject<Portal>, input: ValidRequest<Contact>) -> Redirect {
    let (form, _) = input.into_parts();
    let reply = format!("Thanks. We'll answer {} within a day.", form.email);
    portal.state().messages.push(Message {
        email: form.email,
        topic: form.topic,
        body: form.message,
    });

    Redirect::to("/contact").with("status", reply)
}
