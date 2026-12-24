//! What the API explorer opens: documents that aren't HTML pages, pages in other encodings, and
//! pages whose `Content-Type` doesn't say what they are.

use laravel::prelude::*;
use laravel::view::Html;
use serde_json::{Value, json};

use crate::status::COMPONENTS;

pub async fn json() -> Json<Value> {
    Json(
        json!({ "status": "degraded", "components": COMPONENTS.map(|(name, state)| json!({ "name": name, "state": state })) }),
    )
}

pub async fn text() -> &'static str {
    "status: degraded\nAPI: Operational\nWebhooks: Degraded <retrying>\n"
}

/// Shown in the page, not saved: the header names no attachment.
pub async fn csv() -> Response {
    Response::new("id,component,started,minutes\n41,Webhooks,2027-02-09T08:15:00Z,37\n40,API,2027-01-30T22:02:00Z,4\n")
        .with_header("content-type", "text/csv; charset=utf-8")
}

pub async fn xml() -> Response {
    Response::new(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<status state=\"degraded\">\n  <component name=\"API\">Operational</component>\n  \
         <component name=\"Webhooks\">Degraded</component>\n</status>\n",
    )
    .with_header("content-type", "application/xml")
}

pub async fn rss() -> Response {
    Response::new(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel><title>Beacon changelog</title>\
         <link>http://localhost/changelog</link><description>What changed in the API</description>\
         <item><title>Webhooks retry for 3 days</title><link>http://localhost/changelog#webhooks</link></item>\
         <item><title>Idempotency keys on every POST</title><link>http://localhost/changelog#idempotency</link></item>\
         </channel></rss>\n",
    )
    .with_header("content-type", "application/rss+xml")
}

/// About 3 MB of events, as an export of an audit log is.
pub async fn events() -> Json<Value> {
    let events: Vec<Value> = (1..=30_000)
        .map(|id| json!({ "id": id, "type": "webhook.delivered", "endpoint": format!("https://hooks.example.com/{id:08}"), "attempts": id % 4 + 1 }))
        .collect();

    Json(json!({ "events": events, "last": "evt_30000_end" }))
}

/// Three requests a minute, then `429`.
pub async fn quota() -> Json<Value> {
    Json(json!({ "plan": "free", "limit": 3 }))
}

pub async fn svg() -> Response {
    Response::new(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"240\" height=\"80\" viewBox=\"0 0 240 80\"><title>Beacon logo</title>\
         <circle id=\"light\" cx=\"40\" cy=\"40\" r=\"24\" fill=\"#0a5bd3\" onclick=\"this.setAttribute('fill', '#d33')\"/><text id=\"name\" x=\"80\" y=\"50\" font-size=\"32\">Beacon</text></svg>",
    )
    .with_header("content-type", "image/svg+xml")
}

pub async fn png() -> Response {
    Response::new(include_bytes!("../resources/images/logo.png").to_vec()).with_header("content-type", "image/png")
}

/// A badge for other sites to embed. XHTML is parsed as XML, so its tags keep their case.
pub async fn xhtml() -> Response {
    Response::new(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Beacon badge</title></head>\
         <body><p id=\"badge\">API status: <strong>degraded</strong></p><button id=\"refresh\" type=\"button\" onclick=\"this.textContent = 'Refreshed'\">Refresh</button><br/></body></html>",
    )
    .with_header("content-type", "application/xhtml+xml")
}

/// A snippet without `<html>`, `<head>`, or `<body>` tags, which the browser adds.
pub async fn snippet() -> Html {
    Html::raw(
        "<title>Status snippet</title><p id=\"state\">Webhooks: Degraded</p><button type=\"button\" onclick=\"document.getElementById('state').textContent = 'Webhooks: checking'\">Check again</button>",
    )
}

/// The widget's script, sent with the wrong type, which `X-Content-Type-Options: nosniff` refuses.
pub async fn widget_script() -> Response {
    Response::new("document.getElementById('widget').textContent = 'Widget loaded';")
        .with_header("content-type", "text/plain")
}

pub async fn legal(Params(document): Params<String>) -> laravel::Result<Response> {
    Ok(match document.as_str() {
        "terms" => view("terms", ()).into_response(),
        "imprint" => Response::new(include_bytes!("../resources/legal/imprint.html").to_vec())
            .with_header("content-type", "text/html; charset=iso-8859-1"),
        // Only the page's own `<meta charset>` names its encoding...
        "tokushoho" => Response::new(include_bytes!("../resources/legal/tokushoho.html").to_vec())
            .with_header("content-type", "text/html"),
        // A byte-order mark wins over the header's charset...
        "notice" => Response::new(include_bytes!("../resources/legal/notice.html").to_vec())
            .with_header("content-type", "text/html; charset=iso-8859-1"),
        // The source of the terms, for lawyers who compare versions...
        "terms.txt" => {
            Response::new("<h1>Terms of service</h1>\n<p>Use the API <em>fairly</em>.</p>\n").with_headers([
                ("content-type", "text/plain; charset=utf-8"),
                ("x-content-type-options", "nosniff"),
            ])
        }
        _ => laravel::abort!(404),
    })
}
