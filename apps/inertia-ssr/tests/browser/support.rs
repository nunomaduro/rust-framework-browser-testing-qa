use std::io::{BufRead as _, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Mutex, PoisonError};

pub use laravel::testing::prelude::*;

/// Below the ports that Linux and macOS give to outgoing connections.
static NEXT_PORT: AtomicU16 = AtomicU16::new(22_000);

/// The Node server that renders one test's pages, from the bundle that `npm run build` makes.
pub struct Ssr(Mutex<Child>);

impl Ssr {
    fn on_a_free_port() -> (String, Self) {
        for _ in 0..100 {
            let port = NEXT_PORT.fetch_add(1, Ordering::Relaxed);
            if let Some(process) = launch(port) {
                return (format!("http://127.0.0.1:{port}"), Self(Mutex::new(process)));
            }
        }
        panic!("the SSR server didn't start; run `npm ci && npm run build` first");
    }

    /// End the server, as a crash would.
    pub fn stop(&self) {
        let mut process = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        process.kill().expect("the SSR server should stop");
        process.wait().expect("the SSR server should stop");
    }
}

impl Drop for Ssr {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Run the server and wait until it listens. `None` when it can't, such as on a port in use.
fn launch(port: u16) -> Option<Child> {
    let mut process = Command::new("node")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/bootstrap/ssr/ssr.js"))
        .env("SSR_PORT", port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("Node should run");
    let mut output = BufReader::new(process.stdout.take()?).lines().map_while(Result::ok);
    if output.any(|line| line.contains("SSR server started")) {
        return Some(process);
    }
    process.wait().expect("Node should exit");

    None
}

/// The application each test here gets, with its SSR server.
pub fn app() -> Application {
    let (url, ssr) = Ssr::on_a_free_port();
    let app = app::testing::create(&url);
    app.swap(ssr);

    app
}
