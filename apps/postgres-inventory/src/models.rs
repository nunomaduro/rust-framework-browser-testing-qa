use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Something in stock. Each edit raises the version, so a form that someone filled in from an older
/// one can't overwrite it.
#[model]
pub struct Item {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub quantity: i32,
    pub version: i32,
    pub edited_by: Option<String>,
}
