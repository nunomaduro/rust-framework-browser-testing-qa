//! An operations log viewer: a table of up to 20,000 entries with filters, bulk selection, a detail
//! drawer, a live tail, and an export, a grid of service tiles, fleet settings, a page per incident
//! with its trace, spans, metrics, and attachments, and a diagnostics page that loads the browser
//! and the server on purpose.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;

mod diagnostics;
mod fleet;
mod incidents;
mod logs;
pub mod testing;

pub use diagnostics::archive_byte;
pub use incidents::{Attachment, Attachments, checksum};
pub use logs::{Entry, entry};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|services| {
            services.instance(Load::default());
            services.instance(Attachments::default());
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
}

fn routes(route: &mut Router) {
    route.get("/", || async { Redirect::to("/logs") });
    route.get("/logs", logs::index);
    route.get("/logs/entries/{id}", logs::show);
    route.get("/logs/export", logs::export);
    route.get("/logs/tail", logs::tail);
    route.get("/services", fleet::tiles);
    route.get("/fleet", fleet::index);
    route.get("/fleet/host", fleet::host);
    route.get("/incidents", incidents::index);
    route.get("/incidents/{id}", incidents::show);
    route.get("/incidents/{id}/trace", incidents::trace);
    route.get("/incidents/{id}/spans", incidents::spans);
    route.get("/incidents/{id}/metrics", incidents::metrics);
    route.get("/incidents/{id}/chain", incidents::chain);
    route.get("/incidents/{id}/raw", incidents::raw);
    route.get("/incidents/{id}/attachments", incidents::attachments);
    route.post("/incidents/{id}/attachments", incidents::attach).middleware(LimitUploads::megabytes(64));
    route.get("/diagnostics", diagnostics::index);
    route.get("/diagnostics/ping/{host}", diagnostics::ping);
    route.get("/diagnostics/hold", diagnostics::hold);
    route.get("/diagnostics/archive", diagnostics::archive);
    route.get("/diagnostics/streams", diagnostics::streams);
}

/// How many of something are open now, the most that were open at once, and how many there were.
#[derive(Debug, Default)]
pub struct Gauge {
    open: AtomicUsize,
    peak: AtomicUsize,
    total: AtomicUsize,
}

impl Gauge {
    pub fn open(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }

    pub fn peak(&self) -> usize {
        self.peak.load(Ordering::SeqCst)
    }

    pub fn total(&self) -> usize {
        self.total.load(Ordering::SeqCst)
    }

    /// Count one more until the returned value drops, as it does when the client of a stream leaves.
    fn enter(self: &Arc<Self>) -> Entered {
        let open = self.open.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(open, Ordering::SeqCst);
        self.total.fetch_add(1, Ordering::SeqCst);

        Entered(Arc::clone(self))
    }
}

struct Entered(Arc<Gauge>);

impl Drop for Entered {
    fn drop(&mut self) {
        self.0.open.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The connections the server holds open: live tails, and the slow requests of the diagnostics page.
#[derive(Debug, Default)]
pub struct Load {
    pub tails: Arc<Gauge>,
    pub held: Arc<Gauge>,
}
