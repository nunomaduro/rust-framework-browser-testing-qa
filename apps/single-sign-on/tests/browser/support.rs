use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub use app::{Orders, Partners};
pub use base64::Engine as _;
pub use base64::engine::general_purpose::URL_SAFE_NO_PAD;
pub use laravel::testing::prelude::*;
pub use laravel::testing::{Page, Steps};
pub use sha2::{Digest, Sha256};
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
    pub host: String,
    pub world: Arc<World>,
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
    pub headers: HashMap<String, String>,
    pub body: String,
}

impl Call {
    pub fn cookie(&self, name: &str) -> Option<String> {
        self.headers.get("cookie")?.split("; ").find_map(|cookie| {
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
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl Reply {
    fn page(title: &str, body: &str) -> Self {
        Self {
            status: 200,
            headers: vec![("content-type", "text/html; charset=utf-8".to_owned())],
            body: format!(
                "<!doctype html><html lang=en><head><meta charset=utf-8><title>{title}</title>\
                 <style>body {{ font-family: sans-serif; max-width: 30rem; margin: 2rem auto; }} label {{ display: block; margin: .5rem 0; }}</style>\
                 </head><body>{body}</body></html>"
            )
            .into_bytes(),
        }
    }
}

/// A person's session at Acme ID, which its own cookie names.
#[derive(Debug, Clone)]
pub struct Login {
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
pub struct World {
    pub calls: Mutex<Vec<Call>>,
    pub logins: Mutex<HashMap<String, Login>>,
    grants: Mutex<HashMap<String, Grant>>,
    tokens: Mutex<HashMap<String, Grant>>,
    pub faults: Mutex<Faults>,
    pub payments: Mutex<Vec<Payment>>,
    pub notes: Mutex<Vec<String>>,
    counter: AtomicU32,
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
    pub socket: Socket,
    pub port: u16,
}

pub fn closed_port() -> ClosedPort {
    let socket = Socket::new(Domain::IPV4, Type::STREAM, None).expect("the system has sockets");
    socket.bind(&SocketAddr::from(([127, 0, 0, 1], 0)).into()).expect("a port is free");
    let address = socket.local_addr().expect("a bound socket has an address");

    ClosedPort { socket, port: address.as_socket().expect("the address is an IP address").port() }
}

impl Outside {
    pub fn partners(&self) -> Partners {
        Partners {
            identity: format!("http://{}:{}", self.host, self.identity),
            identity_internal: format!("http://127.0.0.1:{}", self.identity),
            payments: format!("http://{}:{}", self.host, self.payments),
            help: format!("http://{}:{}", self.host, self.help),
            ..Partners::default()
        }
    }

    /// The codes that Acme ID has given out, oldest first.
    pub fn codes(&self) -> Vec<String> {
        let mut codes: Vec<String> = self.world.grants.lock().unwrap().keys().cloned().collect();
        codes.sort_by_key(|code| code.trim_start_matches("code-").parse::<u32>().unwrap_or_default());

        codes
    }
}

/// The `state` of the sign-in that led to `url`, which is a page of Acme ID.
pub fn state_of(url: &str) -> String {
    let mut url = Url::parse(url).expect("the URL is valid");
    // Acme ID's sign-in form keeps the request it came from in `return`...
    let back = url.query_pairs().find(|(key, _)| key == "return").map(|(_, back)| back.into_owned());
    if let Some(back) = back {
        url = Url::parse(&format!("http://acme.test{back}")).expect("the URL is valid");
    }

    url.query_pairs().find(|(key, _)| key == "state").map(|(_, state)| state.into_owned()).unwrap_or_default()
}

/// Fill in Acme ID's own sign-in form, which leads to its page that asks to share the account.
pub fn sign_in_at_acme<P: InteractsWithBrowser>(page: P, email: &str) -> Steps<P::On> {
    page.assert_title("Sign in · Acme ID")
        .fill("Email", email)
        .fill("Password", PASSWORD)
        .press("Continue")
        .assert_title("Share your account · Acme ID")
}

fn listen(party: Party, world: &Arc<World>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port is free");
    let port = listener.local_addr().expect("a bound listener has an address").port();
    serve(listener, party, world);

    port
}

pub fn serve(listener: TcpListener, party: Party, world: &Arc<World>) {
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
    world.calls.lock().unwrap().push(call.clone());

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
    let headers: HashMap<String, String> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.to_owned()))
        .collect();

    let length = headers.get("content-length").and_then(|length| length.parse::<usize>().ok()).unwrap_or(0);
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

// Acme ID

const ID_COOKIE: &str = "acme_id";
const AUTHORIZATION: [&str; 5] = ["client_id", "redirect_uri", "state", "code_challenge", "response_mode"];

fn identity(world: &World, call: &Call) -> Reply {
    let login = call.cookie(ID_COOKIE).filter(|id| world.logins.lock().unwrap().contains_key(id));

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
        _ => Reply { status: 404, ..Reply::page("Not found", "<h1>Not found</h1>") },
    }
}

/// Acme ID's own page about the person, which counts how often they open it.
fn account(world: &World, login: Option<&str>) -> Reply {
    let mut logins = world.logins.lock().unwrap();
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
    let slow = world.faults.lock().unwrap().slow_authorize;
    if let Some(slow) = slow {
        thread::sleep(slow);
    }
    if call.input("client_id") != app::auth::CLIENT_ID || !["http://localhost/", "https://workbench.test/"].iter().any(|workbench| call.input("redirect_uri").starts_with(workbench)) {
        return Reply { status: 400, ..Reply::page("Acme ID", "<h1>Acme ID doesn't know this application.</h1>") };
    }
    let Some(login) = login else {
        let here = format!("/authorize?{}", call.query);
        let query = form_urlencoded::Serializer::new(String::new()).append_pair("return", &here).finish();

        return Reply { status: 303, headers: vec![("location", format!("/login?{query}"))], body: Vec::new() };
    };
    let login = world.logins.lock().unwrap()[login].clone();
    if let Some(consent) = login.consent {
        return respond(world, call, Some((login.person, consent)));
    }

    let (email, name, _) = PEOPLE[login.person];
    let hidden: String = AUTHORIZATION
        .iter()
        .map(|field| format!("<input type=hidden name={field} value=\"{}\">", call.input(field).replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")))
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
            back.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;"),
            email.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
        ),
    )
}

fn log_in(world: &World, call: &Call) -> Reply {
    let email = call.input("email");
    let person = PEOPLE.iter().position(|(known, _, _)| *known == email);
    let Some(person) = person.filter(|_| call.input("password") == PASSWORD) else {
        return Reply { status: 422, ..login_form(&call.input("return"), &email, "That email and password don't match.") };
    };

    let id = format!("login-{}", world.counter.fetch_add(1, Ordering::Relaxed) + 1);
    world.logins.lock().unwrap().insert(id.clone(), Login { person, views: 0, consent: None });
    let back = call.input("return");
    let back = if back.starts_with('/') { back } else { "/".to_owned() };

    Reply { status: 303, headers: vec![("location", back), ("set-cookie", format!("{ID_COOKIE}={id}; Path=/; HttpOnly; SameSite=Lax"))], body: Vec::new() }
}

fn consent(world: &World, call: &Call, login: Option<&str>) -> Reply {
    let Some(login) = login else {
        return Reply { status: 403, ..Reply::page("Acme ID", "<h1>Your Acme ID session ended.</h1>") };
    };
    if call.input("decision") != "allow" {
        return respond(world, call, None);
    }

    let consent = Consent { shares_email: call.input("share_email") == "1", organization: call.input("organization") };
    let mut logins = world.logins.lock().unwrap();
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
            let code = format!("code-{}", world.counter.fetch_add(1, Ordering::Relaxed) + 1);
            world.grants.lock().unwrap().insert(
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
                .map(|(name, value)| format!("<input type=hidden name={name} value=\"{}\">", value.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")))
                .collect();

            Reply::page(
                "Returning to Workbench · Acme ID",
                &format!(
                    "<p>Returning to Workbench…</p><form id=answer method=post action=\"{}\">{fields}<noscript><button>Continue</button></noscript></form>\
                     <script>addEventListener('load', () => document.getElementById('answer').submit())</script>",
                    redirect_uri.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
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

            Reply { status: 303, headers: vec![("location", format!("{redirect_uri}?{query}"))], body: Vec::new() }
        }
    }
}

fn token(world: &World, call: &Call) -> Reply {
    let faults = world.faults.lock().unwrap().clone();
    if let Some(slow) = faults.slow_token {
        thread::sleep(slow);
    }
    if let Some(status) = faults.token_status {
        return Reply { status, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::json!({ "error": "server_error" }).to_string().into_bytes() };
    }

    let refused = Reply { status: 400, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::json!({ "error": "invalid_grant" }).to_string().into_bytes() };
    let mut grants = world.grants.lock().unwrap();
    let Some(grant) = grants.get_mut(&call.input("code")).filter(|grant| !grant.is_used) else {
        return refused;
    };
    // A code works once, even when the rest of the request is wrong...
    grant.is_used = true;
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(call.input("code_verifier").as_bytes()));
    if call.input("client_secret") != Partners::default().client_secret
        || call.input("redirect_uri") != grant.redirect_uri
        || challenge != grant.challenge
    {
        return refused;
    }

    let token = format!("token-{}", world.counter.fetch_add(1, Ordering::Relaxed) + 1);
    world.tokens.lock().unwrap().insert(token.clone(), grant.clone());

    Reply { status: 200, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::json!({ "access_token": token, "token_type": "Bearer", "expires_in": 3600 }).to_string().into_bytes() }
}

fn userinfo(world: &World, call: &Call) -> Reply {
    let token = call.headers.get("authorization").and_then(|value| value.strip_prefix("Bearer "));
    let Some(grant) = token.and_then(|token| world.tokens.lock().unwrap().get(token).cloned()) else {
        return Reply { status: 401, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::json!({ "error": "invalid_token" }).to_string().into_bytes() };
    };

    let (email, name, id) = PEOPLE[grant.person];
    let mut person = serde_json::json!({ "sub": id, "name": name, "organization": grant.consent.organization });
    if grant.consent.shares_email {
        person["email"] = email.into();
    }

    Reply { status: 200, headers: vec![("content-type", "application/json".to_owned())], body: person.to_string().into_bytes() }
}

fn log_out(world: &World, call: &Call, login: Option<&str>) -> Reply {
    if let Some(login) = login {
        world.logins.lock().unwrap().remove(login);
    }

    let back = call.input("post_logout_redirect_uri");
    let mut reply = if back.starts_with("http://localhost/") || back.starts_with("https://workbench.test/") {
        Reply { status: 303, headers: vec![("location", back)], body: Vec::new() }
    } else {
        Reply::page("Signed out · Acme ID", "<h1>You're signed out of Acme ID.</h1><a href='/'>Acme ID</a>")
    };

    reply.headers.push(("set-cookie", format!("{ID_COOKIE}=; Path=/; Max-Age=0")));

    reply
}

/// A picture with the person's number, which takes a moment so that the browser asks for many at once.
fn avatar(path: &str) -> Reply {
    thread::sleep(Duration::from_millis(60));
    let name = path.trim_start_matches("/avatars/").trim_end_matches(".svg");
    let hue = name.bytes().fold(0u32, |hue, byte| (hue * 31 + u32::from(byte)) % 360);

    Reply {
        status: 200,
        headers: vec![("content-type", "image/svg+xml".to_owned()), ("cache-control", "no-store".to_owned())],
        body: format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='64' height='64'><rect width='64' height='64' fill='hsl({hue} 60% 45%)'/>\
             <text x='32' y='40' text-anchor='middle' fill='white' font-family='sans-serif'>{}</text></svg>",
            name.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
        )
        .into_bytes(),
    }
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
        return Reply { status: 404, ..Reply::page("Not found", "<h1>Not found</h1>") };
    };

    match call.method.as_str() {
        "GET" => checkout(call, order, ""),
        "POST" => pay(world, call, order),
        _ => Reply { status: 404, ..Reply::page("Not found", "<h1>Not found</h1>") },
    }
}

fn checkout(call: &Call, order: &str, problem: &str) -> Reply {
    let amount = call.input("amount").parse::<u32>().unwrap_or_default();
    let price = format!("${}.{:02}", amount / 100, amount % 100);
    let hidden: String = ["amount", "description", "return_url", "cancel_url"]
        .iter()
        .map(|field| format!("<input type=hidden name={field} value=\"{}\">", call.input(field).replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")))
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
            call.input("description").replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;"),
            call.input("cancel_url").replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
        ),
    )
}

fn pay(world: &World, call: &Call, order: &str) -> Reply {
    let card: String = call.input("card").chars().filter(char::is_ascii_digit).collect();
    if card == "4000000000000002" {
        return Reply { status: 402, ..checkout(call, order, "Your card was declined.") };
    }
    if card.len() != 16 || call.input("country").is_empty() {
        return Reply { status: 422, ..checkout(call, order, "Check the card number and the country.") };
    }

    let webhook = call_webhook(order);
    world.payments.lock().unwrap().push(Payment {
        order: order.to_owned(),
        last_four: card[12..].to_owned(),
        country: call.input("country"),
        saves_card: call.input("save") == "1",
        webhook,
    });

    Reply { status: 303, headers: vec![("location", call.input("return_url"))], body: Vec::new() }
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
    let origin = call.headers.get("origin").cloned().unwrap_or_default();
    // Only Workbench's pages may read what the API answers...
    let shared = |mut reply: Reply| {
        reply.headers.extend([("access-control-allow-origin", origin.clone()), ("vary", "origin".to_owned())]);
        reply
    };

    match (call.method.as_str(), call.path.as_str()) {
        ("GET", "/") => help_center(world, call),
        ("GET", "/widget") => widget(),
        ("GET", "/api/status") => shared(Reply { status: 200, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::json!([
            { "name": "Projects", "state": "operational" },
            { "name": "Notifications", "state": "degraded" },
        ]).to_string().into_bytes() }),
        ("GET", "/api/incidents" | "/api/roadmap") => Reply { status: 200, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::json!([{ "title": "Slow exports" }]).to_string().into_bytes() },
        ("OPTIONS", "/api/notes/1") => shared(Reply {
            status: 204,
            headers: vec![
                ("access-control-allow-methods", "PUT".to_owned()),
                ("access-control-allow-headers", "content-type, x-workbench-version".to_owned()),
                ("access-control-max-age", "0".to_owned()),
            ],
            body: Vec::new(),
        }),
        ("PUT", "/api/notes/1") => {
            let note: serde_json::Value = serde_json::from_str(&call.body).unwrap_or_default();
            world.notes.lock().unwrap().push(note["note"].as_str().unwrap_or_default().to_owned());

            shared(Reply { status: 200, headers: vec![("content-type", "application/json".to_owned())], body: note.to_string().into_bytes() })
        }
        ("GET", "/api/visitor") => shared(Reply { status: 200, headers: vec![("content-type", "application/json".to_owned()), ("access-control-allow-credentials", "true".to_owned())], body: serde_json::json!({ "id": call.cookie(HELP_COOKIE) }).to_string().into_bytes() }),
        ("GET", path) if path.starts_with("/api/uptime/") => {
            let month = path.trim_start_matches("/api/uptime/");
            // The longest months answer last...
            thread::sleep(Duration::from_millis(150 * month.len() as u64));

            shared(Reply { status: 200, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::json!({ "month": month, "percent": 99.9 }).to_string().into_bytes() })
        }
        ("GET", "/api/audit") => {
            let entries: Vec<_> = (1..=AUDIT_SIZE)
                .map(|number| serde_json::json!({ "id": number, "actor": "employee@acme.test", "action": format!("project.updated.{number}") }))
                .collect();

            shared(Reply { status: 200, headers: vec![("content-type", "application/json".to_owned())], body: serde_json::Value::from(entries).to_string().into_bytes() })
        }
        _ => Reply { status: 404, ..Reply::page("Not found", "<h1>Not found</h1>") },
    }
}

/// Acme Help's own site, which remembers its visitors with a cookie.
fn help_center(world: &World, call: &Call) -> Reply {
    let visitor = call.cookie(HELP_COOKIE).unwrap_or_else(|| format!("visitor-{}", world.counter.fetch_add(1, Ordering::Relaxed) + 1));

    let mut reply = Reply::page(
        "Acme Help Center",
        &format!("<h1>Acme Help Center</h1><p id=visitor>You're {visitor}.</p><a href='http://localhost/status'>Back to Workbench</a>"),
    );
    reply.headers.push(("set-cookie", format!("{HELP_COOKIE}={visitor}; Path=/; SameSite=Lax")));

    reply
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
