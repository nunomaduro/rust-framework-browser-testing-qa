//! A task board with an Inertia and React frontend: client-side links, forms that show their
//! validation errors without a reload, flashed toasts, deferred and partially reloaded props,
//! and error pages rendered by a React component.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use serde::Serialize;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Tasks::seeded());
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! { app => "Task board" })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub priority: String,
    pub notes: Option<String>,
    pub done: bool,
}

/// The tasks, kept in memory. Each test's application starts with the same three.
pub struct Tasks(Mutex<Vec<Task>>);

impl Tasks {
    pub fn seeded() -> Self {
        let task = |id, title: &str, priority: &str, done| Task {
            id,
            title: title.to_owned(),
            priority: priority.to_owned(),
            notes: None,
            done,
        };
        Self(Mutex::new(vec![
            task(1, "Write the release notes", "high", false),
            task(2, "Review the pull request", "normal", false),
            task(3, "Water the plants", "low", true),
        ]))
    }

    pub fn all(&self) -> MutexGuard<'_, Vec<Task>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn find(&self, id: usize) -> laravel::Result<Task> {
        self.all().iter().find(|task| task.id == id).cloned().or_abort(404)
    }
}

fn routes(route: &mut Router) {
    route.get("/", home);
    route.inertia("/about", "About");
    route.get("/hard", || async { inertia::location("/about") });
    route.get("/tasks", index);
    route.inertia("/tasks/create", "Tasks/Create");
    route.post("/tasks", store);
    route.get("/tasks/{id}", show);
    route.patch("/tasks/{id}/toggle", toggle);
    route.delete("/tasks/{id}", destroy);
    route.fallback(async || laravel::abort(404));
}

async fn home(tasks: Inject<Tasks>) -> Page {
    let (open, done) = {
        let tasks = tasks.all();
        let done = tasks.iter().filter(|task| task.done).count();
        (tasks.len() - done, done)
    };

    inertia::render(
        "Home",
        props! {
            open,
            done,
            time => laravel::now().to_string(),
        },
    )
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    search: Option<String>,
    #[validate(one_of(["open", "done"]))]
    status: Option<String>,
}

async fn index(tasks: Inject<Tasks>, Query(filters): Query<Filters>) -> Page {
    let search = filters.search.as_deref().unwrap_or_default().to_lowercase();
    let tasks: Vec<Task> = tasks
        .all()
        .iter()
        .filter(|task| task.title.to_lowercase().contains(&search))
        .filter(|task| match filters.status.as_deref() {
            Some("open") => !task.done,
            Some("done") => task.done,
            _ => true,
        })
        .cloned()
        .collect();

    inertia::render("Tasks/Index", props! { tasks, filters })
}

#[laravel::input]
#[validate(anyone)]
pub struct NewTask {
    #[validate(required, min_length(3), max_length(60))]
    title: String,
    #[validate(required, one_of(["low", "normal", "high"]))]
    priority: String,
    #[validate(max_length(200))]
    notes: Option<String>,
}

async fn store(tasks: Inject<Tasks>, Valid(input): Valid<NewTask>) -> laravel::Result<Redirect> {
    let mut all = tasks.all();
    if all.iter().any(|task| task.title.eq_ignore_ascii_case(&input.title)) {
        drop(all);
        laravel::validation::invalid!(title => "You already have a task with this title.");
    }
    let id = all.iter().map(|task| task.id).max().unwrap_or(0) + 1;
    all.push(Task {
        id,
        title: input.title.clone(),
        priority: input.priority,
        notes: input.notes,
        done: false,
    });
    drop(all);
    inertia::flash("toast", format!("Created “{}”.", input.title))?;

    Ok(Redirect::to("/tasks"))
}

async fn show(tasks: Inject<Tasks>, Params(id): Params<usize>) -> laravel::Result<Page> {
    let task = tasks.find(id)?;
    let title = task.title.clone();

    Ok(inertia::render(
        "Tasks/Show",
        props! {
            task,
            // A slow prop, which the page loads after it shows...
            history => inertia::defer(async move || {
                tokio::time::sleep(Duration::from_millis(400)).await;
                Ok::<_, laravel::Error>(vec![format!("Created “{title}”"), "Viewed".to_owned()])
            }),
        },
    ))
}

async fn toggle(tasks: Inject<Tasks>, Params(id): Params<usize>) -> laravel::Result<Redirect> {
    let task = tasks.find(id)?;
    let done = {
        let mut all = tasks.all();
        let stored = all.iter_mut().find(|stored| stored.id == task.id).or_abort(404)?;
        stored.done = !stored.done;
        stored.done
    };
    let verb = if done { "Completed" } else { "Reopened" };
    inertia::flash("toast", format!("{verb} “{}”.", task.title))?;

    Ok(Redirect::back())
}

async fn destroy(tasks: Inject<Tasks>, Params(id): Params<usize>) -> laravel::Result<Redirect> {
    let task = tasks.find(id)?;
    tasks.all().retain(|stored| stored.id != id);
    inertia::flash("toast", format!("Deleted “{}”.", task.title))?;

    Ok(Redirect::to("/tasks"))
}
