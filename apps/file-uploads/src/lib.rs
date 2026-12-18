//! Uploads: an avatar shown from the public disk, several documents at once, and a CSV import
//! that reads the file. Each rule on a file checks its contents or its name.

use laravel::foundation::ApplicationBuilder;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage;
use laravel::view::View;
use serde::Serialize;

pub mod testing;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes);
    })
}

fn routes(route: &mut Router) {
    route.get("/", || async { Redirect::to("/avatar") });
    route.get("/avatar", show_avatar);
    route.post("/avatar", upload_avatar);
    route.post("/avatar/delete", delete_avatar);
    route.get("/documents", show_documents);
    route.post("/documents", upload_documents);
    route.get("/import", || async { view("import", ()) });
    route.post("/import", import);
}

/// Where the avatar lives on the public disk.
const AVATAR: &str = "avatars/current";

async fn show_avatar(session: Session) -> laravel::Result<View> {
    let disk = storage::disk("public")?;
    let path: Option<String> = session.get("avatar");
    let url = match &path {
        Some(path) if disk.exists(path).await? => Some(disk.url(path).await?),
        _ => None,
    };
    let name: Option<String> = session.get("avatar_name");

    Ok(view("avatar", data! { url, name }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Avatar {
    #[validate(required, image, max_kilobytes(200))]
    avatar: UploadedFile,
    #[validate(max_length(40))]
    caption: Option<String>,
}

async fn upload_avatar(session: Session, Valid(form): Valid<Avatar>) -> laravel::Result<Redirect> {
    let extension = form.avatar.extension().unwrap_or("bin").to_owned();
    let path = form
        .avatar
        .store_as("avatars", &format!("current.{extension}"))
        .disk("public")
        .await?;
    session.put("avatar", &path);
    session.put("avatar_name", form.avatar.client_name());
    let caption = form.caption.unwrap_or_else(|| "Avatar".to_owned());

    Ok(Redirect::to("/avatar").with(
        "status",
        format!(
            "{caption} saved: {} ({} bytes, {})",
            form.avatar.client_name(),
            form.avatar.size(),
            form.avatar.content_type().unwrap_or("unknown"),
        ),
    ))
}

async fn delete_avatar(session: Session) -> laravel::Result<Redirect> {
    if let Some(path) = session.pull::<String>("avatar") {
        storage::disk("public")?.delete(&path).await?;
    }
    session.forget("avatar_name");
    let _ = AVATAR;

    Ok(Redirect::to("/avatar").with("status", "Avatar removed."))
}

#[derive(Serialize, serde::Deserialize, Clone)]
struct Document {
    name: String,
    size: u64,
    kind: String,
    path: String,
}

async fn show_documents(session: Session) -> View {
    let documents = session.get::<Vec<Document>>("documents").unwrap_or_default();

    view("documents", data! { documents })
}

#[laravel::input]
#[validate(anyone)]
pub struct Documents {
    #[serde(default)]
    #[validate(required, max_items(3), each(mimes("pdf", "png", "jpg", "gif"), max_kilobytes(100)))]
    files: Vec<UploadedFile>,
}

async fn upload_documents(session: Session, Valid(form): Valid<Documents>) -> laravel::Result<Redirect> {
    let mut documents = session.get::<Vec<Document>>("documents").unwrap_or_default();
    for file in &form.files {
        let path = file.store("documents").disk("local").await?;
        documents.push(Document {
            name: file.client_name().to_owned(),
            size: file.size(),
            kind: file.extension().unwrap_or("unknown").to_owned(),
            path,
        });
    }
    session.put("documents", &documents);

    Ok(Redirect::to("/documents").with("status", format!("Uploaded {} files.", form.files.len())))
}

#[laravel::input]
#[validate(anyone)]
pub struct Import {
    #[validate(required, extensions("csv"), max_kilobytes(10))]
    contacts: UploadedFile,
    #[serde(default)]
    skip_header: bool,
}

#[derive(Serialize)]
struct Contact {
    name: String,
    email: String,
}

async fn import(Valid(form): Valid<Import>) -> laravel::Result<View> {
    let bytes = form.contacts.bytes().await?;
    let text = String::from_utf8_lossy(&bytes);
    let contacts: Vec<Contact> = text
        .lines()
        .skip(usize::from(form.skip_header))
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (name, email) = line.split_once(',').unwrap_or((line, ""));
            Contact { name: name.trim().to_owned(), email: email.trim().to_owned() }
        })
        .collect();
    if contacts.is_empty() {
        laravel::validation::invalid!(contacts => "The file has no contacts.");
    }
    let file = form.contacts.client_name().to_owned();

    Ok(view("imported", data! { contacts, file }))
}
