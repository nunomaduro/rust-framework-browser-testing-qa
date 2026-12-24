//! Signing in through Acme ID: the authorization-code flow with `state` and PKCE.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::container::Inject;
use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::Url;

use crate::Partners;

pub const CLIENT_ID: &str = "workbench";

/// The person Acme ID says is signed in.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub organization: String,
}

/// What the session keeps between leaving for Acme ID and its answer.
#[derive(Debug, Serialize, Deserialize)]
struct Pending {
    state: String,
    verifier: String,
    redirect_uri: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    Denied,
    Expired,
    Forged,
    Rejected,
    Failed(u16),
    Unreachable,
}

impl Problem {
    pub fn message(&self) -> String {
        match self {
            Self::Denied => "You declined to share your Acme ID. Nothing was shared.".to_owned(),
            Self::Expired => "Your sign-in expired before Acme ID answered. Start again.".to_owned(),
            Self::Forged => "That answer doesn't belong to the sign-in this browser started.".to_owned(),
            Self::Rejected => "Acme ID didn't accept the sign-in code. It may have been used already.".to_owned(),
            Self::Failed(status) => format!("Acme ID had a problem ({status}). Try again in a minute."),
            Self::Unreachable => "Acme ID can't be reached right now.".to_owned(),
        }
    }
}

#[laravel::query]
pub struct Start {
    /// How Acme ID should answer: by a redirect, a form it posts, or a message from a popup.
    via: Option<String>,
}

/// Leave for Acme ID, remembering in the session what its answer has to match.
pub async fn login(
    session: Session,
    partners: Inject<Partners>,
    Query(start): Query<Start>,
) -> laravel::Result<Redirect> {
    let (callback, mode) = match start.via.as_deref() {
        Some("form") => ("/auth/callback", Some("form_post")),
        Some("protected-form") => ("/auth/protected-callback", Some("form_post")),
        Some("relay") => ("/api/auth/relay", Some("form_post")),
        Some("popup") => ("/auth/popup", Some("web_message")),
        _ => ("/auth/callback", None),
    };
    let pending = Pending {
        state: laravel::str::random(32),
        verifier: laravel::str::random(64),
        redirect_uri: laravel::url::to(callback),
    };

    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(pending.verifier.as_bytes()));
    let mut url = Url::parse(&format!("{}/authorize", partners.identity)).ok().or_abort(500)?;
    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", CLIENT_ID)
        .append_pair("redirect_uri", &pending.redirect_uri)
        .append_pair("scope", "openid profile email")
        .append_pair("state", &pending.state)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256");
    if let Some(mode) = mode {
        url.query_pairs_mut().append_pair("response_mode", mode);
    }
    session.put("sign_in", pending);

    Ok(Redirect::to(url.as_str()))
}

#[laravel::query]
#[derive(Debug, Default)]
pub struct Answer {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

pub async fn callback(session: Session, partners: Inject<Partners>, Query(answer): Query<Answer>) -> Redirect {
    finish(&session, &partners, answer).await
}

#[laravel::input]
#[validate(anyone)]
pub struct Posted {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

impl From<Posted> for Answer {
    fn from(posted: Posted) -> Self {
        Self { code: posted.code, state: posted.state, error: posted.error }
    }
}

/// Acme ID's page posts its answer here. The post comes from another site, so whether the browser
/// sends the session cookie with it depends on the cookie's `SameSite`.
pub async fn posted_callback(session: Session, partners: Inject<Partners>, Valid(posted): Valid<Posted>) -> Redirect {
    finish(&session, &partners, posted.into()).await
}

/// Take Acme ID's posted answer without a session, and bring it back as a `GET`, which the browser
/// sends the session cookie with.
pub async fn relay(Valid(posted): Valid<Posted>) -> laravel::Result<Redirect> {
    let mut url = Url::parse(&laravel::url::to("/auth/callback")).ok().or_abort(500)?;
    for (name, value) in [("code", posted.code), ("state", posted.state), ("error", posted.error)] {
        if let Some(value) = value {
            url.query_pairs_mut().append_pair(name, &value);
        }
    }

    Ok(Redirect::to(url.as_str()).status(303))
}

/// The page that opened the popup sends what the popup's message carried.
pub async fn popup_callback(session: Session, partners: Inject<Partners>, Valid(posted): Valid<Posted>) -> Json<Value> {
    match complete(&session, &partners, posted.into()).await {
        Ok(member) => {
            session.flash("status", welcome(&member));

            Json(json!({ "redirect": "/dashboard" }))
        }
        Err(problem) => Json(json!({ "problem": problem.message() })),
    }
}

async fn finish(session: &Session, partners: &Partners, answer: Answer) -> Redirect {
    match complete(session, partners, answer).await {
        Ok(member) => Redirect::to("/dashboard").with("status", welcome(&member)),
        Err(problem) => Redirect::to("/").with("problem", problem.message()),
    }
}

fn welcome(member: &Member) -> String {
    format!("Welcome, {}.", member.name)
}

/// Check the answer against the session, trade the code for the person, and sign them in.
async fn complete(session: &Session, partners: &Partners, answer: Answer) -> Result<Member, Problem> {
    // An answer can be used once, whatever it says...
    let pending: Pending = session.pull("sign_in").ok_or(Problem::Expired)?;
    if answer.state.as_deref() != Some(pending.state.as_str()) {
        return Err(Problem::Forged);
    }
    if answer.error.is_some() {
        return Err(Problem::Denied);
    }
    let code = answer.code.ok_or(Problem::Forged)?;

    let acme = client::base_url(&partners.identity_internal).timeout(5.seconds()).accept_json();
    let token = acme
        .post("/token")
        .form([
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", &pending.redirect_uri),
            ("client_id", CLIENT_ID),
            ("client_secret", &partners.client_secret),
            ("code_verifier", &pending.verifier),
        ])
        .await
        .map_err(|_| Problem::Unreachable)?;
    if token.status() == 400 {
        return Err(Problem::Rejected);
    }
    if !token.successful() {
        return Err(Problem::Failed(token.status().as_u16()));
    }
    let token: Value = token.json().map_err(|_| Problem::Failed(502))?;

    let person = acme
        .get("/userinfo")
        .token(token["access_token"].as_str().unwrap_or_default())
        .await
        .map_err(|_| Problem::Unreachable)?;
    if !person.successful() {
        return Err(Problem::Failed(person.status().as_u16()));
    }
    let person: Value = person.json().map_err(|_| Problem::Failed(502))?;
    let member = Member {
        id: person["sub"].as_str().unwrap_or_default().to_owned(),
        name: person["name"].as_str().unwrap_or_default().to_owned(),
        email: person["email"].as_str().map(str::to_owned),
        organization: person["organization"].as_str().unwrap_or_default().to_owned(),
    };

    // The person changes, so the session's ID does too...
    let _ = session.regenerate();
    session.put("member", &member);

    Ok(member)
}

#[laravel::input]
#[validate(anyone)]
pub struct Leave {
    /// Whether to end the session at Acme ID too, and not only here.
    everywhere: Option<String>,
}

pub async fn logout(
    session: Session,
    partners: Inject<Partners>,
    Valid(leave): Valid<Leave>,
) -> laravel::Result<Redirect> {
    session.invalidate()?;
    if leave.everywhere.is_none() {
        return Ok(Redirect::to("/").with("status", "You're signed out of Workbench."));
    }

    let mut url = Url::parse(&format!("{}/logout", partners.identity)).ok().or_abort(500)?;
    url.query_pairs_mut()
        .append_pair("client_id", CLIENT_ID)
        .append_pair("post_logout_redirect_uri", &laravel::url::to("/signed-out"));

    Ok(Redirect::to(url.as_str()))
}
