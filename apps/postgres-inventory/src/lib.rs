//! A stock list that several people change at once: edits that notice each other, stock that's taken
//! under a lock, moves that happen completely or not at all, and codes that only the database
//! can keep unique.

use std::time::Duration;

use laravel::auth::{Authenticate, Authenticated};
use laravel::db;
use laravel::foundation::ApplicationBuilder;
use laravel::model::{self, create, update};
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Item, User};

pub mod models;
pub mod testing;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/", index);
        route.post("/items", store);
        route.get("/items/{item}/edit", edit);
        route.put("/items/{item}", save);
        route.post("/items/{item}/take", take);
        route.post("/items/{item}/count", count);
        route.post("/items/{item}/move", move_stock);
    });
}

async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let items = Item::query().order_by(Item::sku).get().await?;

    Ok(view("index", data! { items, user => &*user }))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewItem {
    #[validate(required, max_length(20))]
    sku: String,
    #[validate(required, max_length(100))]
    name: String,
    #[validate(min_value(0))]
    quantity: i32,
}

/// The form doesn't check the code first, as when two people add the same one at the same time.
async fn store(Valid(form): Valid<NewItem>) -> laravel::Result<Redirect> {
    let created = create!(Item { sku: &form.sku, name: form.name, quantity: form.quantity, version: 1 }).await;

    match created {
        Ok(item) => Ok(Redirect::to("/").with("status", format!("Added {}.", item.name))),
        Err(error) if db::is_unique_violation(&error) => {
            // The connection still works after the failed insert, inside the test's transaction too...
            let taken = Item::query().filter(Item::sku.eq(&form.sku)).first_or_fail().await?;

            Ok(Redirect::to("/").with("status", format!("{} is the code of {}.", taken.sku, taken.name)))
        }
        Err(error) => Err(error),
    }
}

async fn edit(item: Item) -> View {
    view("edit", data! { item })
}

#[laravel::input]
#[validate(anyone)]
pub struct EditItem {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(min_value(0))]
    quantity: i32,
    version: i32,
}

async fn save(item: Item, user: Authenticated<User>, Valid(form): Valid<EditItem>) -> laravel::Result<Redirect> {
    let saved = update!(Item::query().filter(Item::id.eq(item.id) & Item::version.eq(form.version)) {
        name: form.name,
        quantity: form.quantity,
        edited_by: Some(user.name.clone()),
        version += 1,
    })
    .await?;

    if saved == 0 {
        let by = item.edited_by.unwrap_or_default();

        return Ok(Redirect::back().with("status", format!("{by} changed this item while you were editing it.")));
    }

    Ok(Redirect::to("/").with("status", "Saved."))
}

/// Takes one from the stock. The lock makes the next person wait, and then see what's left.
async fn take(item: Item) -> laravel::Result<Redirect> {
    let left = db::transaction(async |_| {
        let mut item = Item::query().filter(Item::id.eq(item.id)).lock_for_update().first_or_fail().await?;
        // Someone who reads the quantity without the lock now would take the same item...
        tokio::time::sleep(Duration::from_millis(100)).await;
        if item.quantity == 0 {
            return Ok(None);
        }
        let left = item.quantity - 1;
        update!(item { quantity: left }).await?;

        Ok(Some(left))
    })
    .await?;

    let status = left.map_or_else(|| "There are none left.".to_owned(), |left| format!("Taken. {left} left."));

    Ok(Redirect::to("/").with("status", status))
}

/// Counts an item, unless someone else holds it.
async fn count(item: Item) -> laravel::Result<Redirect> {
    let free = Item::query().filter(Item::id.eq(item.id)).lock_for_update().skip_locked().first().await?;
    let status = free.map_or_else(
        || "Someone else is changing this item.".to_owned(),
        |item| format!("There are {} of {}.", item.quantity, item.name),
    );

    Ok(Redirect::to("/").with("status", status))
}

#[laravel::input]
#[validate(anyone)]
pub struct Move {
    #[validate(required)]
    to: String,
    #[validate(min_value(1))]
    amount: i32,
}

/// Moves stock to another code. The target gets it first, so a move that fails has something to undo.
async fn move_stock(item: Item, Valid(form): Valid<Move>) -> laravel::Result<Redirect> {
    let moved = db::transaction(async |_| {
        let mut target = Item::query().filter(Item::sku.eq(&form.to)).lock_for_update().first_or_fail().await?;
        update!(target { quantity += form.amount }).await?;
        let mut source = Item::query().filter(Item::id.eq(item.id)).lock_for_update().first_or_fail().await?;
        laravel::abort_unless(source.quantity >= form.amount, 409)?;
        update!(source { quantity -= form.amount }).await?;

        Ok(())
    })
    .await;

    let status = match moved {
        Ok(()) => format!("Moved {} to {}.", form.amount, form.to),
        Err(error) if error.status() == 409 => "There isn't enough to move.".to_owned(),
        Err(error) => return Err(error),
    };

    Ok(Redirect::to("/").with("status", status))
}
