//! The requests that move the most bytes: a photo upload, a pasted order list, and a feed that streams.

use laravel::container::Inject;
use laravel::http::{Streamed, UploadedFile};
use laravel::prelude::*;
use laravel::view::View;
use sha2::{Digest, Sha256};

use crate::Orders;

pub fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

pub async fn returns() -> View {
    view("returns", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Return {
    #[validate(required)]
    order: u32,
    #[validate(required, max_kilobytes(8192))]
    photo: UploadedFile,
}

/// Takes a photo of the broken piece, and answers with what arrived so the customer can compare.
pub async fn request_return(Valid(form): Valid<Return>) -> laravel::Result<View> {
    let bytes = form.photo.bytes().await?;

    Ok(view(
        "returned",
        data! { order => form.order, file => form.photo.client_name(), size => bytes.len(), checksum => checksum(&bytes) },
    ))
}

pub async fn wholesale() -> View {
    view("wholesale", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Wholesale {
    #[validate(required)]
    lines: String,
}

/// Quotes a list of `product,quantity` lines that a café or a hotel pastes in.
pub async fn quote(Valid(form): Valid<Wholesale>) -> View {
    let lines = form.lines.lines().filter(|line| !line.trim().is_empty()).count();
    let pieces: u64 = form
        .lines
        .lines()
        .filter_map(|line| line.rsplit(',').next()?.trim().parse::<u64>().ok())
        .sum();

    view(
        "wholesale",
        data! { lines, pieces, size => form.lines.len(), checksum => checksum(form.lines.as_bytes()) },
    )
}

pub const PACKING_STEPS: [&str; 5] = [
    "Picked from the shelf",
    "Checked for chips",
    "Wrapped in paper",
    "Boxed",
    "Handed to the courier",
];

/// One line per packing step, a moment apart, on one response.
pub async fn packing_feed(Params(id): Params<u32>, orders: Inject<Orders>) -> laravel::Result<Streamed> {
    let order = orders.find(id)?;

    Ok(Streamed::channel(async move |sender| {
        for step in PACKING_STEPS {
            laravel::task::sleep(300.milliseconds()).await;
            sender.send(format!("Order {}: {step}\n", order.id)).await?;
        }

        Ok(())
    }))
}
