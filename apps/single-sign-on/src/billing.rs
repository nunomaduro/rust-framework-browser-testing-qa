//! Paying for the Pro plan on Acme Pay's hosted checkout, which tells the application about the
//! payment with a webhook.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::Url;

use crate::{Member, Partners};

/// The price of the Pro plan, in cents.
pub const PRICE: u32 = 2900;

#[derive(Debug, Clone, Serialize)]
pub struct Order {
    pub id: u32,
    pub member: String,
    pub status: &'static str,
}

#[derive(Debug, Default)]
pub struct Orders(Mutex<Vec<Order>>);

impl Orders {
    pub fn all(&self) -> MutexGuard<'_, Vec<Order>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn has_paid(&self, member: &str) -> bool {
        self.all().iter().any(|order| order.member == member && order.status == "paid")
    }

    fn find(&self, id: u32) -> Option<Order> {
        self.all().iter().find(|order| order.id == id).cloned()
    }
}

/// Send the member to Acme Pay, with a signed address to come back to.
pub async fn checkout(
    session: Session,
    partners: Inject<Partners>,
    orders: Inject<Orders>,
) -> laravel::Result<Redirect> {
    let member = session.get::<Member>("member").or_abort(403)?;
    let id = {
        let mut all = orders.all();
        let id = all.len() as u32 + 1;
        all.push(Order { id, member: member.id, status: "pending" });
        id
    };

    let mut url = Url::parse(&format!("{}/checkout/{id}", partners.payments)).ok().or_abort(500)?;
    url.query_pairs_mut()
        .append_pair("amount", &PRICE.to_string())
        .append_pair("description", "Workbench Pro, monthly")
        .append_pair("return_url", &laravel::url::signed_route(returned, id)?)
        .append_pair("cancel_url", &laravel::url::route(cancelled, id)?);

    Ok(Redirect::to(url.as_str()).status(303))
}

/// The page Acme Pay sends the member back to. The payment itself arrives by webhook, so the page
/// waits for it.
pub async fn returned(Params(order): Params<u32>, orders: Inject<Orders>) -> laravel::Result<View> {
    let order = orders.find(order).or_abort(404)?;

    Ok(view("billing-return", data! { order }))
}

pub async fn cancelled(Params(order): Params<u32>, orders: Inject<Orders>) -> laravel::Result<Redirect> {
    let mut all = orders.all();
    let order = all.iter_mut().find(|found| found.id == order).or_abort(404)?;
    if order.status == "pending" {
        order.status = "cancelled";
    }

    Ok(Redirect::to("/dashboard").with("status", "You weren't charged."))
}

pub async fn show(Params(order): Params<u32>, orders: Inject<Orders>) -> laravel::Result<Json<Value>> {
    let order = orders.find(order).or_abort(404)?;

    Ok(Json(json!({ "id": order.id, "status": order.status })))
}

#[laravel::input]
#[validate(anyone)]
pub struct Event {
    #[validate(required)]
    order: u32,
    #[validate(required)]
    event: String,
}

/// Acme Pay signs what it sends with the secret it shares with the application.
pub fn signature(secret: &str, order: u32, event: &str) -> String {
    let digest = Sha256::digest(format!("{secret}.{order}.{event}"));

    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub async fn webhook(
    partners: Inject<Partners>,
    orders: Inject<Orders>,
    input: ValidRequest<Event>,
) -> laravel::Result<Json<Value>> {
    let (event, request) = input.into_parts();
    let signed = request.header("x-acme-signature").or_abort(401)?;
    laravel::abort_unless(signed == signature(&partners.webhook_secret, event.order, &event.event), 401)?;

    let mut all = orders.all();
    let order = all.iter_mut().find(|order| order.id == event.order).or_abort(404)?;
    if event.event == "payment.succeeded" {
        order.status = "paid";
    }

    Ok(Json(json!({ "received": true })))
}
