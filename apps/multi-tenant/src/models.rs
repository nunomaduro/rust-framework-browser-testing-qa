use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

/// A company with its own subdomain, users, and logins.
#[model]
pub struct Tenant {
    pub id: i64,
    pub slug: String,
    pub name: String,
}

/// A person in one tenant. The same email may have another user, with another password, elsewhere.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub tenant_id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
