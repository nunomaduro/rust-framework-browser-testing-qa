//! The log table, an entry's details, the export, and the live tail.

use std::fmt::Write as _;

use laravel::container::Inject;
use laravel::http::Download;
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use laravel::stream::stream;
use laravel::view::{Html, View};
use serde::Serialize;

use crate::Load;

pub const SERVICES: [&str; 12] = [
    "checkout", "payments", "search", "catalog", "accounts", "mailer", "gateway", "billing", "inventory", "shipping",
    "reports", "scheduler",
];
const LEVELS: [&str; 4] = ["error", "warn", "info", "debug"];
const SIZES: [usize; 3] = [1000, 5000, 20000];
const MOST_ROWS: usize = 20_000;

#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub id: u32,
    pub time: String,
    pub level: &'static str,
    pub service: &'static str,
    pub host: String,
    pub message: String,
    pub trace: String,
}

/// The entry with this number. Every tenth one is an error, so 20,000 entries hold 2,000 of them.
pub fn entry(id: u32) -> Entry {
    let level = match id % 10 {
        0 => "error",
        1 | 2 => "warn",
        3..=7 => "info",
        _ => "debug",
    };
    let service = SERVICES[id as usize % SERVICES.len()];
    let message = match level {
        "error" => format!("Payment {id} failed: card declined after {} retries", id % 4 + 1),
        "warn" => format!("Queue depth {} above threshold while handling job {id}", 500 + id % 97),
        "info" => format!("Request {id} to /api/orders took {} ms", 20 + id * 7 % 480),
        _ => format!("Cache miss for key user:{id}"),
    };
    // The day starts at 09:00:00, one entry a second.
    let seconds = 9 * 3600 + id;

    Entry {
        id,
        time: format!("{:02}:{:02}:{:02}", seconds / 3600 % 24, seconds / 60 % 60, seconds % 60),
        level,
        service,
        host: format!("web-{:05}", id % 5000 + 1),
        message,
        trace: format!("{:016x}", u64::from(id).wrapping_mul(0x9e37_79b9_7f4a_7c15)),
    }
}

#[laravel::query]
pub struct Table {
    rows: Option<usize>,
}

impl Table {
    fn rows(&self) -> usize {
        self.rows.unwrap_or(SIZES[0]).clamp(1, MOST_ROWS)
    }
}

pub async fn index(Query(table): Query<Table>) -> View {
    let rows = table.rows();
    let mut body = String::with_capacity(rows * 420);
    for id in 1..=rows as u32 {
        write_row(&mut body, &entry(id));
    }

    view("logs", data! { rows, sizes => SIZES, levels => LEVELS }).with_html("body", Html::raw(body))
}

/// The first error is acknowledged already and the second one's service is muted, so the first
/// "Acknowledge" button that anyone can press is the third.
fn write_row(body: &mut String, entry: &Entry) {
    let Entry { id, time, level, service, message, .. } = entry;
    let acknowledge = match (*level, *id) {
        ("error", 10) => r#" <button type="button" class="ack" disabled>Acknowledge</button>"#,
        ("error", 20) => r#" <button type="button" class="ack" hidden>Acknowledge</button>"#,
        ("error", _) => r#" <button type="button" class="ack">Acknowledge</button>"#,
        _ => "",
    };
    let acknowledged = if *id == 10 { r#" data-acked="true""# } else { "" };
    let _ = write!(
        body,
        r#"<tr data-row="{id}" data-level="{level}"{acknowledged}><td><input type="checkbox" name="ids[]" value="{id}"></td><td class="grip">::</td><td>{time}</td><td><span class="level {level}">{}</span></td><td>{service}</td><td class="message">{message}</td><td><button type="button" class="inspect">Inspect {id}</button>{acknowledge}</td></tr>"#,
        level.to_uppercase(),
    );
}

pub async fn show(Params(id): Params<u32>) -> Json<Entry> {
    Json(entry(id))
}

#[laravel::query]
pub struct Export {
    rows: Option<usize>,
    level: Option<String>,
}

/// The entries as CSV, sent as they're made.
pub async fn export(Query(export): Query<Export>) -> Download {
    let rows = export.rows.unwrap_or(SIZES[0]).clamp(1, MOST_ROWS) as u32;
    let level = export.level.filter(|level| !level.is_empty());
    let name = match &level {
        Some(level) => format!("logs-{level}.csv"),
        None => "logs.csv".to_owned(),
    };

    Download::stream(
        name,
        stream! {
            yield "id,time,level,service,host,message\n".to_owned();
            for first in (1..=rows).step_by(500) {
                let mut chunk = String::new();
                for id in first..=(first + 499).min(rows) {
                    let entry = entry(id);
                    if level.as_deref().is_none_or(|level| level == entry.level) {
                        let Entry { time, level, service, host, message, .. } = &entry;
                        let _ = writeln!(chunk, "{id},{time},{level},{service},{host},\"{message}\"");
                    }
                }
                yield chunk;
            }
        },
    )
}

#[laravel::query]
pub struct Tail {
    after: u32,
    every: Option<u64>,
}

/// The entries after `after`, one every `every` milliseconds, for as long as the page listens.
pub async fn tail(load: Inject<Load>, Query(tail): Query<Tail>) -> EventStream {
    let every = tail.every.unwrap_or(20).clamp(5, 1000) as i64;
    let tails = std::sync::Arc::clone(&load.tails);

    EventStream::channel(async move |sender| {
        let _open = tails.enter();
        for id in tail.after + 1..=tail.after + 3000 {
            sender.send(Json(entry(id))).await?;
            laravel::task::sleep(every.milliseconds()).await;
        }

        Ok(())
    })
}
