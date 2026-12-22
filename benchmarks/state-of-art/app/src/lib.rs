//! Taskboard: sign in and out, a sign-up wizard, a task list, content a script adds late, an
//! upload, and a redirect chain. The benchmark's scenarios run against it.

use laravel::auth::{self, Auth, Authenticate, Authenticated};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::Password;
use laravel::http::{Next, UploadedFile, middleware};
use laravel::model::{self, create, update};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Task, User};

pub mod models;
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
                web.append(share_user);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

/// Shares the signed-in user, or `none`, with every view as `auth_user`.
#[middleware]
async fn share_user(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::view::share("auth_user", user);

    Ok(next.run(request).await)
}

fn routes(route: &mut Router) {
    route.get("/", || async { view("home", ()) });
    route.get("/login", show_login);
    route.post("/login", login);
    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard);
        route.post("/logout", logout);
    });

    route.get("/signup/account", account_form);
    route.post("/signup/account", save_account);
    route.get("/signup/plan", plan_form);
    route.post("/signup/plan", save_plan);
    route.get("/signup/review", review);
    route.post("/signup/confirm", confirm);

    route.get("/tasks", index);
    route.get("/tasks/create", create_form);
    route.post("/tasks", store);
    route.get("/tasks/{task}/edit", edit);
    route.put("/tasks/{task}", update_task);
    route.delete("/tasks/{task}", destroy);

    route.get("/report", || async { view("report", ()) });
    route.get("/upload", || async { view("upload", ()) });
    route.post("/upload", upload);
    route.get("/fields", || async { view("fields", ()) });

    route.get("/old", || async { Redirect::to("/older") });
    route.get("/older", || async { Redirect::to("/moved") });
    route.get("/moved", || async { Redirect::to("/landing") });
    route.get("/landing", || async { view("landing", ()) });
}

#[auth::page(login)]
async fn show_login() -> View {
    view("login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).await?;

    Ok(Redirect::intended(dashboard, ()))
}

#[auth::page(home)]
async fn dashboard(user: Authenticated<User>) -> laravel::Result<View> {
    let open = Task::query().filter(Task::done.eq(false)).count().await?;

    Ok(view("dashboard", data! { user => &*user, open }))
}

async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/").with("status", "You are signed out."))
}

#[laravel::input]
#[validate(anyone)]
#[derive(Serialize)]
pub struct Account {
    #[validate(required, min_length(2), max_length(50))]
    name: String,
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Serialize)]
pub struct Plan {
    #[validate(required, one_of(["starter", "team", "business"]))]
    plan: String,
    #[validate(required, one_of(["monthly", "yearly"]))]
    billing: String,
    #[validate(required)]
    terms: Option<String>,
}

async fn account_form(session: Session) -> View {
    let saved = session.get::<serde_json::Value>("account");

    view("signup.account", data! { saved })
}

async fn save_account(session: Session, Valid(form): Valid<Account>) -> Redirect {
    session.put("account", &form);

    Redirect::to("/signup/plan")
}

async fn plan_form(session: Session) -> Response {
    if session.get::<serde_json::Value>("account").is_none() {
        return Redirect::to("/signup/account").into_response();
    }
    let saved = session.get::<serde_json::Value>("plan");

    view("signup.plan", data! { saved }).into_response()
}

async fn save_plan(session: Session, Valid(form): Valid<Plan>) -> Redirect {
    session.put("plan", &form);

    Redirect::to("/signup/review")
}

async fn review(session: Session) -> Response {
    let (Some(account), Some(plan)) = (
        session.get::<serde_json::Value>("account"),
        session.get::<serde_json::Value>("plan"),
    ) else {
        return Redirect::to("/signup/account").into_response();
    };
    let monthly = match plan["plan"].as_str() {
        Some("team") => 20,
        Some("business") => 50,
        _ => 5,
    };
    let price = if plan["billing"] == "yearly" {
        format!("{} euros a year", monthly * 10)
    } else {
        format!("{monthly} euros a month")
    };

    view("signup.review", data! { account, plan, price }).into_response()
}

async fn confirm(session: Session) -> Response {
    let Some(account) = session.pull::<serde_json::Value>("account") else {
        return Redirect::to("/signup/account").into_response();
    };
    session.forget("plan");
    let name = account["name"].as_str().unwrap_or_default();

    Redirect::to("/").with("status", format!("Welcome aboard, {name}!")).into_response()
}

async fn index() -> laravel::Result<View> {
    let tasks = Task::query().order_by(Task::title).get().await?;

    Ok(view("tasks.index", data! { tasks }))
}

async fn create_form() -> View {
    view("tasks.form", data! { task => () })
}

async fn edit(task: Task) -> View {
    view("tasks.form", data! { task })
}

#[laravel::input]
#[validate(anyone)]
pub struct TaskForm {
    #[validate(required, min_length(3), max_length(50))]
    title: String,
    #[validate(required, one_of(["low", "normal", "high"]))]
    priority: String,
    #[serde(default)]
    done: bool,
}

async fn store(Valid(form): Valid<TaskForm>) -> laravel::Result<Redirect> {
    let task = create!(Task {
        title: form.title,
        priority: form.priority,
        done: form.done,
    })
    .await?;

    Ok(Redirect::to("/tasks").with("status", format!("Created {}.", task.title)))
}

async fn update_task(mut task: Task, Valid(form): Valid<TaskForm>) -> laravel::Result<Redirect> {
    update!(task {
        title: form.title,
        priority: form.priority,
        done: form.done,
    })
    .await?;

    Ok(Redirect::to("/tasks").with("status", format!("Saved {}.", task.title)))
}

async fn destroy(task: Task) -> laravel::Result<Redirect> {
    let title = task.title.clone();
    task.delete().await?;

    Ok(Redirect::to("/tasks").with("status", format!("Deleted {title}.")))
}

#[laravel::input]
#[validate(anyone)]
pub struct Upload {
    #[validate(required, extensions("txt", "csv"), max_kilobytes(10))]
    document: UploadedFile,
    #[validate(required, max_length(40))]
    caption: String,
}

async fn upload(Valid(form): Valid<Upload>) -> Redirect {
    let status = format!(
        "{}: {} has {} bytes.",
        form.caption,
        form.document.client_name(),
        form.document.size()
    );

    Redirect::to("/upload").with("status", status)
}
