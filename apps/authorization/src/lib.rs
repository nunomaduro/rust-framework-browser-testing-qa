//! A team wiki whose policies decide who reads, writes, publishes, locks, and purges each
//! document, and who may open the admin area.

use laravel::auth::{self, Auth, Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::Password;
use laravel::http::{Next, middleware};
use laravel::model::{self, create, update};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Doc, Team, User};
use crate::policies::{AdminPolicy, DocPolicy, TeamPolicy};

pub mod models;
pub mod policies;
pub mod testing;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_abilities);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

/// Shares the signed-in user and the abilities the navigation needs with every view.
#[middleware]
async fn share_abilities(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::view::share("can_write", request.can(DocPolicy::create, ()).await?);
    laravel::view::share("can_admin", request.can(AdminPolicy::view_dashboard, ()).await?);
    laravel::view::share("auth_user", user);

    Ok(next.run(request).await)
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/docs", index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", show_login);
        route.post("/login", login);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/docs/create", create_doc);
        route.post("/docs", store_doc);
        route.get("/docs/{doc}/edit", edit_doc);
        route.put("/docs/{doc}", update_doc);
        route.post("/docs/{doc}/publish", publish_doc);
        route.post("/docs/{doc}/publish.json", publish_json);
        route.post("/docs/{doc}/lock", lock_doc);
        route.delete("/docs/{doc}", destroy_doc);
        route.delete("/docs/{doc}/purge", purge_doc);
        route.get("/admin", admin);
        route.get("/admin/users", admin_users);
        route.put("/admin/users/{user}", update_user);
        route.post("/logout", logout);
    });

    route.get("/docs/{doc}", show_doc);
}

async fn home(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;

    Ok(view("home", data! { user }))
}

#[auth::page(login)]
async fn show_login() -> View {
    view("login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).await?;

    Ok(Redirect::intended(index, ()).with("status", "You're signed in."))
}

async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/docs").with("status", "You're signed out."))
}

/// What the signed-in user may do with one document.
#[derive(Serialize)]
struct Abilities {
    update: bool,
    publish: bool,
    delete: bool,
    lock: bool,
    purge: bool,
}

async fn abilities(auth: &Auth<User>, doc: &Doc) -> laravel::Result<Abilities> {
    Ok(Abilities {
        update: auth.can(DocPolicy::update, doc).await?,
        publish: auth.can(DocPolicy::publish, doc).await?,
        delete: auth.can(DocPolicy::delete, doc).await?,
        lock: auth.can(DocPolicy::lock, doc).await?,
        purge: auth.can(DocPolicy::force_delete, doc).await?,
    })
}

#[derive(Serialize)]
struct Row {
    doc: Doc,
    author: String,
    can: Abilities,
}

/// The documents the user may read, each with the buttons for what they may do with it.
#[auth::page(home)]
async fn index(auth: Auth<User>) -> laravel::Result<View> {
    let users = User::query().get().await?;
    let mut rows = Vec::new();
    for doc in Doc::query().order_by(Doc::id).get().await? {
        if !auth.can(DocPolicy::view, &doc).await? {
            continue;
        }
        let author = users
            .iter()
            .find(|user| user.id == doc.user_id)
            .map(|user| user.name.clone())
            .unwrap_or_default();
        let can = abilities(&auth, &doc).await?;
        rows.push(Row { doc, author, can });
    }

    Ok(view("docs.index", data! { rows }))
}

async fn show_doc(auth: Auth<User>, doc: Doc) -> laravel::Result<View> {
    auth.authorize(DocPolicy::view, &doc).await?;
    let can = abilities(&auth, &doc).await?;
    let author = User::find_or_fail(doc.user_id).await?.name;

    Ok(view("docs.show", data! { doc, can, author }))
}

async fn create_doc(user: Authenticated<User>) -> laravel::Result<View> {
    user.authorize(DocPolicy::create, ()).await?;
    let team = Team::find_or_fail(user.team_id).await?;
    team.authorize(TeamPolicy::add_doc, ()).await?;

    Ok(view("docs.form", data! { doc => None::<Doc> }))
}

#[laravel::input]
#[validate(authorize(DocPolicy::create))]
pub struct NewDoc {
    #[validate(required, min_length(3), max_length(80))]
    title: String,
    #[validate(required, max_length(2000))]
    body: String,
    #[validate(required, one_of(["team", "public"]))]
    visibility: String,
}

async fn store_doc(Authenticated(user): Authenticated<User>, Valid(form): Valid<NewDoc>) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(user.team_id).await?;
    team.authorize(TeamPolicy::add_doc, ()).await?;
    let doc = create!(Doc {
        team_id: user.team_id,
        user_id: user.id,
        title: &form.title,
        body: &form.body,
        visibility: &form.visibility,
    })
    .await?;

    Ok(Redirect::to(format!("/docs/{}", doc.id)).with("status", "Draft saved."))
}

async fn edit_doc(user: Authenticated<User>, doc: Doc) -> laravel::Result<View> {
    user.authorize(DocPolicy::update, &doc).await?;

    Ok(view("docs.form", data! { doc => Some(doc) }))
}

#[laravel::input]
#[validate(authorize(DocPolicy::update, route))]
pub struct UpdateDoc {
    #[validate(required, min_length(3), max_length(80))]
    title: String,
    #[validate(required, max_length(2000))]
    body: String,
    #[validate(required, one_of(["team", "public"]))]
    visibility: String,
}

async fn update_doc(mut doc: Doc, Valid(form): Valid<UpdateDoc>) -> laravel::Result<Redirect> {
    update!(doc {
        title: &form.title,
        body: &form.body,
        visibility: &form.visibility,
    })
    .await?;

    Ok(Redirect::to(format!("/docs/{}", doc.id)).with("status", "Document saved."))
}

async fn publish_doc(user: Authenticated<User>, mut doc: Doc) -> laravel::Result<Redirect> {
    user.authorize(DocPolicy::publish, &doc).await?;
    update!(doc { status: "published" }).await?;

    Ok(Redirect::back().with("status", format!("Published “{}”.", doc.title)))
}

#[derive(Serialize)]
struct Published {
    message: String,
}

/// Publishes from a script, which reads a refusal from the JSON error.
async fn publish_json(user: Authenticated<User>, mut doc: Doc) -> laravel::Result<Json<Published>> {
    user.authorize(DocPolicy::publish, &doc).await?;
    update!(doc { status: "published" }).await?;

    Ok(Json(Published {
        message: format!("Published “{}”.", doc.title),
    }))
}

async fn lock_doc(user: Authenticated<User>, mut doc: Doc) -> laravel::Result<Redirect> {
    user.authorize(DocPolicy::lock, &doc).await?;
    let locked = !doc.locked;
    update!(doc { locked: locked }).await?;
    let message = if locked { "Document locked." } else { "Document unlocked." };

    Ok(Redirect::back().with("status", message))
}

async fn destroy_doc(user: Authenticated<User>, doc: Doc) -> laravel::Result<Redirect> {
    user.authorize(DocPolicy::delete, &doc).await?;
    let title = doc.title.clone();
    doc.delete().await?;

    Ok(Redirect::to("/docs").with("status", format!("Deleted “{title}”.")))
}

async fn purge_doc(user: Authenticated<User>, doc: Doc) -> laravel::Result<Redirect> {
    user.authorize(DocPolicy::force_delete, &doc).await?;
    let title = doc.title.clone();
    doc.delete().await?;

    Ok(Redirect::to("/docs").with("status", format!("Purged “{title}”.")))
}

#[derive(Serialize)]
struct Counts {
    users: u64,
    docs: u64,
    drafts: u64,
    locked: u64,
}

async fn admin(user: Authenticated<User>) -> laravel::Result<View> {
    user.authorize(AdminPolicy::view_dashboard, ()).await?;
    let counts = Counts {
        users: User::query().count().await?,
        docs: Doc::query().count().await?,
        drafts: Doc::query().filter(Doc::status.eq("draft")).count().await?,
        locked: Doc::query().filter(Doc::locked.eq(true)).count().await?,
    };

    Ok(view("admin.dashboard", data! { counts }))
}

async fn admin_users(user: Authenticated<User>) -> laravel::Result<View> {
    user.authorize(AdminPolicy::view_dashboard, ()).await?;
    let users = User::query().order_by(User::id).get().await?;

    Ok(view("admin.users", data! { users, me => user.id }))
}

#[laravel::input]
#[validate(authorize(AdminPolicy::view_dashboard))]
pub struct UpdateUser {
    #[validate(required, one_of(["viewer", "editor", "admin"]))]
    role: String,
    #[serde(default)]
    suspended: bool,
}

async fn update_user(
    Authenticated(admin): Authenticated<User>,
    mut member: User,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    if member.id == admin.id {
        laravel::validation::invalid!(role => "You can't change your own account.");
    }
    update!(member {
        role: &form.role,
        suspended: form.suspended,
    })
    .await?;

    Ok(Redirect::to("/admin/users").with("status", format!("Saved {}.", member.name)))
}
