//! A page per incident: its trace, its spans, its metrics, the incidents that caused it, a raw dump,
//! and its attachments.

use std::fmt::Write as _;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::container::Inject;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::view::{Html, View};
use serde::Serialize;

use crate::logs::SERVICES;

const TITLES: [&str; 6] = [
    "Checkout latency above 2 s",
    "Card payments declined in eu-west-1",
    "Search index out of date",
    "Mail queue backing up",
    "Gateway returns 502 for /api/orders",
    "Nightly report job stuck",
];

fn name(id: u32) -> String {
    format!("INC-{id:04}")
}

fn title(id: u32) -> &'static str {
    TITLES[id as usize % TITLES.len()]
}

pub async fn index() -> View {
    let incidents: Vec<_> = (1..=30).map(|id| data! { id, name => name(id), title => title(id) }).collect();

    view("incidents", data! { incidents })
}

pub async fn show(Params(id): Params<u32>) -> View {
    view("incident", data! { id, name => name(id), title => title(id) })
}

#[laravel::query]
pub struct Trace {
    kb: Option<usize>,
    link_kb: Option<usize>,
}

/// The trace as one run of text of `kb` kilobytes, and a link that holds an excerpt of `link_kb`
/// kilobytes in its `href`.
pub async fn trace(Params(id): Params<u32>, Query(query): Query<Trace>) -> View {
    let size = query.kb.unwrap_or(64).clamp(1, 16 * 1024) * 1024;
    let mut trace = String::with_capacity(size + 200);
    let mut frames = 0;
    while trace.len() < size {
        frames += 1;
        let service = SERVICES[frames % SERVICES.len()];
        let _ = writeln!(trace, "#{frames:06} at {service}::handle_request (src/handlers/{service}.rs:{})", 10 + frames % 400);
    }
    let _ = write!(trace, "caused by: connection reset by peer (os error 104) below frame {frames}");

    let link_size = query.link_kb.unwrap_or(4).clamp(1, 4 * 1024) * 1024;
    let mut excerpt = String::with_capacity(link_size + 100);
    excerpt.push_str("data:text/plain,");
    let mut line = 0;
    while excerpt.len() < link_size {
        line += 1;
        let _ = write!(excerpt, "frame-{line:06}%0A");
    }
    excerpt.push_str("end-of-excerpt");

    view("trace", data! { id, name => name(id), frames, excerpt }).with_html("trace", Html::raw(trace))
}

#[laravel::query]
pub struct Spans {
    depth: Option<usize>,
    collapsed: Option<bool>,
}

/// The page's script nests one span in another `depth` times, deeper than the HTML parser allows. A
/// collapsed tree stays hidden until someone expands it.
pub async fn spans(Params(id): Params<u32>, Query(query): Query<Spans>) -> View {
    let depth = query.depth.unwrap_or(12).clamp(1, 20_000);

    view("spans", data! { id, name => name(id), depth, collapsed => query.collapsed.unwrap_or(false), services => SERVICES })
}

#[laravel::query]
pub struct Metrics {
    columns: Option<usize>,
}

/// Errors per service and minute, one column for each minute.
pub async fn metrics(Params(id): Params<u32>, Query(query): Query<Metrics>) -> View {
    let columns = query.columns.unwrap_or(30).clamp(1, 1000);
    let mut head = String::from("<th>Service</th>");
    for minute in 0..columns {
        let _ = write!(head, "<th>{:02}:{:02}</th>", 9 + minute / 60, minute % 60);
    }
    let mut body = String::new();
    for (row, service) in SERVICES.iter().enumerate() {
        let _ = write!(body, r#"<tr data-service="{service}"><th>{service}</th>"#);
        for minute in 0..columns {
            let _ = write!(body, r#"<td data-minute="{minute}">{}</td>"#, (row * 31 + minute * 17) % 90);
        }
        body.push_str("</tr>");
    }

    view("metrics", data! { id, name => name(id), columns })
        .with_html("head", Html::raw(head))
        .with_html("body", Html::raw(body))
}

#[laravel::query]
pub struct Chain {
    depth: Option<u32>,
    embedded: Option<bool>,
}

/// The incident, and in a frame the one that caused it, which holds the one that caused that, `depth` times.
pub async fn chain(Params(id): Params<u32>, Query(query): Query<Chain>) -> View {
    let depth = query.depth.unwrap_or(1).min(10);

    view(
        "chain",
        data! {
            id,
            name => name(id),
            title => title(id),
            depth,
            embedded => query.embedded.unwrap_or(false),
            cause => name(id + 1),
        },
    )
}

#[laravel::query]
pub struct Raw {
    mb: Option<usize>,
}

/// Everything the hosts logged around the incident, 1,000 lines to a block.
pub async fn raw(Params(id): Params<u32>, Query(query): Query<Raw>) -> View {
    let size = query.mb.unwrap_or(1).clamp(1, 64) * 1024 * 1024;
    let mut dump = String::with_capacity(size + 4096);
    let mut lines = 0;
    while dump.len() < size {
        dump.push_str("<pre>");
        for _ in 0..1000 {
            lines += 1;
            let service = SERVICES[lines % SERVICES.len()];
            let _ = writeln!(
                dump,
                "09:{:02}:{:02}.{:03} web-{:05} {service}[{}]: GET /api/orders/{lines} 200 {} ms trace={:016x}",
                lines / 60000 % 60,
                lines / 1000 % 60,
                lines % 1000,
                lines % 5000 + 1,
                1000 + lines % 9000,
                3 + lines % 250,
                (lines as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15),
            );
        }
        dump.push_str("</pre>");
    }

    view("raw", data! { id, name => name(id), lines }).with_html("dump", Html::raw(dump))
}

/// A file someone attached to an incident, as the server received it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attachment {
    pub incident: u32,
    pub name: String,
    pub size: u64,
    pub checksum: String,
}

#[derive(Debug, Default)]
pub struct Attachments(Mutex<Vec<Attachment>>);

impl Attachments {
    pub fn all(&self) -> MutexGuard<'_, Vec<Attachment>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The 64-bit FNV-1a hash of `bytes`, in hexadecimal.
pub fn checksum(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3));

    format!("{hash:016x}")
}

pub async fn attachments(attachments: Inject<Attachments>, Params(id): Params<u32>) -> View {
    let files: Vec<Attachment> = attachments.all().iter().filter(|file| file.incident == id).cloned().collect();

    view("attachments", data! { id, name => name(id), files })
}

#[laravel::input]
#[validate(anyone)]
pub struct Upload {
    #[serde(default)]
    #[validate(required)]
    files: Vec<UploadedFile>,
}

pub async fn attach(attachments: Inject<Attachments>, Params(id): Params<u32>, Valid(upload): Valid<Upload>) -> laravel::Result<Redirect> {
    for file in &upload.files {
        let bytes = file.bytes().await?;
        attachments.all().push(Attachment {
            incident: id,
            name: file.client_name().to_owned(),
            size: file.size(),
            checksum: checksum(&bytes),
        });
    }

    Ok(Redirect::to(format!("/incidents/{id}/attachments")).with("status", format!("Attached {} files.", upload.files.len())))
}
