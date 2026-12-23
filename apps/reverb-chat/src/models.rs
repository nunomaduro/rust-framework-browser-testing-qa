use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

/// A person, who may join the rooms of their team and the lobby.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    #[auth(username)]
    pub name: String,
    pub team: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn may_join(&self, room: &str) -> bool {
        room == "lobby" || room == self.team
    }
}

#[model]
pub struct Message {
    pub id: i64,
    pub room: String,
    pub author: String,
    pub body: String,
}
