//! Drive, a file manager that asks with the browser's own dialogs: `confirm` before it deletes,
//! `prompt` for a name, `alert` after an error, a modal `<dialog>` to share, and popovers for menus.

use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;
use serde_json::{Value, json};

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Drive::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", files);
    route.get("/rows", rows);
    route.post("/folders", create_folder);
    route.put("/files/{file}", rename);
    route.delete("/files/{file}", delete);
    route.put("/files/{file}/location", move_to);
    route.post("/files/{file}/people", share);
    route.put("/files/{file}/access", set_access);
    route.post("/bulk", bulk);
    route.get("/files/{file}/preview", preview);
    route.get("/files/{file}/notes", notes);
    route.put("/files/{file}/notes", save_notes);
    route.get("/trash", trash);
    route.post("/trash/{file}/restore", restore);
    route.post("/trash/{file}/delete", delete_forever);
    route.delete("/trash", empty_trash);
    route.get("/help", || async { view("help", ()) });
    route.get("/signed-out", || async { view("signed-out", ()) });
    route.get("/drive.js", || async {
        Response::new(include_str!("../resources/js/drive.js")).with_header("content-type", "text/javascript")
    });
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Person {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct File {
    pub id: u32,
    pub name: String,
    pub folder: bool,
    /// The size in kilobytes, which the list sorts by.
    pub size: u32,
    pub modified: &'static str,
    /// The folder that holds it, or `My Drive`.
    pub location: String,
    pub starred: bool,
    pub trashed: bool,
    pub people: Vec<Person>,
    /// Who can open the file's link: `restricted` or `anyone`.
    pub access: String,
    pub notes: String,
}

pub const ROLES: [&str; 3] = ["Viewer", "Commenter", "Editor"];
const MAX_NAME: usize = 255;

/// The files as the server has them, which a test reads to check what a dialog's answer did.
#[derive(Debug)]
pub struct Drive(Mutex<Vec<File>>);

impl Default for Drive {
    fn default() -> Self {
        let files = [
            ("Projects", true, 0, "2027-01-04"),
            ("Budget.xlsx", false, 84, "2027-02-11"),
            ("Roadmap.pdf", false, 1320, "2027-01-28"),
            ("Team photo.jpg", false, 4096, "2026-12-19"),
            ("Meeting notes.txt", false, 3, "2027-02-14"),
            ("Archive", true, 0, "2026-11-02"),
        ];
        let file = |(index, (name, folder, size, modified)): (usize, (&str, bool, u32, &'static str))| File {
            id: index as u32 + 1,
            name: name.to_owned(),
            folder,
            size,
            modified,
            location: "My Drive".to_owned(),
            starred: false,
            trashed: false,
            people: Vec::new(),
            access: "restricted".to_owned(),
            notes: String::new(),
        };

        Self(Mutex::new(files.into_iter().enumerate().map(file).collect()))
    }
}

impl Drive {
    pub fn all(&self) -> MutexGuard<'_, Vec<File>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The names in the drive, or in its trash, in the order they were created.
    pub fn names(&self, trashed: bool) -> Vec<String> {
        self.all().iter().filter(|file| file.trashed == trashed).map(|file| file.name.clone()).collect()
    }

    pub fn find(&self, name: &str) -> Option<File> {
        self.all().iter().find(|file| file.name == name).cloned()
    }

    /// Check a name that someone typed into a prompt, which the browser doesn't validate.
    fn check_name(&self, name: Option<String>, except: Option<u32>) -> laravel::Result<String> {
        let Some(name) = name else {
            laravel::abort!(422, "A name can't be empty.");
        };
        if name.chars().count() > MAX_NAME {
            laravel::abort!(422, "A name can have at most {MAX_NAME} characters.");
        }
        if self.all().iter().any(|file| !file.trashed && file.name == name && Some(file.id) != except) {
            laravel::abort!(422, "“{name}” already exists.");
        }

        Ok(name)
    }
}

fn listed(drive: &Drive, trashed: bool) -> Vec<File> {
    drive.all().iter().filter(|file| file.trashed == trashed).cloned().collect()
}

async fn files(drive: Inject<Drive>) -> View {
    let folders: Vec<File> = listed(&drive, false).into_iter().filter(|file| file.folder).collect();

    view("files", data! { files => listed(&drive, false), folders, roles => ROLES, trashed => listed(&drive, true).len() })
}

/// The rows alone, which the page fetches after each change.
async fn rows(drive: Inject<Drive>) -> View {
    let folders: Vec<File> = listed(&drive, false).into_iter().filter(|file| file.folder).collect();

    view("rows", data! { files => listed(&drive, false), folders })
}

#[laravel::input]
#[validate(anyone)]
pub struct Name {
    name: Option<String>,
}

async fn create_folder(drive: Inject<Drive>, Valid(form): Valid<Name>) -> laravel::Result<Json<Value>> {
    let name = drive.check_name(form.name, None)?;
    let mut all = drive.all();
    let id = all.iter().map(|file| file.id).max().unwrap_or(0) + 1;
    all.push(File {
        id,
        name: name.clone(),
        folder: true,
        size: 0,
        modified: "2027-02-15",
        location: "My Drive".to_owned(),
        starred: false,
        trashed: false,
        people: Vec::new(),
        access: "restricted".to_owned(),
        notes: String::new(),
    });

    Ok(Json(json!({ "id": id, "name": name })))
}

async fn rename(Params(id): Params<u32>, drive: Inject<Drive>, Valid(form): Valid<Name>) -> laravel::Result<Json<Value>> {
    let name = drive.check_name(form.name, Some(id))?;
    let mut all = drive.all();
    let file = all.iter_mut().find(|file| file.id == id && !file.trashed).or_abort(404)?;
    file.name.clone_from(&name);

    Ok(Json(json!({ "id": id, "name": name })))
}

#[laravel::input]
#[validate(anyone)]
pub struct Delete {
    /// Skip the trash.
    forever: Option<bool>,
}

async fn delete(Params(id): Params<u32>, drive: Inject<Drive>, Valid(form): Valid<Delete>) -> laravel::Result<StatusCode> {
    let mut all = drive.all();
    let index = all.iter().position(|file| file.id == id && !file.trashed).or_abort(404)?;
    if form.forever == Some(true) {
        all.remove(index);
    } else {
        all[index].trashed = true;
    }

    Ok(StatusCode::NO_CONTENT)
}

#[laravel::input]
#[validate(anyone)]
pub struct Move {
    #[validate(required)]
    folder: String,
}

async fn move_to(Params(id): Params<u32>, drive: Inject<Drive>, Valid(form): Valid<Move>) -> laravel::Result<StatusCode> {
    let mut all = drive.all();
    laravel::abort_unless(all.iter().any(|file| file.folder && !file.trashed && file.name == form.folder), 422)?;
    all.iter_mut().find(|file| file.id == id).or_abort(404)?.location = form.folder;

    Ok(StatusCode::NO_CONTENT)
}

#[laravel::input]
#[validate(anyone)]
pub struct Share {
    #[validate(required, email)]
    email: String,
    #[validate(required, one_of(ROLES))]
    role: String,
}

async fn share(Params(id): Params<u32>, drive: Inject<Drive>, Valid(form): Valid<Share>) -> laravel::Result<StatusCode> {
    let mut all = drive.all();
    let file = all.iter_mut().find(|file| file.id == id).or_abort(404)?;
    file.people.retain(|person| person.email != form.email);
    file.people.push(Person { email: form.email, role: form.role });

    Ok(StatusCode::NO_CONTENT)
}

#[laravel::input]
#[validate(anyone)]
pub struct Access {
    #[validate(required, one_of(["restricted", "anyone"]))]
    access: String,
}

async fn set_access(Params(id): Params<u32>, drive: Inject<Drive>, Valid(form): Valid<Access>) -> laravel::Result<StatusCode> {
    let mut all = drive.all();
    all.iter_mut().find(|file| file.id == id).or_abort(404)?.access = form.access;

    Ok(StatusCode::NO_CONTENT)
}

#[laravel::input]
#[validate(anyone)]
pub struct Bulk {
    #[validate(required)]
    ids: Vec<u32>,
    #[validate(required, one_of(["trash", "star"]))]
    action: String,
}

async fn bulk(drive: Inject<Drive>, Valid(form): Valid<Bulk>) -> StatusCode {
    for file in drive.all().iter_mut().filter(|file| form.ids.contains(&file.id)) {
        if form.action == "trash" {
            file.trashed = true;
        } else {
            file.starred = true;
        }
    }

    StatusCode::NO_CONTENT
}

fn found(drive: &Drive, id: u32) -> laravel::Result<File> {
    drive.all().iter().find(|file| file.id == id).cloned().or_abort(404)
}

/// The page inside the details dialog's frame.
async fn preview(Params(id): Params<u32>, drive: Inject<Drive>) -> laravel::Result<View> {
    Ok(view("preview", data! { file => found(&drive, id)? }))
}

async fn notes(Params(id): Params<u32>, drive: Inject<Drive>) -> laravel::Result<View> {
    Ok(view("notes", data! { file => found(&drive, id)? }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Notes {
    #[validate(max_length(5000))]
    notes: Option<String>,
}

async fn save_notes(Params(id): Params<u32>, drive: Inject<Drive>, Valid(form): Valid<Notes>) -> laravel::Result<StatusCode> {
    let mut all = drive.all();
    all.iter_mut().find(|file| file.id == id).or_abort(404)?.notes = form.notes.unwrap_or_default();

    Ok(StatusCode::NO_CONTENT)
}

async fn trash(drive: Inject<Drive>) -> View {
    view("trash", data! { files => listed(&drive, true) })
}

async fn restore(Params(id): Params<u32>, drive: Inject<Drive>) -> laravel::Result<Redirect> {
    let mut all = drive.all();
    let file = all.iter_mut().find(|file| file.id == id && file.trashed).or_abort(404)?;
    file.trashed = false;

    Ok(Redirect::to("/trash").with("status", format!("Restored “{}”.", file.name)))
}

async fn delete_forever(Params(id): Params<u32>, drive: Inject<Drive>) -> laravel::Result<Redirect> {
    let mut all = drive.all();
    let index = all.iter().position(|file| file.id == id && file.trashed).or_abort(404)?;
    let file = all.remove(index);

    Ok(Redirect::to("/trash").with("status", format!("Deleted “{}” forever.", file.name)))
}

async fn empty_trash(drive: Inject<Drive>) -> Json<Value> {
    let mut all = drive.all();
    let before = all.len();
    all.retain(|file| !file.trashed);

    Json(json!({ "deleted": before - all.len() }))
}
