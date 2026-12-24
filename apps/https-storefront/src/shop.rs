//! The catalogue, the cart that the session keeps, the checkout, and what follows an order.

use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::container::Inject;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::account::Customer;
use crate::{Line, Orders, money, signed_in};

pub const COUPON: &str = "WELCOME10";

const GLAZES: [(&str, &str); 5] = [
    ("Red", "#c0392b"),
    ("Blue", "#2456a6"),
    ("Green", "#2e7d4f"),
    ("Amber", "#d98e04"),
    ("Slate", "#56606b"),
];
const SHAPES: [(&str, u32); 8] = [
    ("Mug", 1200),
    ("Teapot", 3400),
    ("Plate", 1800),
    ("Bowl", 1500),
    ("Jug", 2600),
    ("Vase", 4100),
    ("Saucer", 700),
    ("Planter", 2900),
];

#[derive(Debug, Clone, Serialize)]
pub struct Product {
    pub id: u32,
    pub name: String,
    /// In cents.
    pub price: u32,
    pub shown_price: String,
    pub glaze: &'static str,
}

/// Every shape in every glaze, numbered from 1.
pub fn products() -> Vec<Product> {
    let mut products = Vec::new();
    for (shape, base) in SHAPES {
        for (extra, (glaze, colour)) in (0..).zip(GLAZES) {
            let price = base + extra * 50;
            products.push(Product {
                id: products.len() as u32 + 1,
                name: format!("{glaze} {shape}"),
                price,
                shown_price: money(price),
                glaze: colour,
            });
        }
    }

    products
}

fn find(id: u32) -> laravel::Result<Product> {
    products().into_iter().find(|product| product.id == id).or_abort(404)
}

pub async fn catalogue(auth: Auth<Customer>, session: Session) -> laravel::Result<View> {
    Ok(view(
        "catalogue",
        data! {
            products => products(),
            canonical => laravel::url::to("/"),
            in_cart => in_cart(&session),
            customer => signed_in(&auth).await?,
        },
    ))
}

pub async fn product(Params(id): Params<u32>, session: Session) -> laravel::Result<Response> {
    let product = find(id)?;
    let canonical = laravel::url::route(self::product, id)?;
    let page = view("product", data! { product, canonical, in_cart => in_cart(&session) });

    // Only the product pages get this one, so the cart and the checkout never see it...
    Ok(page
        .into_response()
        .with_cookie(laravel::cookie::Cookie::new("last_viewed", id.to_string()).path("/products")))
}

/// A picture of the product, heavy enough that forty of them are real work for a connection.
pub async fn image(Params(file): Params<String>) -> laravel::Result<Response> {
    let product = find(file.strip_suffix(".svg").and_then(|id| id.parse().ok()).or_abort(404)?)?;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="90" viewBox="0 0 120 90"><rect width="120" height="90" fill="{}"/>"#,
        product.glaze
    );
    for speckle in 0..400 {
        let (x, y) = (speckle * 37 % 120, speckle * 53 % 90);
        svg.push_str(&format!(
            r##"<circle cx="{x}" cy="{y}" r="1.5" fill="#fff" fill-opacity="0.{}"/>"##,
            2 + speckle % 6
        ));
    }
    svg.push_str(&format!(
        r##"<text x="6" y="82" font-size="10" fill="#fff">{}</text></svg>"##,
        product.name
    ));

    Ok(Response::new(svg)
        .with_header("content-type", "image/svg+xml")
        .with_header("cache-control", "no-store"))
}

/// How many of a product the warehouse has, which takes it a moment to count.
pub async fn stock(Params(id): Params<u32>) -> laravel::Result<Json<BTreeMap<&'static str, u32>>> {
    let product = find(id)?;
    laravel::task::sleep((20 * i64::from(id % 5)).milliseconds()).await;

    Ok(Json(BTreeMap::from([("product", product.id), ("stock", id * 7 % 23)])))
}

type Cart = BTreeMap<String, u32>;

fn cart_of(session: &Session) -> Cart {
    session.get("cart").unwrap_or_default()
}

fn in_cart(session: &Session) -> u32 {
    cart_of(session).values().sum()
}

fn lines(cart: &Cart) -> Vec<Line> {
    let products = products();

    cart.iter()
        .filter_map(|(id, quantity)| {
            let product = products.iter().find(|product| product.id.to_string() == *id)?;

            Some(Line {
                name: product.name.clone(),
                quantity: *quantity,
                price: product.price,
            })
        })
        .collect()
}

/// The cart's total in cents, with a tenth off when the coupon is in.
fn total(lines: &[Line], has_coupon: bool) -> u32 {
    let total: u32 = lines.iter().map(|line| line.price * line.quantity).sum();

    if has_coupon { total - total / 10 } else { total }
}

#[laravel::input]
#[validate(anyone)]
pub struct Add {
    #[validate(required)]
    product: u32,
    #[validate(required, between(1, 9))]
    quantity: u32,
}

pub async fn add_to_cart(session: Session, Valid(form): Valid<Add>) -> laravel::Result<Redirect> {
    let product = find(form.product)?;
    let mut cart = cart_of(&session);
    *cart.entry(product.id.to_string()).or_default() += form.quantity;
    session.put("cart", cart);

    Ok(Redirect::back().with("status", format!("Added {} to your cart.", product.name)))
}

pub async fn cart(auth: Auth<Customer>, session: Session) -> laravel::Result<View> {
    let lines = lines(&cart_of(&session));
    let has_coupon = session.has("coupon");
    let shown: Vec<_> = lines
        .iter()
        .map(|line| data! { name => &line.name, quantity => line.quantity, amount => money(line.price * line.quantity) })
        .collect();

    Ok(view(
        "cart",
        data! {
            lines => shown,
            total => money(total(&lines, has_coupon)),
            has_coupon,
            coupon => COUPON,
            checkout => laravel::url::route(checkout, ())?,
            in_cart => in_cart(&session),
            customer => signed_in(&auth).await?,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct Coupon {
    #[validate(required)]
    coupon: String,
}

pub async fn apply_coupon(session: Session, Valid(form): Valid<Coupon>) -> Redirect {
    if form.coupon != COUPON {
        return Redirect::back().with("problem", format!("{} isn't a coupon we know.", form.coupon));
    }
    session.put("coupon", COUPON);

    Redirect::back().with("status", "Coupon applied: 10% off.")
}

pub async fn checkout(auth: Auth<Customer>, session: Session) -> laravel::Result<Response> {
    let lines = lines(&cart_of(&session));
    if lines.is_empty() {
        return Ok(Redirect::route(cart, ()).with("problem", "Your cart is empty.").into_response());
    }
    let customer = auth.user().await?;

    Ok(view(
        "checkout",
        data! {
            total => money(total(&lines, session.has("coupon"))),
            items => in_cart(&session),
            name => customer.as_ref().map(|customer| &customer.name),
            email => customer.as_ref().map(|customer| &customer.email),
            in_cart => in_cart(&session),
        },
    )
    .into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct Checkout {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, email)]
    email: String,
}

pub async fn place_order(orders: Inject<Orders>, session: Session, Valid(form): Valid<Checkout>) -> laravel::Result<Redirect> {
    let lines = lines(&cart_of(&session));
    laravel::abort_if(lines.is_empty(), 409)?;
    let total = total(&lines, session.has("coupon"));
    let order = orders.place(form.name, form.email, lines, total);
    session.forget("cart");
    session.forget("coupon");

    Ok(Redirect::route(receipt, order.id).with("status", "Thank you. Your order is in."))
}

pub async fn receipt(Params(id): Params<u32>, orders: Inject<Orders>) -> laravel::Result<View> {
    let order = orders.find(id)?;

    Ok(view(
        "receipt",
        data! {
            receipt => order.receipt(),
            order,
            tracking => laravel::url::signed_route(track, id)?,
            packing => laravel::url::route(packing, id)?,
            canonical => laravel::url::route(receipt, id)?,
        },
    ))
}

/// The page that a link in the order's email opens, for whoever holds the link.
pub async fn track(Params(id): Params<u32>, orders: Inject<Orders>) -> laravel::Result<View> {
    let order = orders.find(id)?;

    Ok(view("track", data! { order, shop => crate::home() }))
}

pub async fn packing(Params(id): Params<u32>, orders: Inject<Orders>) -> laravel::Result<View> {
    let order = orders.find(id)?;

    Ok(view("packing", data! { order }))
}
