use laravel::auth::{Authenticatable, Authorizable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Team {
    pub id: i64,
    pub name: String,
    #[default]
    pub doc_limit: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A team's abilities, such as adding one more document, depend on the team, not its members.
impl Authorizable for Team {}

/// A member of a team. `role` is `viewer`, `editor`, or `admin`.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub team_id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub role: String,
    #[default]
    pub suspended: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn is_editor(&self) -> bool {
        self.role == "editor"
    }
}

/// A document. `status` is `draft` or `published`, and `visibility` is `public` or `team`.
#[model]
pub struct Doc {
    pub id: i64,
    pub team_id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: String,
    #[default]
    pub status: String,
    #[default]
    pub visibility: String,
    #[default]
    pub locked: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Doc {
    pub fn is_draft(&self) -> bool {
        self.status == "draft"
    }

    pub fn is_public(&self) -> bool {
        self.status == "published" && self.visibility == "public"
    }
}
