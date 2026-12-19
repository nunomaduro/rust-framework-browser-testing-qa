//! Who may do what. Admins may do everything but purge a published document or publish another
//! author's draft, and a suspended account may do nothing at all.

use laravel::auth::{Access, policy};

use crate::models::{Doc, Team, User};

pub struct DocPolicy;

#[policy]
impl DocPolicy {
    fn before(user: &User, ability: &str) -> Option<bool> {
        if user.suspended {
            return Some(false);
        }
        // Admins publish only their own drafts, and purge only drafts...
        if ability == "force_delete" || ability == "publish" {
            return None;
        }

        user.is_admin().then_some(true)
    }

    /// Anyone sees a public, published document. Members of its team see its other published
    /// documents, and only the author sees a draft. Another team's documents don't exist for you.
    pub fn view(user: Option<&User>, doc: &Doc) -> Access {
        if doc.is_public() {
            return Access::allow();
        }
        let Some(user) = user else {
            return Access::deny_as_not_found();
        };
        if user.team_id != doc.team_id {
            return Access::deny_as_not_found();
        }
        if doc.is_draft() && doc.user_id != user.id {
            return Access::deny("Only its author can read a draft.");
        }

        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        if user.is_editor() {
            Access::allow()
        } else {
            Access::deny("Viewers can't write documents.")
        }
    }

    /// The author, or an editor of the team once it's published, unless an admin locked it.
    pub fn update(user: &User, doc: &Doc) -> Access {
        if user.team_id != doc.team_id {
            return Access::deny_as_not_found();
        }
        if doc.locked {
            return Access::deny("This document is locked.");
        }
        if doc.user_id == user.id || (user.is_editor() && !doc.is_draft()) {
            return Access::allow();
        }

        Access::deny("You may only edit your own drafts.")
    }

    pub fn publish(user: &User, doc: &Doc) -> bool {
        doc.is_draft() && doc.user_id == user.id && (user.is_editor() || user.is_admin())
    }

    /// Authors may delete their own drafts.
    pub fn delete(user: &User, doc: &Doc) -> bool {
        doc.is_draft() && doc.user_id == user.id
    }

    /// Only admins lock documents, which `before` allows.
    pub fn lock(_user: &User, _doc: &Doc) -> bool {
        false
    }

    /// Purging skips `before`, so admins may purge only drafts. Purging a published document
    /// conflicts with its readers.
    pub fn force_delete(user: &User, doc: &Doc) -> Access {
        if !user.is_admin() {
            Access::deny("Only admins may purge documents.")
        } else if doc.is_draft() {
            Access::allow()
        } else {
            Access::deny_with_status(409)
        }
    }
}

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    fn before(user: &User) -> Option<bool> {
        user.suspended.then_some(false)
    }

    pub fn view_dashboard(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only admins may open the admin area.")
        }
    }
}

pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    /// A team may hold only `doc_limit` documents.
    pub async fn add_doc(team: &Team) -> laravel::Result<Access> {
        let count = Doc::query().filter(Doc::team_id.eq(team.id)).count().await?;
        if count < team.doc_limit as u64 {
            Ok(Access::allow())
        } else {
            Ok(Access::deny(format!(
                "Your team has reached its limit of {} documents.",
                team.doc_limit
            )))
        }
    }
}
