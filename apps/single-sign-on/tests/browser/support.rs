use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

pub use app::{Orders, Partners};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
pub use laravel::testing::prelude::*;
pub use laravel::testing::{Page, Steps};
use sha2::{Digest, Sha256};
use socket2::{Domain, Socket, Type};
use url::{Url, form_urlencoded};

pub const ADA: &str = "ada@acme.test";
pub const GRACE: &str = "grace@acme.test";
pub const PASSWORD: &str = "difference-engine";

/// The people who have an Acme ID: their email, name, and ID.
const PEOPLE: [(&str, &str, &str); 2] = [(ADA, "Ada Lovelace", "u-ada"), (GRACE, "Grace Hopper", "u-grace")];

/// The three outside servers of one test, each a real server on its own port of `127.0.0.1`.
pub struct Outside {
    pub identity: u16,
    pub payments: u16,
    pub help: u16,
    host: String,
    world: Arc<World>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Party {
    Identity,
    Payments,
    Help,
}

/// A request that one of the outside servers received.
#[derive(Debug, Clone)]
pub struct Call {
    pub party: Party,
    pub method: String,
    pub path: String,
    pub query: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Call {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(header, _)| header == name).map(|(_, value)| value.as_str())
    }

    pub fn cookie(&self, name: &str) -> Option<String> {
        self.header("cookie")?.split("; ").find_map(|cookie| {
            let (found, value) = cookie.split_once('=')?;

            (found == name).then(|| value.to_owned())
        })
    }

    /// A field of the posted form, or else a parameter of the query string.
    pub fn input(&self, name: &str) -> String {
        [&self.body, &self.query]
            .into_iter()
            .flat_map(|encoded| form_urlencoded::parse(encoded.as_bytes()))
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
            .unwrap_or_default()
    }
}

struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Reply {
    fn new(status: u16, kind: &str, body: impl Into<Vec<u8>>) -> Self {
        Self { status, headers: vec![("content-type".to_owned(), kind.to_owned())], body: body.into() }
    }

    fn page(title: &str, body: &str) -> Self {
        Self::new(
            200,
            "text/html; charset=utf-8",
            format!(
                "<!doctype html><html lang=en><head><meta charset=utf-8><title>{title}</title>\
                 <style>body {{ font-family: sans-serif; max-width: 30rem; margin: 2rem auto; }} label {{ display: block; margin: .5rem 0; }}</style>\
                 </head><body>{body}</body></html>"
            ),
        )
    }

    fn json(body: &serde_json::Value) -> Self {
        Self::new(200, "application/json", body.to_string())
    }

    fn redirect(to: &str) -> Self {
        Self::new(303, "text/plain", "").with("location", to)
    }

    fn status(mut self, status: u16) -> Self {
        self.status = status;
        self
    }

    fn with(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }
}

/// A person's session at Acme ID, which its own cookie names.
#[derive(Debug, Clone)]
struct Login {
    person: usize,
    views: u32,
    consent: Option<Consent>,
}

#[derive(Debug, Clone)]
struct Consent {
    shares_email: bool,
    organization: String,
}

/// What a code or a token stands for.
#[derive(Debug, Clone)]
struct Grant {
    person: usize,
    consent: Consent,
    challenge: String,
    redirect_uri: String,
    is_used: bool,
}

/// How Acme ID misbehaves, when a test wants it to.
#[derive(Debug, Default, Clone)]
pub struct Faults {
    /// How long the token endpoint takes.
    pub slow_token: Option<Duration>,
    /// How long the authorization page takes.
    pub slow_authorize: Option<Duration>,
    /// The status that the token endpoint answers with, in place of a token.
    pub token_status: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub order: String,
    pub last_four: String,
    pub country: String,
    pub saves_card: bool,
    /// What happened when Acme Pay called the application's webhook.
    pub webhook: String,
}

#[derive(Default)]
struct World {
    calls: Mutex<Vec<Call>>,
    logins: Mutex<HashMap<String, Login>>,
    grants: Mutex<HashMap<String, Grant>>,
    tokens: Mutex<HashMap<String, Grant>>,
    faults: Mutex<Faults>,
    payments: Mutex<Vec<Payment>>,
    notes: Mutex<Vec<String>>,
    counter: AtomicU32,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl World {
    fn next(&self, prefix: &str) -> String {
        format!("{prefix}-{}", self.counter.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// Start the outside servers, and tell the application where they are.
pub fn outside(app: &Application) -> Outside {
    outside_at(app, "127.0.0.1")
}

/// Start the outside servers, which the browser reaches by `host`: `127.0.0.1`, `localhost`, or a
/// name under `.localhost`. The application always reaches Acme ID at `127.0.0.1`.
pub fn outside_at(app: &Application, host: &str) -> Outside {
    let world = Arc::new(World::default());
    let outside = Outside {
        identity: listen(Party::Identity, &world),
        payments: listen(Party::Payments, &world),
        help: listen(Party::Help, &world),
        host: host.to_owned(),
        world,
    };
    app.swap(outside.partners());

    outside
}

/// A port of `127.0.0.1` that refuses connections, as when a server is down. The socket keeps the
/// port, so no other program takes it during the test.
pub struct ClosedPort {
    socket: Socket,
    pub port: u16,
}

pub fn closed_port() -> ClosedPort {
    let socket = Socket::new(Domain::IPV4, Type::STREAM, None).expect("the system has sockets");
    socket.bind(&SocketAddr::from(([127, 0, 0, 1], 0)).into()).expect("a port is free");
    let address = socket.local_addr().expect("a bound socket has an address");

    ClosedPort { socket, port: address.as_socket().expect("the address is an IP address").port() }
}

impl ClosedPort {
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
}

impl Outside {
    pub fn partners(&self) -> Partners {
        Partners {
            identity: self.identity_url(""),
            identity_internal: format!("http://127.0.0.1:{}", self.identity),
            payments: self.payments_url(""),
            help: self.help_url(""),
            ..Partners::default()
        }
    }

    pub fn identity_url(&self, path: &str) -> String {
        format!("http://{}:{}{path}", self.host, self.identity)
    }

    pub fn payments_url(&self, path: &str) -> String {
        format!("http://{}:{}{path}", self.host, self.payments)
    }

    pub fn help_url(&self, path: &str) -> String {
        format!("http://{}:{}{path}", self.host, self.help)
    }

    /// Start Acme ID on a port that refused connections, as when it comes back after an outage.
    pub fn start_identity_on(&self, port: ClosedPort) {
        port.socket.listen(128).expect("a bound socket can listen");
        serve(port.socket.into(), Party::Identity, &self.world);
    }

    pub fn fail(&self, faults: Faults) {
        *lock(&self.world.faults) = faults;
    }

    /// The requests that `party` received for `path`, oldest first.
    pub fn calls(&self, party: Party, path: &str) -> Vec<Call> {
        lock(&self.world.calls).iter().filter(|call| call.party == party && call.path == path).cloned().collect()
    }

    /// The methods of the requests that `party` received for `path`, oldest first.
    pub fn methods(&self, party: Party, path: &str) -> Vec<String> {
        self.calls(party, path).into_iter().map(|call| call.method).collect()
    }

    /// The codes that Acme ID has given out, oldest first.
    pub fn codes(&self) -> Vec<String> {
        let mut codes: Vec<String> = lock(&self.world.grants).keys().cloned().collect();
        codes.sort_by_key(|code| code.trim_start_matches("code-").parse::<u32>().unwrap_or_default());

        codes
    }

    pub fn payments(&self) -> Vec<Payment> {
        lock(&self.world.payments).clone()
    }

    pub fn notes(&self) -> Vec<String> {
        lock(&self.world.notes).clone()
    }

    /// How many people are signed in at Acme ID.
    pub fn logins(&self) -> usize {
        lock(&self.world.logins).len()
    }
}

/// The value of `name` in the query string of `url`.
pub fn query_of(url: &str, name: &str) -> String {
    let url = Url::parse(url).expect("the URL is valid");

    url.query_pairs().find(|(key, _)| key == name).map(|(_, value)| value.into_owned()).unwrap_or_default()
}

/// The `state` of the sign-in that led to `url`, which is a page of Acme ID.
pub fn state_of(url: &str) -> String {
    // Acme ID's sign-in form keeps the request it came from in `return`...
    match query_of(url, "return").as_str() {
        "" => query_of(url, "state"),
        back => query_of(&format!("http://acme.test{back}"), "state"),
    }
}

/// The PKCE challenge of `verifier`.
pub fn challenge_of(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Fill in Acme ID's own sign-in form, which leads to its page that asks to share the account.
pub fn sign_in_at_acme<P: InteractsWithBrowser>(page: P, email: &str) -> Steps<P::On> {
    page.assert_title("Sign in · Acme ID")
        .fill("Email", email)
        .fill("Password", PASSWORD)
        .press("Continue")
        .assert_title("Share your account · Acme ID")
}

/// Sign in to Workbench through Acme ID, from Workbench's home page to its dashboard.
pub fn sign_in<P: InteractsWithBrowser>(page: P, email: &str) -> Steps<P::On> {
    sign_in_at_acme(page.click("@sign-in"), email).press("Allow").assert_path_is("/dashboard")
}

fn listen(party: Party, world: &Arc<World>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port is free");
    let port = listener.local_addr().expect("a bound listener has an address").port();
    serve(listener, party, world);

    port
}

fn serve(listener: TcpListener, party: Party, world: &Arc<World>) {
    let world = Arc::clone(world);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let world = Arc::clone(&world);
            thread::spawn(move || answer(stream, party, &world));
        }
    });
}

fn answer(mut stream: TcpStream, party: Party, world: &World) {
    let Some(call) = read(&mut stream, party) else {
        return;
    };
    lock(&world.calls).push(call.clone());

    let reply = match party {
        Party::Identity => identity(world, &call),
        Party::Payments => payments(world, &call),
        Party::Help => help(world, &call),
    };
    let reason = if reply.status < 400 { "OK" } else { "Error" };
    let mut head = format!("HTTP/1.1 {} {reason}\r\n", reply.status);
    for (name, value) in &reply.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str(&format!("content-length: {}\r\nconnection: close\r\n\r\n", reply.body.len()));
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&reply.body);
}

/// Read one request, or nothing from a connection that the browser opened ahead of time and never used.
fn read(stream: &mut TcpStream, party: Party) -> Option<Call> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 4096];
    let end = loop {
        if let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            break end;
        }
        match stream.read(&mut buffer) {
            Ok(read) if read > 0 => bytes.extend_from_slice(&buffer[..read]),
            _ => return None,
        }
    };

    let head = String::from_utf8_lossy(&bytes[..end]).into_owned();
    let mut lines = head.lines();
    let mut line = lines.next()?.split(' ');
    let (method, target) = (line.next()?.to_owned(), line.next()?);
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.to_owned()))
        .collect();

    let length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = bytes[end + 4..].to_vec();
    while body.len() < length {
        match stream.read(&mut buffer) {
            Ok(read) if read > 0 => body.extend_from_slice(&buffer[..read]),
            _ => return None,
        }
    }

    Some(Call {
        party,
        method,
        path: path.to_owned(),
        query: query.to_owned(),
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

fn encode(text: &str) -> String {
    form_urlencoded::byte_serialize(text.as_bytes()).collect()
}

/// Return whether `url` is one of the addresses that Workbench registered with Acme ID.
fn is_workbench(url: &str) -> bool {
    url.starts_with("http://localhost/") || url.starts_with("https://workbench.test/")
}

fn not_found() -> Reply {
    Reply::page("Not found", "<h1>Not found</h1>").status(404)
}

// Acme ID

const ID_COOKIE: &str = "acme_id";
const AUTHORIZATION: [&str; 5] = ["client_id", "redirect_uri", "state", "code_challenge", "response_mode"];

fn identity(world: &World, call: &Call) -> Reply {
    let login = call.cookie(ID_COOKIE).filter(|id| lock(&world.logins).contains_key(id));

    match (call.method.as_str(), call.path.as_str()) {
        ("GET", "/") => account(world, login.as_deref()),
        ("GET", "/authorize") => authorize(world, call, login.as_deref()),
        ("GET", "/login") => login_form(&call.input("return"), "", ""),
        ("POST", "/login") => log_in(world, call),
        ("POST", "/consent") => consent(world, call, login.as_deref()),
        ("POST", "/token") => token(world, call),
        ("GET", "/userinfo") => userinfo(world, call),
        ("GET", "/logout") => log_out(world, call, login.as_deref()),
        ("GET", "/directory") => directory(),
        ("GET", path) if path.starts_with("/avatars/") => avatar(path),
        _ => not_found(),
    }
}

/// Acme ID's own page about the person, which counts how often they open it.
fn account(world: &World, login: Option<&str>) -> Reply {
    let mut logins = lock(&world.logins);
    let Some(login) = login.and_then(|id| logins.get_mut(id)) else {
        return Reply::page(
            "Acme ID",
            "<h1>Acme ID</h1><p id=who>You aren't signed in.</p><a href='/login?return=/'>Sign in</a>",
        );
    };
    login.views += 1;
    let (email, name, _) = PEOPLE[login.person];

    Reply::page(
        "Your account · Acme ID",
        &format!(
            "<h1>Acme ID</h1><p id=who>Signed in as {name} ({email}).</p><p id=views>Opened {} times.</p>\
             <a href='/logout'>Sign out of Acme ID</a>",
            login.views
        ),
    )
}

fn authorize(world: &World, call: &Call, login: Option<&str>) -> Reply {
    let slow = lock(&world.faults).slow_authorize;
    if let Some(slow) = slow {
        thread::sleep(slow);
    }
    if call.input("client_id") != app::auth::CLIENT_ID || !is_workbench(&call.input("redirect_uri")) {
        return Reply::page("Acme ID", "<h1>Acme ID doesn't know this application.</h1>").status(400);
    }
    let Some(login) = login else {
        let here = format!("/authorize?{}", call.query);

        return Reply::redirect(&format!("/login?return={}", encode(&here)));
    };
    let login = lock(&world.logins)[login].clone();
    if let Some(consent) = login.consent {
        return respond(world, call, Some((login.person, consent)));
    }

    let (email, name, _) = PEOPLE[login.person];
    let hidden: String = AUTHORIZATION
        .iter()
        .map(|field| format!("<input type=hidden name={field} value=\"{}\">", escape(&call.input(field))))
        .collect();
    Reply::page(
        "Share your account · Acme ID",
        &format!(
            "<h1>Workbench wants to use your Acme ID</h1><p id=who>You're signed in as <strong>{name}</strong> ({email}).</p>\
             <form method=post action=/consent>{hidden}\
             <label><input type=checkbox name=share_email value=1 checked> Share my email address</label>\
             <label for=organization>Sign in for</label>\
             <select id=organization name=organization><option value='Analytical Engines'>Analytical Engines</option><option value='Navy Computing'>Navy Computing</option></select>\
             <p><button name=decision value=allow>Allow</button> \
             <button name=decision value=deny onclick=\"return confirm('Keep your Acme ID from Workbench?')\">Deny</button></p>\
             </form>"
        ),
    )
}

fn login_form(back: &str, email: &str, problem: &str) -> Reply {
    Reply::page(
        "Sign in · Acme ID",
        &format!(
            "<h1>Sign in to Acme ID</h1><p id=problem role=alert>{problem}</p>\
             <form method=post action=/login><input type=hidden name=return value=\"{}\">\
             <label>Email <input type=email name=email value=\"{}\" required></label>\
             <label>Password <input type=password name=password required></label>\
             <button>Continue</button></form>",
            escape(back),
            escape(email)
        ),
    )
}

fn log_in(world: &World, call: &Call) -> Reply {
    let email = call.input("email");
    let person = PEOPLE.iter().position(|(known, _, _)| *known == email);
    let Some(person) = person.filter(|_| call.input("password") == PASSWORD) else {
        return login_form(&call.input("return"), &email, "That email and password don't match.").status(422);
    };

    let id = world.next("login");
    lock(&world.logins).insert(id.clone(), Login { person, views: 0, consent: None });
    let back = call.input("return");
    let back = if back.starts_with('/') { back } else { "/".to_owned() };

    Reply::redirect(&back).with("set-cookie", &format!("{ID_COOKIE}={id}; Path=/; HttpOnly; SameSite=Lax"))
}

fn consent(world: &World, call: &Call, login: Option<&str>) -> Reply {
    let Some(login) = login else {
        return Reply::page("Acme ID", "<h1>Your Acme ID session ended.</h1>").status(403);
    };
    if call.input("decision") != "allow" {
        return respond(world, call, None);
    }

    let consent = Consent { shares_email: call.input("share_email") == "1", organization: call.input("organization") };
    let mut logins = lock(&world.logins);
    let login = logins.get_mut(login).expect("the login exists");
    login.consent = Some(consent.clone());
    let person = login.person;
    drop(logins);

    respond(world, call, Some((person, consent)))
}

/// Answer Workbench with a code, or with the person's refusal, in the way it asked for.
fn respond(world: &World, call: &Call, allowed: Option<(usize, Consent)>) -> Reply {
    let redirect_uri = call.input("redirect_uri");
    let mut answer = vec![("state", call.input("state"))];
    match allowed {
        Some((person, consent)) => {
            let code = world.next("code");
            lock(&world.grants).insert(
                code.clone(),
                Grant {
                    person,
                    consent,
                    challenge: call.input("code_challenge"),
                    redirect_uri: redirect_uri.clone(),
                    is_used: false,
                },
            );
            answer.push(("code", code));
        }
        None => answer.push(("error", "access_denied".to_owned())),
    }

    match call.input("response_mode").as_str() {
        "form_post" => {
            let fields: String = answer
                .iter()
                .map(|(name, value)| format!("<input type=hidden name={name} value=\"{}\">", escape(value)))
                .collect();

            Reply::page(
                "Returning to Workbench · Acme ID",
                &format!(
                    "<p>Returning to Workbench…</p><form id=answer method=post action=\"{}\">{fields}<noscript><button>Continue</button></noscript></form>\
                     <script>addEventListener('load', () => document.getElementById('answer').submit())</script>",
                    escape(&redirect_uri)
                ),
            )
        }
        "web_message" => {
            let mut message = serde_json::Map::from_iter([("source".to_owned(), "acme-id".into())]);
            for (name, value) in answer {
                message.insert(name.to_owned(), value.into());
            }

            // The origin keeps the code from any page but Workbench's...
            Reply::page(
                "Returning to Workbench · Acme ID",
                &format!(
                    "<p>You can close this window.</p>\
                     <script>window.opener.postMessage({}, new URL({}).origin); window.close()</script>",
                    serde_json::Value::Object(message),
                    serde_json::Value::String(redirect_uri)
                ),
            )
        }
        _ => {
            let query: String = form_urlencoded::Serializer::new(String::new()).extend_pairs(answer).finish();

            Reply::redirect(&format!("{redirect_uri}?{query}"))
        }
    }
}

fn token(world: &World, call: &Call) -> Reply {
    let faults = lock(&world.faults).clone();
    if let Some(slow) = faults.slow_token {
        thread::sleep(slow);
    }
    if let Some(status) = faults.token_status {
        return Reply::json(&serde_json::json!({ "error": "server_error" })).status(status);
    }

    let refused = Reply::json(&serde_json::json!({ "error": "invalid_grant" })).status(400);
    let mut grants = lock(&world.grants);
    let Some(grant) = grants.get_mut(&call.input("code")).filter(|grant| !grant.is_used) else {
        return refused;
    };
    // A code works once, even when the rest of the request is wrong...
    grant.is_used = true;
    let challenge = challenge_of(&call.input("code_verifier"));
    if call.input("client_secret") != Partners::default().client_secret
        || call.input("redirect_uri") != grant.redirect_uri
        || challenge != grant.challenge
    {
        return refused;
    }

    let token = world.next("token");
    lock(&world.tokens).insert(token.clone(), grant.clone());

    Reply::json(&serde_json::json!({ "access_token": token, "token_type": "Bearer", "expires_in": 3600 }))
}

fn userinfo(world: &World, call: &Call) -> Reply {
    let token = call.header("authorization").and_then(|value| value.strip_prefix("Bearer "));
    let Some(grant) = token.and_then(|token| lock(&world.tokens).get(token).cloned()) else {
        return Reply::json(&serde_json::json!({ "error": "invalid_token" })).status(401);
    };

    let (email, name, id) = PEOPLE[grant.person];
    let mut person = serde_json::json!({ "sub": id, "name": name, "organization": grant.consent.organization });
    if grant.consent.shares_email {
        person["email"] = email.into();
    }

    Reply::json(&person)
}

fn log_out(world: &World, call: &Call, login: Option<&str>) -> Reply {
    if let Some(login) = login {
        lock(&world.logins).remove(login);
    }

    let back = call.input("post_logout_redirect_uri");
    let reply = if is_workbench(&back) {
        Reply::redirect(&back)
    } else {
        Reply::page("Signed out · Acme ID", "<h1>You're signed out of Acme ID.</h1><a href='/'>Acme ID</a>")
    };

    reply.with("set-cookie", &format!("{ID_COOKIE}=; Path=/; Max-Age=0"))
}

/// A picture with the person's number, which takes a moment so that the browser asks for many at once.
fn avatar(path: &str) -> Reply {
    thread::sleep(Duration::from_millis(60));
    let name = path.trim_start_matches("/avatars/").trim_end_matches(".svg");
    let hue = name.bytes().fold(0u32, |hue, byte| (hue * 31 + u32::from(byte)) % 360);

    Reply::new(
        200,
        "image/svg+xml",
        format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='64' height='64'><rect width='64' height='64' fill='hsl({hue} 60% 45%)'/>\
             <text x='32' y='40' text-anchor='middle' fill='white' font-family='sans-serif'>{}</text></svg>",
            escape(name)
        ),
    )
    .with("cache-control", "no-store")
}

pub const DIRECTORY_SIZE: usize = 20_000;

/// Everyone at the company, on one page of about two megabytes.
fn directory() -> Reply {
    let mut body = String::from("<h1>Company directory</h1><table id=directory><tbody>");
    for number in 1..=DIRECTORY_SIZE {
        body.push_str(&format!(
            "<tr><td>Employee {number}</td><td>employee{number}@acme.test</td><td>Desk {}</td></tr>",
            number * 7 % 1000
        ));
    }
    body.push_str(&format!(
        "</tbody></table><p id=end>End of the directory: {DIRECTORY_SIZE} people.</p><a href='http://localhost/team'>Back to Workbench</a>"
    ));

    Reply::page("Directory · Acme ID", &body)
}

// Acme Pay

fn payments(world: &World, call: &Call) -> Reply {
    let Some(order) = call.path.strip_prefix("/checkout/") else {
        return not_found();
    };

    match call.method.as_str() {
        "GET" => checkout(call, order, ""),
        "POST" => pay(world, call, order),
        _ => not_found(),
    }
}

fn checkout(call: &Call, order: &str, problem: &str) -> Reply {
    let amount = call.input("amount").parse::<u32>().unwrap_or_default();
    let price = format!("${}.{:02}", amount / 100, amount % 100);
    let hidden: String = ["amount", "description", "return_url", "cancel_url"]
        .iter()
        .map(|field| format!("<input type=hidden name={field} value=\"{}\">", escape(&call.input(field))))
        .collect();

    Reply::page(
        "Checkout · Acme Pay",
        &format!(
            "<h1>Pay Workbench</h1><p id=summary>{}: <strong>{price}</strong></p><p id=problem role=alert>{problem}</p>\
             <form method=post action=\"/checkout/{order}\">{hidden}\
             <label>Card number <input name=card inputmode=numeric autocomplete=cc-number required></label>\
             <label>Expiry <input name=expiry placeholder=MM/YY required></label>\
             <label>CVC <input name=cvc required></label>\
             <label for=country>Country</label>\
             <select id=country name=country><option value=''>Choose…</option><option value=PT>Portugal</option><option value=GB>United Kingdom</option><option value=US>United States</option></select>\
             <label><input type=checkbox name=save value=1> Save this card for next time</label>\
             <button>Pay {price}</button></form>\
             <a href=\"{}\">Cancel and return to Workbench</a>",
            escape(&call.input("description")),
            escape(&call.input("cancel_url"))
        ),
    )
}

fn pay(world: &World, call: &Call, order: &str) -> Reply {
    let card: String = call.input("card").chars().filter(char::is_ascii_digit).collect();
    if card == "4000000000000002" {
        return checkout(call, order, "Your card was declined.").status(402);
    }
    if card.len() != 16 || call.input("country").is_empty() {
        return checkout(call, order, "Check the card number and the country.").status(422);
    }

    let webhook = call_webhook(order);
    lock(&world.payments).push(Payment {
        order: order.to_owned(),
        last_four: card[12..].to_owned(),
        country: call.input("country"),
        saves_card: call.input("save") == "1",
        webhook,
    });

    Reply::redirect(&call.input("return_url"))
}

/// Tell Workbench about the payment at its public address, as a payment provider would, and
/// return how that went.
fn call_webhook(order: &str) -> String {
    let body = serde_json::json!({ "order": order.parse::<u32>().unwrap_or_default(), "event": "payment.succeeded" })
        .to_string();
    let signature = app::billing::signature(
        &Partners::default().webhook_secret,
        order.parse().unwrap_or_default(),
        "payment.succeeded",
    );
    let request = format!(
        "POST /api/webhooks/payments HTTP/1.1\r\nhost: localhost\r\ncontent-type: application/json\r\nx-acme-signature: {signature}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );

    let address = "127.0.0.1:80".parse().expect("the address is valid");
    let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_secs(2)) else {
        return "nothing answers at http://localhost".to_owned();
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut reply = String::new();
    let _ = stream.write_all(request.as_bytes());
    let _ = stream.read_to_string(&mut reply);

    format!("another server answered: {}", reply.lines().next().unwrap_or_default())
}

// Acme Help

const HELP_COOKIE: &str = "help_visitor";
const TOPICS: [&str; 8] = [
    "Inviting your team",
    "Creating a project",
    "Changing your plan",
    "Exporting your data",
    "Keyboard shortcuts",
    "Connecting a calendar",
    "Archiving a project",
    "Closing your account",
];

pub const AUDIT_SIZE: usize = 40_000;

fn help(world: &World, call: &Call) -> Reply {
    let origin = call.header("origin").unwrap_or_default().to_owned();
    // Only Workbench's pages may read what the API answers...
    let shared = |reply: Reply| reply.with("access-control-allow-origin", &origin).with("vary", "origin");

    match (call.method.as_str(), call.path.as_str()) {
        ("GET", "/") => help_center(world, call),
        ("GET", "/widget") => widget(),
        ("GET", "/api/status") => shared(Reply::json(&serde_json::json!([
            { "name": "Projects", "state": "operational" },
            { "name": "Notifications", "state": "degraded" },
        ]))),
        ("GET", "/api/incidents" | "/api/roadmap") => Reply::json(&serde_json::json!([{ "title": "Slow exports" }])),
        ("OPTIONS", "/api/notes/1") => shared(Reply::new(204, "text/plain", ""))
            .with("access-control-allow-methods", "PUT")
            .with("access-control-allow-headers", "content-type, x-workbench-version")
            .with("access-control-max-age", "0"),
        ("PUT", "/api/notes/1") => {
            let note: serde_json::Value = serde_json::from_str(&call.body).unwrap_or_default();
            lock(&world.notes).push(note["note"].as_str().unwrap_or_default().to_owned());

            shared(Reply::json(&note))
        }
        ("GET", "/api/visitor") => shared(Reply::json(&serde_json::json!({ "id": call.cookie(HELP_COOKIE) })))
            .with("access-control-allow-credentials", "true"),
        ("GET", path) if path.starts_with("/api/uptime/") => {
            let month = path.trim_start_matches("/api/uptime/");
            // The longest months answer last...
            thread::sleep(Duration::from_millis(150 * month.len() as u64));

            shared(Reply::json(&serde_json::json!({ "month": month, "percent": 99.9 })))
        }
        ("GET", "/api/audit") => {
            let entries: Vec<_> = (1..=AUDIT_SIZE)
                .map(|number| serde_json::json!({ "id": number, "actor": "employee@acme.test", "action": format!("project.updated.{number}") }))
                .collect();

            shared(Reply::json(&entries.into()))
        }
        _ => not_found(),
    }
}

/// Acme Help's own site, which remembers its visitors with a cookie.
fn help_center(world: &World, call: &Call) -> Reply {
    let visitor = call.cookie(HELP_COOKIE).unwrap_or_else(|| world.next("visitor"));

    Reply::page(
        "Acme Help Center",
        &format!("<h1>Acme Help Center</h1><p id=visitor>You're {visitor}.</p><a href='http://localhost/status'>Back to Workbench</a>"),
    )
    .with("set-cookie", &format!("{HELP_COOKIE}={visitor}; Path=/; SameSite=Lax"))
}

/// The widget that Workbench frames. It shows three topics until the page around it asks for all.
fn widget() -> Reply {
    let topics: String = TOPICS
        .iter()
        .enumerate()
        .map(|(index, topic)| format!("<li{}>{topic}</li>", if index < 3 { "" } else { " hidden" }))
        .collect();

    Reply::page(
        "Acme Help",
        &format!(
            "<style>body {{ margin: 0; max-width: none; }} li {{ height: 24px; }} ul {{ margin: 0; }}</style>\
             <ul id=topics>{topics}</ul><button id=contact>Contact support</button>\
             <script>\
             const report = () => parent.postMessage({{ source: 'acme-help', height: document.documentElement.scrollHeight, topics: document.querySelectorAll('li:not([hidden])').length }}, '*');\
             addEventListener('message', (event) => {{\
                 if (event.data?.source !== 'workbench') return;\
                 document.querySelectorAll('li[hidden]').forEach((topic) => topic.hidden = false);\
                 report();\
             }});\
             report();\
             </script>"
        ),
    )
}

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;
