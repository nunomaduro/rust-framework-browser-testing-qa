//! A field journal with an Inertia and Vue frontend: a persistent layout whose state outlives
//! visits, scroll restoration for the window and a scroll region, entries merged in by "Load more",
//! stats loaded when they scroll into view, a polled page, and a `useForm` upload with progress.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use serde::Serialize;

pub mod testing;

pub const PER_PAGE: usize = 10;
pub const ENTRIES: usize = 45;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Journal::default());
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
        Ok(props! { app => "Field notes" })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Attachment {
    pub name: String,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub id: usize,
    pub title: String,
    pub body: String,
    pub mood: String,
    pub tags: Vec<String>,
    pub rating: u8,
    pub attachment: Option<Attachment>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Settings {
    pub name: String,
    pub theme: String,
    pub font_size: u8,
    pub digest: String,
    pub topics: Vec<String>,
    pub newsletter: bool,
    pub bio: String,
}

pub struct State {
    pub entries: Vec<Entry>,
    pub starred: Vec<usize>,
    pub settings: Settings,
    /// What the live page shows.
    pub visitors: u64,
    /// How many times the live page has asked for it.
    pub polls: u64,
    /// How long saving an entry takes, so its upload's progress shows.
    pub save_delay: u64,
}

/// The journal, kept in memory. Each test's application starts with the same entries.
pub struct Journal(Mutex<State>);

impl Default for Journal {
    fn default() -> Self {
        let entries = (1..=ENTRIES)
            .map(|id| Entry {
                id,
                title: format!("Entry {id}"),
                body: format!("Notes for day {id}."),
                mood: "calm".to_owned(),
                tags: Vec::new(),
                rating: 3,
                attachment: None,
            })
            .collect();
        let settings = Settings {
            name: "Ada".to_owned(),
            theme: "light".to_owned(),
            font_size: 16,
            digest: "weekly".to_owned(),
            topics: vec!["birds".to_owned()],
            newsletter: false,
            bio: String::new(),
        };
        Self(Mutex::new(State { entries, starred: Vec::new(), settings, visitors: 0, polls: 0, save_delay: 0 }))
    }
}

impl Journal {
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn routes(route: &mut Router) {
    route.get("/", index);
    route.inertia("/entries/create", "Entries/Create");
    route.post("/entries", store);
    route.get("/entries/{id}", show);
    route.post("/entries/{id}/star", star);
    route.get("/settings", settings);
    route.put("/settings", update_settings);
    route.get("/live", live);
}

#[derive(Serialize)]
struct Stats {
    starred: usize,
    total: usize,
}

#[laravel::query]
pub struct Paging {
    page: Option<usize>,
}

async fn index(journal: Inject<Journal>, Query(paging): Query<Paging>) -> Page {
    let page = paging.page.unwrap_or(1).max(1);
    let (entries, total, starred) = {
        let state = journal.state();
        let entries: Vec<Entry> = state.entries.iter().skip((page - 1) * PER_PAGE).take(PER_PAGE).cloned().collect();
        (entries, state.entries.len(), state.starred.clone())
    };
    let has_more = page * PER_PAGE < total;
    let stats = {
        let starred = starred.len();
        inertia::optional(async move || Stats { starred, total })
    };

    inertia::render(
        "Entries/Index",
        props! {
            entries => inertia::merge(entries),
            page,
            has_more,
            total,
            starred,
            stats => stats,
        },
    )
}

async fn show(journal: Inject<Journal>, Params(id): Params<usize>) -> laravel::Result<Page> {
    let (entry, count) = {
        let state = journal.state();
        (state.entries.iter().find(|entry| entry.id == id).cloned().or_abort(404)?, state.entries.len())
    };
    let previous = (id > 1).then_some(id - 1);
    let next = (id < count).then_some(id + 1);

    Ok(inertia::render("Entries/Show", props! { entry, previous, next }))
}

async fn star(journal: Inject<Journal>, Params(id): Params<usize>) -> laravel::Result<Redirect> {
    {
        let mut state = journal.state();
        state.entries.iter().any(|entry| entry.id == id).then_some(()).or_abort(404)?;
        if let Some(index) = state.starred.iter().position(|starred| *starred == id) {
            state.starred.remove(index);
        } else {
            state.starred.push(id);
        }
    }

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(anyone)]
pub struct NewEntry {
    #[validate(required, min_length(3), max_length(60))]
    title: String,
    #[validate(max_length(500))]
    body: Option<String>,
    #[validate(required, one_of(["calm", "happy", "tired", "curious"]))]
    mood: String,
    #[serde(default)]
    #[validate(distinct, each(one_of(["morning", "outdoors", "people"])))]
    tags: Vec<String>,
    #[validate(required, between(1, 5))]
    rating: u8,
    #[validate(extensions("txt", "csv", "md"), max_kilobytes(64))]
    attachment: Option<UploadedFile>,
}

async fn store(journal: Inject<Journal>, Valid(input): Valid<NewEntry>) -> laravel::Result<Redirect> {
    let delay = journal.state().save_delay;
    if delay > 0 {
        tokio::time::sleep(Duration::from_millis(delay)).await;
    }
    let attachment = input.attachment.map(|file| Attachment { name: file.client_name().to_owned(), size: file.size() });
    let id = {
        let mut state = journal.state();
        let id = state.entries.len() + 1;
        state.entries.push(Entry {
            id,
            title: input.title.clone(),
            body: input.body.unwrap_or_default(),
            mood: input.mood,
            tags: input.tags,
            rating: input.rating,
            attachment,
        });
        id
    };
    inertia::flash("toast", format!("Saved “{}”.", input.title))?;

    Ok(Redirect::to(format!("/entries/{id}")))
}

async fn settings(journal: Inject<Journal>) -> Page {
    let settings = journal.state().settings.clone();

    inertia::render("Settings", props! { settings })
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateSettings {
    #[validate(required, min_length(2), max_length(30))]
    name: String,
    #[validate(required, one_of(["light", "dark", "sepia"]))]
    theme: String,
    #[validate(required, between(12, 24))]
    font_size: u8,
    #[validate(required, one_of(["daily", "weekly", "never"]))]
    digest: String,
    #[serde(default)]
    #[validate(max_items(2), each(one_of(["birds", "plants", "weather"])))]
    topics: Vec<String>,
    #[serde(default)]
    newsletter: bool,
    #[validate(max_length(200))]
    bio: Option<String>,
}

async fn update_settings(journal: Inject<Journal>, Valid(input): Valid<UpdateSettings>) -> laravel::Result<Redirect> {
    journal.state().settings = Settings {
        name: input.name,
        theme: input.theme,
        font_size: input.font_size,
        digest: input.digest,
        topics: input.topics,
        newsletter: input.newsletter,
        bio: input.bio.unwrap_or_default(),
    };
    inertia::flash("toast", "Settings saved.")?;

    Ok(Redirect::to("/settings"))
}

async fn live(journal: Inject<Journal>) -> Page {
    let visitors = {
        let mut state = journal.state();
        state.polls += 1;
        state.visitors
    };

    inertia::render("Live", props! { visitors })
}
