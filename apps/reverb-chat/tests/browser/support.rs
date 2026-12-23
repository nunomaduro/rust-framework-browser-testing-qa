use std::io::{BufRead as _, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub use app::AnnouncementMade;
pub use app::models::User;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Below the ports that Linux and macOS give to outgoing connections, so nothing takes a server's
/// port while a test has it stopped.
static NEXT_PORT: AtomicU16 = AtomicU16::new(21_000);

/// A Reverb server that one test owns: the application's own `reverb:start`, on a free port.
pub struct Reverb {
    port: u16,
    envs: Vec<(&'static str, &'static str)>,
    process: Mutex<Option<Child>>,
}

impl Reverb {
    fn on_a_free_port(envs: Vec<(&'static str, &'static str)>) -> Self {
        for _ in 0..100 {
            let port = NEXT_PORT.fetch_add(1, Ordering::Relaxed);
            if let Some(process) = launch(port, &envs) {
                return Self { port, envs, process: Mutex::new(Some(process)) };
            }
        }
        panic!("no port was free for Reverb");
    }

    /// End the server and every connection to it, as a crash would.
    pub fn stop(&self) {
        if let Some(mut process) = self.process().take() {
            process.kill().expect("Reverb should stop");
            process.wait().expect("Reverb should stop");
        }
    }

    /// Start the server again on the same port. It remembers nothing.
    pub fn start(&self) {
        *self.process() = Some(launch(self.port, &self.envs).expect("Reverb should start again on its port"));
    }

    fn process(&self) -> MutexGuard<'_, Option<Child>> {
        self.process.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Reverb {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Run `reverb:start` and wait until it listens. `None` when it can't, such as on a port in use.
fn launch(port: u16, envs: &[(&str, &str)]) -> Option<Child> {
    let mut process = Command::new(env!("CARGO_BIN_EXE_reverb-chat"))
        .args(["reverb:start", "--host=127.0.0.1", &format!("--port={port}")])
        .envs(app::testing::CREDENTIALS)
        .envs(envs.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the application's binary should run");
    let output = BufReader::new(process.stderr.take()?);
    if output.lines().map_while(Result::ok).any(|line| line.contains("Reverb running")) {
        return Some(process);
    }
    process.wait().expect("Reverb should exit");

    None
}

/// The application each test here gets, with its Reverb server.
pub fn app() -> Application {
    with_reverb(Vec::new(), |app| app)
}

/// The application at `chat.localhost`, with a Reverb server that takes connections only from there.
pub fn app_with_an_origin() -> Application {
    with_reverb(vec![("REVERB_APP_ALLOWED_ORIGINS", "chat.localhost")], |app| {
        app.with_envs([("APP_URL", "http://chat.localhost"), ("SESSION_DOMAIN", "chat.localhost")])
    })
}

pub fn with_reverb(
    envs: Vec<(&'static str, &'static str)>,
    configure: impl FnOnce(ApplicationBuilder) -> ApplicationBuilder,
) -> Application {
    let reverb = Reverb::on_a_free_port(envs);

    configure(app::testing::configure(reverb.port))
        .with_services(|services| {
            services.instance(reverb);
        })
        .create()
}

pub async fn user(name: &str, team: &str) -> User {
    laravel::model::create!(User { name, team, password: "password" })
        .await
        .expect("the user should be created")
}

/// Open a room as `user` and wait until they're in it.
pub async fn join(app: &Application, user: &User, room: &str) -> Page {
    app.visit(&format!("/rooms/{room}"))
        .acting_as(user)
        .assert_data_attribute("#room", "state", "joined")
        .await
}

pub async fn announce(text: &str) {
    AnnouncementMade { text: text.to_owned() }
        .dispatch()
        .await
        .expect("the announcement should reach Reverb");
}
